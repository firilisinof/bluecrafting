"""Audit a local Java client or a folder of them. Never fetch or execute game code."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
TABLE = ROOT / "docs" / "specifications" / "world-import.md"


def releases():
    rows = {}
    for line in TABLE.read_text(encoding="utf-8").splitlines():
        match = re.match(r"^\| \[([.0-9]+)\]\([^)]+\) \| (\d+) \| (\d+) \| (\d+) \| (\d+) / (\d+) \| (\d+) \|", line)
        if match:
            release, *values = match.groups()
            rows[release] = tuple(map(int, values))
    if len(rows) != 19:
        raise ValueError("Check the supported Java release table")
    return rows


def inventory(path, expected, rows):
    with ZipFile(path) as client:
        with client.open("version.json") as manifest:
            version = json.loads(manifest.read(65536))
        release = version["id"]
        if release not in rows or (expected and release != expected):
            raise ValueError(f"Unexpected Java version {release}")
        data, blocks, items, block_models, item_models, recipes = rows[release]
        if data != version["world_version"]:
            raise ValueError(f"Mismatched data version in Java {release}")
        paths = client.namelist()
        counts = {
            "assets/minecraft/blockstates/": blocks + 2,
            "assets/minecraft/models/block/": block_models,
            "assets/minecraft/models/item/": item_models,
            "data/minecraft/recipe/": recipes,
        }
        if data >= 4189:
            counts["assets/minecraft/items/"] = items
        else:
            labels = json.loads(client.read("assets/minecraft/lang/en_us.json"))
            prefix = "assets/minecraft/models/item/"
            names = (p[len(prefix):-5] for p in paths if p.startswith(prefix) and p.endswith(".json"))
            found = sum(any(f"{kind}.minecraft.{name}" in labels for kind in ("item", "block")) for name in names)
            if found != items:
                raise ValueError(f"Java {release} expected {items} item models with names, found {found}")
        for prefix, total in counts.items():
            found = sum(p.startswith(prefix) and p.endswith(".json") for p in paths)
            if found != total:
                raise ValueError(f"Java {release} {prefix} expected {total}, found {found}")
    print(f"Java {release}, data version {data}. Registry counts match.", flush=True)
    return release


def audit(path, expected, rows, states):
    release = inventory(path, expected, rows)
    local = dict(os.environ, BLUECRAFTING_JAR=str(path))
    for package in ["minecraft", "materials"]:
        subprocess.run(["cargo", "test", "--locked", "--release", "-p", package,
                        "--lib", "audit_client_", "--", "--ignored", "--nocapture"],
                       cwd=ROOT, env=local, check=True)
    checks = {"check_items": [], "check_plan": []}
    if states:
        report = str(states.absolute() / f"{release}.blocks.json")
        if rows[release][0] >= 5023:
            local["BLUECRAFTING_STATES"] = report
            subprocess.run(["cargo", "test", "--locked", "--release", "-p", "minecraft",
                            "--lib", "audit_palette_defaults", "--", "--ignored", "--nocapture"],
                           cwd=ROOT, env=local, check=True)
        checks["check_states"] = [report]
    for check, extra in checks.items():
        subprocess.run(["cargo", "run", "--quiet", "--locked", "--release", "-p",
                        "materials", "--example", check, "--", str(path), *extra],
                       cwd=ROOT, env=local, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="One JAR or a directory of all supported releases")
    parser.add_argument("--states", type=Path, help="Local directory of RELEASE.blocks.json property reports")
    args = parser.parse_args()
    rows = releases()
    path = args.source.absolute()
    if path.is_file():
        audit(path, None, rows, args.states)
        return
    failed = []
    for release in rows:
        jar = path / f"{release}.jar"
        if not jar.is_file():
            jar = path / release / jar.name
        if not jar.is_file():
            failed.append(release)
            print(f"Missing {release}.jar")
            continue
        try:
            audit(jar, release, rows, args.states)
        except (ValueError, KeyError, subprocess.CalledProcessError) as error:
            print(f"Audit failed for {release} ({error})")
            failed.append(release)
    if failed:
        raise SystemExit("Missing or failed audits for " + ", ".join(failed))
    print(f"All {len(rows)} Java release audits passed")


if __name__ == "__main__":
    main()
