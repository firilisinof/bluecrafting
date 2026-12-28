"""Measure viable Rust mutations and combine the scheduled job's counts."""

import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
PARTS = {"blueprint": 1, "materials": 1, "extraction": 4, "bake": 2}
COLUMNS = {
    "caught": "CaughtMutant",
    "timeout": "Timeout",
    "missed": "MissedMutant",
    "unviable": "Unviable",
}
BAKE = "crates/minecraft/src/assets/bake/"


def run_mutants(command):
    if sys.platform != "linux":
        return subprocess.run(command, cwd=ROOT)

    import resource

    # A broken flood fill can grow its queue until the runner dies. Children
    # inherit the soft limit. Preserve a stricter one and leave the hard limit alone.
    soft, hard = resource.getrlimit(resource.RLIMIT_AS)
    limit = 8 << 30
    if soft == resource.RLIM_INFINITY or soft > limit:
        resource.setrlimit(resource.RLIMIT_AS, (limit, hard))
    try:
        return subprocess.run(command, cwd=ROOT)
    finally:
        resource.setrlimit(resource.RLIMIT_AS, (soft, hard))


def measure(scope, part):
    output = ROOT / "target/mutations" / (scope if part is None else f"{scope}-{part}")
    output.mkdir(parents=True, exist_ok=True)
    command = [
        "cargo", "mutants", "--jobs", "1", "--jobserver-tasks", "2",
        "-C=--offline", "-C=--locked", "--output", output,
    ]
    if scope == "bake":
        command += ["-p", "minecraft", "-f", BAKE + "**"]
    else:
        command += ["-p", scope]
    if part is not None:
        command += ["--shard", f"{part}/{PARTS[scope]}"]
    result = run_mutants(command)
    # cargo-mutants returns 2 for survivors and 3 for timeouts. Score both below.
    if result.returncode not in (0, 2, 3):
        raise SystemExit(f"cargo mutants failed for {scope} (exit {result.returncode})")
    return output / "mutants.out"


def read_counts(scope, directory):
    plan = json.loads((directory / "mutants.json").read_text())
    data = json.loads((directory / "outcomes.json").read_text())
    rows = data["outcomes"]
    if not data["end_time"] or not plan or not rows:
        raise ValueError(f"{scope} has no complete run")
    if rows[0]["scenario"] != "Baseline" or rows[0]["summary"] != "Success":
        raise ValueError(f"{scope} failed before any mutation")
    prefix = BAKE if scope == "bake" else f"crates/{scope}/"
    if any(not entry["file"].startswith(prefix) for entry in plan):
        raise ValueError(f"Unexpected source file in {scope}")
    tested = Counter(row["scenario"]["Mutant"]["name"] for row in rows[1:])
    if len(tested) != len(plan) or tested != Counter(change["name"] for change in plan):
        raise ValueError(f"Missing or repeated results for {scope}")
    if any(
        row["summary"] == "Timeout" and row["phase_results"][-1]["phase"] != "Test"
        for row in rows[1:]
    ):
        raise ValueError(f"Build timed out in {scope}")
    summaries = Counter(row["summary"] for row in rows[1:])
    counts = {column: summaries[name] for column, name in COLUMNS.items()}
    if sum(counts.values()) != len(plan) or data["total_mutants"] != len(plan):
        raise ValueError(f"Unclassified results for {scope}")
    if any(counts[column] != data[column] for column in COLUMNS):
        raise ValueError(f"Inconsistent totals for {scope}")
    return counts


def collect(directory, scope):
    total = Counter()
    for part in range(PARTS[scope]):
        path = directory / f"{scope}-{part}.json"
        counts = json.loads(path.read_text())
        if (
            set(counts) != set(COLUMNS)
            or any(type(n) is not int or n < 0 for n in counts.values())
            or not sum(counts.values())
        ):
            raise ValueError(f"Invalid counts in {path.name}")
        total.update(counts)
    return total


def report(scope, counts):
    caught, timeout, missed, unviable = (counts[k] for k in COLUMNS)
    viable = caught + timeout + missed
    if not viable:
        raise ValueError(f"No viable mutations for {scope}")
    print(
        f"{scope}  {caught} caught, {timeout} timed out, {missed} missed, {unviable} unviable"
        f"  ({caught + timeout}/{viable} = {(caught + timeout) / viable:.2%})"
    )
    if scope != "bake" and 100 * (caught + timeout) < 80 * viable:
        print(f"FAIL: {scope} caught less than 80% of viable mutations", file=sys.stderr)
        return False
    return True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scope", nargs="?", default="all", choices=(*PARTS, "all", "collect"))
    parser.add_argument("--part", type=int, help="Run one zero-based split for CI")
    args = parser.parse_args()
    directory = ROOT / "target/mutation-counts"
    if args.scope in ("all", "collect"):
        if args.part is not None:
            parser.error("--part needs a single crate or bake")
        results = []
        for scope in PARTS:
            if args.scope == "collect":
                counts = collect(directory, scope)
            else:
                counts = read_counts(scope, measure(scope, None))
            results.append(report(scope, counts))
        return 0 if all(results) else 1
    if args.part is not None and not 0 <= args.part < PARTS[args.scope]:
        parser.error(f"Invalid part for {args.scope}")
    counts = read_counts(args.scope, measure(args.scope, args.part))
    if args.part is None:
        return 0 if report(args.scope, counts) else 1
    # Compare the whole crate to its target only after all of its parts finish.
    directory.mkdir(parents=True, exist_ok=True)
    (directory / f"{args.scope}-{args.part}.json").write_text(json.dumps(counts) + "\n")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, IndexError, KeyError, TypeError) as error:
        sys.exit(f"Invalid mutation results: {error}")
