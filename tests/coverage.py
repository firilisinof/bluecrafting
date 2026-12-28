"""Measure production Rust line coverage for the server and five shared crates."""

import argparse
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
IGNORE_REGEX = re.compile(
    r"(^|/)(tests/|tests\.rs|properties\.rs|examples/|audit(/|\.)|bin/terrain_probe/)"
)
PARTS = (
    "crates/blueprint",
    "crates/extraction",
    "crates/materials",
    "crates/minecraft",
    "crates/renderer",
    "apps/server",
)


def cfg_test_lines(source: str) -> set[int]:
    """Return 1-indexed line numbers inside #[cfg(test)] items."""
    excluded: set[int] = set()
    total_lines = len(source.splitlines())
    n = len(source)
    i = 0
    line = 1
    in_line_comment = False
    block_comment = 0
    in_string = False
    in_char = False
    raw_hashes = -1
    tokens: list[tuple[int, str]] = []
    while i < n:
        ch = source[i]
        if ch == "\n":
            line += 1
            in_line_comment = False
            i += 1
            continue
        if in_line_comment:
            i += 1
            continue
        if block_comment > 0:
            if ch == "/" and i + 1 < n and source[i + 1] == "*":
                block_comment += 1
                i += 2
            elif ch == "*" and i + 1 < n and source[i + 1] == "/":
                block_comment -= 1
                i += 2
            else:
                i += 1
            continue
        if raw_hashes >= 0:
            if ch == '"':
                end = i + 1
                while end < n and end - (i + 1) < raw_hashes and source[end] == "#":
                    end += 1
                if end - (i + 1) == raw_hashes:
                    raw_hashes = -1
                    i = end
                    continue
            i += 1
            continue
        if in_string:
            if ch == "\\" and i + 1 < n:
                i += 2
                continue
            if ch == '"':
                in_string = False
            i += 1
            continue
        if in_char:
            if ch == "\\" and i + 1 < n:
                i += 2
                continue
            if ch == "'":
                in_char = False
            i += 1
            continue
        if ch == "/" and i + 1 < n:
            nxt = source[i + 1]
            if nxt == "/":
                in_line_comment = True
                i += 2
                continue
            if nxt == "*":
                block_comment = 1
                i += 2
                continue
        if ch in ("r", "b") and i + 1 < n:
            j = i + 1
            if ch == "b" and j < n and source[j] == "r":
                j += 1
            if ch == "r" or j > i + 1:
                hashes = 0
                while j < n and source[j] == "#":
                    hashes += 1
                    j += 1
                if j < n and source[j] == '"':
                    raw_hashes = hashes
                    i = j + 1
                    continue
        if ch == '"':
            in_string = True
            i += 1
            continue
        if ch == "'" and i + 2 < n:
            if source[i + 1] == "\\" or source[i + 2] == "'":
                in_char = True
                i += 1
                continue
        if ch == "#" and source[i:].startswith("#[cfg(test)]"):
            tokens.append((line, "CFG_TEST"))
            i += len("#[cfg(test)]")
            continue
        if ch in "{};":
            tokens.append((line, ch))
        i += 1

    idx = 0
    while idx < len(tokens):
        tline, tok = tokens[idx]
        if tok != "CFG_TEST":
            idx += 1
            continue
        start_line = tline
        idx += 1
        depth = 0
        end_line = start_line
        while idx < len(tokens):
            ln, tk = tokens[idx]
            idx += 1
            if tk == ";" and depth == 0:
                end_line = ln
                break
            if tk == "{":
                depth += 1
            elif tk == "}":
                depth -= 1
                if depth == 0:
                    end_line = ln
                    break
        for ln in range(start_line, min(end_line, total_lines) + 1):
            excluded.add(ln)
    return excluded


def part_for(rel: str) -> str | None:
    for part in PARTS:
        if rel.startswith(part + "/"):
            return part
    return None


def parse_lcov(text: str) -> dict[str, list[int]]:
    measured = {p: set() for p in PARTS}
    covered = {p: set() for p in PARTS}
    root = ROOT.resolve()
    root_str = str(root) + os.sep
    current_part: str | None = None
    excluded: set[int] = set()

    for raw in text.splitlines():
        if raw.startswith("SF:"):
            filename = raw[3:]
            path = Path(filename).resolve()
            try:
                rel = path.relative_to(root).as_posix()
            except ValueError:
                if filename.startswith(root_str):
                    rel = filename[len(root_str) :].replace("\\", "/")
                else:
                    current_part = None
                    continue
            part = part_for(rel)
            if not part or IGNORE_REGEX.search(rel) or not path.is_file():
                current_part = None
                continue
            current_part = part
            excluded = cfg_test_lines(path.read_text(encoding="utf-8"))
        elif raw == "end_of_record":
            current_part = None
            excluded = set()
        elif current_part and raw.startswith("DA:"):
            parts = raw[3:].split(",")
            line_no = int(parts[0])
            hits = int(parts[1])
            if line_no in excluded:
                continue
            # Several records can describe the same line. A hit in any one covers it.
            measured[current_part].add((path, line_no))
            if hits > 0:
                covered[current_part].add((path, line_no))
    return {p: [len(covered[p]), len(measured[p])] for p in PARTS}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--from-lcov", type=Path, help="Read an existing lcov file")
    parser.add_argument(
        "--min-total", type=float, help="Fail if total line coverage is below this percent"
    )
    parser.add_argument(
        "--min-server", type=float, help="Fail if apps/server line coverage is below this percent"
    )
    args = parser.parse_args()

    if args.from_lcov:
        lcov = args.from_lcov.read_text(encoding="utf-8")
    else:
        cmd = [
            "cargo",
            "llvm-cov",
            "--locked",
            "--workspace",
            "--exclude",
            "bluecrafting-web",
            "--exclude",
            "bluecrafting-mac",
            "--lcov",
        ]
        proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
        if proc.returncode != 0:
            sys.stderr.write(proc.stderr)
            raise SystemExit(proc.returncode)
        lcov = proc.stdout

    report(parse_lcov(lcov), args.min_total, args.min_server)


def report(
    totals: dict[str, list[int]], min_total: float | None, min_server: float | None
) -> None:
    missing = [part for part in PARTS if part not in totals or not totals[part][1]]
    if missing:
        raise SystemExit(f"Missing production coverage for {', '.join(missing)}")
    all_cov = sum(totals[part][0] for part in PARTS)
    all_tot = sum(totals[part][1] for part in PARTS)

    print("| Part | Lines | Covered |")
    print("| --- | ---: | ---: |")
    for part in PARTS:
        cov, tot = totals[part]
        pct = 100.0 * cov / tot
        print(f"| `{part}` | {tot:,} | {pct:.1f}% |")
    total_pct = 100.0 * all_cov / all_tot
    server_cov, server_tot = totals["apps/server"]
    server_pct = 100.0 * server_cov / server_tot
    print(f"| Total | {all_tot:,} | {total_pct:.1f}% |")

    failed = False
    if min_total is not None and total_pct + 1e-9 < min_total:
        print(
            f"FAIL: total coverage {total_pct:.2f}% is below {min_total:.2f}%",
            file=sys.stderr,
        )
        failed = True
    if min_server is not None and server_pct + 1e-9 < min_server:
        print(
            f"FAIL: server coverage {server_pct:.2f}% is below {min_server:.2f}%",
            file=sys.stderr,
        )
        failed = True
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
