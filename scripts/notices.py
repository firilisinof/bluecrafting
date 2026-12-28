"""Collect the license files for the two locked build graphs, entirely offline."""

import json
from pathlib import Path
import subprocess


def graph(platform, package):
    data = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--offline", "--format-version", "1",
        "--filter-platform", platform,
    ]))
    packages = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    root = next(p for p in packages.values() if p["name"] == package)
    seen = set()
    queue = [root["id"]]
    while queue:
        key = queue.pop()
        if key in seen:
            continue
        seen.add(key)
        for dep in nodes[key]["deps"]:
            if any(k["kind"] != "dev" for k in dep["dep_kinds"]):
                queue.append(dep["pkg"])
    return root["version"], {key: packages[key] for key in seen if packages[key]["source"]}


def license_texts(package):
    folder = Path(package["manifest_path"]).parent
    for path in sorted(folder.iterdir()):
        if path.name.lower().startswith(("license", "licence", "notice", "copying", "copyright", "unlicense")):
            for file in sorted(path.rglob("*")) if path.is_dir() else [path]:
                if file.is_file():
                    yield file.read_text(encoding="utf-8").strip()


def missing_text(package, packages):
    # some workspaces publish their license only at the repository root
    name = package["name"]
    authors = package["authors"]
    repo = package["repository"]
    terms = package["license"]
    if terms == "MPL-2.0":
        return next(license_texts(packages["cssparser"]))
    if "Apache-2.0" in terms and (not terms.startswith("MIT") or name.startswith("wasm_split")
                                  or name == "drain_filter_polyfill"):
        return next(t for t in license_texts(packages["dpi"]) if "Apache License" in t)
    if "MIT" not in terms.split(" OR "):
        raise ValueError(f"Check the license for {name} {package['version']}")
    if repo.endswith("/leptos-rs/leptos"):
        credit = "Copyright (c) 2022 Greg Johnston"
    elif repo.endswith("/owengage/fastnbt"):
        credit = "Copyright (c) 2020 Owen Gage"
    elif name == "profiling":
        credit = "Copyright (c) 2020 Philip Degarmo and other contributors"
    elif name == "rstml":
        credit = f"Copyright 2020 {authors[1]}\nCopyright 2023 {authors[0]}"
    else:
        credit = "Copyright (c) " + (", ".join(authors) or f"{name} contributors")
    mit = Path("LICENSE").read_text(encoding="utf-8").split("\n\n", 2)[2]
    return f"MIT License\n\n{credit}\n\n{mit.strip()}"


def standard_library(rust, blocks):
    # cargo metadata does not include the standard library linked into both binaries
    root = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    docs = Path(root) / "share/doc/rust"
    copyright_file = (docs / "COPYRIGHT-library.html").read_bytes()
    if b"Rust Standard Library" not in copyright_file:
        raise ValueError("Check the Rust standard library notices in the toolchain")
    lines = [
        f"Rust Standard Library {rust['release']}",
        f"https://github.com/rust-lang/rust/tree/{rust['commit-hash']}/library",
        "See COPYRIGHT-library.html for copyright holders, exceptions and dependency notices.",
    ]
    for name in ("Apache-2.0", "MIT", "Unicode-3.0", "BSD-2-Clause"):
        text = (docs / "licenses" / f"{name}.txt").read_text(encoding="utf-8").strip()
        if not text:
            raise ValueError(f"Empty Rust license file for {name}")
        lines.append(f"{name} [{blocks.setdefault(text, len(blocks) + 1)}]")
    return lines, copyright_file


def collect():
    info = subprocess.check_output(["rustc", "-vV"], text=True)
    rust = dict(line.split(": ", 1) for line in info.splitlines() if ": " in line)
    version, crates = graph(rust["host"], "bluecrafting-mac")
    client, web = graph("wasm32-unknown-unknown", "bluecrafting-web")
    if version != client:
        raise ValueError("The Mac and web versions differ")
    crates.update(web)
    ordered = sorted(crates.values(), key=lambda p: (p["name"], p["version"]))
    packages = {p["name"]: p for p in ordered}
    blocks = {}
    library, copyright_file = standard_library(rust, blocks)
    lines = [
        "Bluecrafting third-party notices",
        "The links below point to the source packages used for this build.",
        "The MPL-2.0 components are unmodified. Their source is available at the listed URLs.",
        "",
        *library,
        "",
    ]
    for p in ordered:
        name, release = p["name"], p["version"]
        if not p["license"]:
            raise ValueError(f"Check the license for {name} {release}")
        texts = list(license_texts(p)) or [missing_text(p, packages)]
        ids = [str(blocks.setdefault(text, len(blocks) + 1)) for text in texts]
        lines.extend([
            f"{name} {release} ({p['license']}) [{', '.join(ids)}]",
            f"https://crates.io/api/v1/crates/{name}/{release}/download",
        ])
    for text, number in blocks.items():
        lines.extend(["", f"[{number}]", text])
    return version, "\n".join(lines) + "\n", copyright_file
