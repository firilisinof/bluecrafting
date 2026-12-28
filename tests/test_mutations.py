"""Small checks for the scheduled mutation report. No Rust builds required."""

from contextlib import redirect_stderr, redirect_stdout
import io
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from textwrap import dedent
import unittest

from mutations import collect, read_counts, report, run_mutants


class MutationReport(unittest.TestCase):
    @unittest.skipUnless(sys.platform == "linux", "address space limit needs Linux")
    def test_child_cannot_reserve_eight_gibibytes(self):
        import resource

        before = resource.getrlimit(resource.RLIMIT_AS)
        # Reserve address space without touching the pages.
        probe = dedent("""\
            import errno, mmap, resource, sys
            if resource.getrlimit(resource.RLIMIT_AS)[0] != int(sys.argv[1]):
                raise SystemExit("unexpected address space limit")
            mmap.mmap(-1, 1 << 20).close()
            try:
                mmap.mmap(-1, 8 << 30, prot=mmap.PROT_READ).close()
            except OSError as error:
                if error.errno != errno.ENOMEM:
                    raise
            else:
                raise SystemExit("test process could reserve 8 GiB")
        """)
        expected = 8 << 30 if before[0] == resource.RLIM_INFINITY else min(before[0], 8 << 30)
        result = run_mutants([sys.executable, "-c", probe, str(expected)])
        self.assertEqual(result.returncode, 0)
        self.assertEqual(resource.getrlimit(resource.RLIMIT_AS), before)

    def test_compare_without_rounding_or_counting_unbuildable_changes(self):
        counts = dict(caught=7, timeout=1, missed=2, unviable=90)
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()) as errors:
            self.assertTrue(report("blueprint", counts))
            below = dict(caught=7999, timeout=0, missed=2001, unviable=0)
            self.assertFalse(report("materials", below))
            self.assertIn("materials", errors.getvalue())
            self.assertTrue(report("bake", below))

    def test_split_runs_contribute_counts_instead_of_equal_percentages(self):
        with TemporaryDirectory() as tmp:
            directory = Path(tmp)
            for i, (caught, missed) in enumerate([(0, 1), (0, 1), (3, 0), (5, 0)]):
                counts = dict(caught=caught, missed=missed, timeout=0, unviable=5 - caught - missed)
                (directory / f"extraction-{i}.json").write_text(json.dumps(counts))
            whole = collect(directory, "extraction")
            self.assertEqual(whole, dict(caught=8, missed=2, timeout=0, unviable=10))
            (directory / "extraction-2.json").unlink()
            with self.assertRaises(FileNotFoundError):
                collect(directory, "extraction")

    def test_repeating_a_caught_change_in_both_files_cannot_raise_the_score(self):
        # Counting "crop" twice would raise the caught share from 75% to 80%.
        names = ["crop", "name", "mask", "crop", "layer"]
        plan = [{"file": "crates/blueprint/src/lib.rs", "name": name} for name in names]
        rows = [{"scenario": "Baseline", "summary": "Success"}]
        for change in plan:
            summary = "MissedMutant" if change["name"] == "layer" else "CaughtMutant"
            rows.append({"scenario": {"Mutant": change}, "summary": summary})
        data = dict(
            caught=4, timeout=0, missed=1, unviable=0,
            end_time="finished", total_mutants=5, outcomes=rows,
        )
        with TemporaryDirectory() as tmp:
            directory = Path(tmp)
            (directory / "mutants.json").write_text(json.dumps(plan))
            (directory / "outcomes.json").write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "repeated"):
                read_counts("blueprint", directory)

    def test_only_a_complete_run_can_credit_a_test_timeout(self):
        change = {"file": "crates/blueprint/src/lib.rs", "name": "example"}
        result = {
            "summary": "Timeout",
            "scenario": {"Mutant": change},
            "phase_results": [{"phase": "Test"}],
        }
        total = dict(caught=0, timeout=1, missed=0, unviable=0)
        data = dict(
            total, end_time="finished", total_mutants=1,
            outcomes=[{"scenario": "Baseline", "summary": "Success"}, result],
        )
        with TemporaryDirectory() as tmp:
            directory = Path(tmp)
            (directory / "mutants.json").write_text(json.dumps([change]))

            def read():
                (directory / "outcomes.json").write_text(json.dumps(data))
                return read_counts("blueprint", directory)

            self.assertEqual(read(), total)
            result["phase_results"] = [{"phase": "Build"}]
            with self.assertRaisesRegex(ValueError, "Build timed out"):
                read()
            data["outcomes"].pop()
            with self.assertRaisesRegex(ValueError, "Missing"):
                read()
            data["outcomes"][0]["summary"] = "Failure"
            with self.assertRaisesRegex(ValueError, "before any mutation"):
                read()


if __name__ == "__main__":
    unittest.main()
