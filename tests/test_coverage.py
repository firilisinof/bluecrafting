"""Check which sources count and how the coverage limits apply."""

from contextlib import redirect_stderr, redirect_stdout
import io
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import coverage


class CoverageReport(unittest.TestCase):
    def test_client_code_and_tests_cannot_raise_the_total(self):
        with TemporaryDirectory() as tmp, patch.object(coverage, "ROOT", Path(tmp)):
            def record(name):
                path = Path(tmp) / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("fn app() {}\n#[cfg(test)]\nmod tests { fn check() {} }\n")
                return f"SF:{path}\nDA:1,0\nDA:3,1\nend_of_record\n"

            sources = [
                "crates/renderer/src/lib.rs",
                "crates/renderer/tests/mesh.rs",
                "apps/web/src/lib.rs",
                "apps/mac/src/main.rs",
            ]
            report = "".join(record(name) for name in sources)
            totals = coverage.parse_lcov(report)
            self.assertCountEqual(
                totals,
                [
                    "crates/blueprint", "crates/extraction", "crates/materials",
                    "crates/minecraft", "crates/renderer", "apps/server",
                ],
            )
            self.assertEqual(totals["crates/renderer"], [0, 1])
            self.assertEqual(sum(lines for _, lines in totals.values()), 1)

    def test_overlapping_records_cover_each_source_line_once(self):
        with TemporaryDirectory() as tmp, patch.object(coverage, "ROOT", Path(tmp)):
            path = Path(tmp) / "apps/server/src/lib.rs"
            path.parent.mkdir(parents=True)
            path.write_text("fn start() {}\nfn stop() {}\n")
            other = path.with_name("access.rs")
            other.write_text("fn check() {}\n")
            first = f"SF:{path}\nDA:1,1\nDA:2,0\nend_of_record\n"
            second = f"SF:{path}\nDA:1,4\nDA:2,1\nend_of_record\n"
            separate = f"SF:{other}\nDA:1,0\nend_of_record\n"
            for report in [first + second, second + first, second + second]:
                self.assertEqual(coverage.parse_lcov(report + separate)["apps/server"], [2, 3])

    def test_the_other_components_cannot_hide_a_missing_report(self):
        for part in coverage.PARTS:
            totals = {p: [1, 1] for p in coverage.PARTS}
            totals[part] = [0, 0]
            with self.subTest(part=part), self.assertRaisesRegex(SystemExit, part):
                coverage.report(totals, 93.5, 91.1)

    def test_limits_apply_before_rounding(self):
        totals = {p: [9350, 10000] for p in coverage.PARTS}
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()) as errors:
            coverage.report(totals, 93.5, 91.1)
            totals["crates/renderer"][0] -= len(totals)
            with self.assertRaises(SystemExit):
                coverage.report(totals, 93.5, 91.1)
            self.assertIn("total coverage 93.49%", errors.getvalue())
            totals["crates/renderer"][0] = 10000
            totals["apps/server"][0] = 9110
            coverage.report(totals, 93.5, 91.1)
            totals["apps/server"][0] -= 1
            with self.assertRaises(SystemExit):
                coverage.report(totals, 93.5, 91.1)
            self.assertIn("server coverage 91.09%", errors.getvalue())


if __name__ == "__main__":
    unittest.main()
