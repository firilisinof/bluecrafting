"""Verify the local archive, Homebrew input and temporary link without installing."""

import json
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import brew_local
import package_mac as mac


class MacPackage(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.app = ROOT / mac.OUTPUT / "bundle/macos" / mac.APP
        self.number = mac.version((self.app / mac.INFO).read_bytes())
        self.archive = ROOT / mac.OUTPUT / mac.filename(self.number)

    def test_exact_files_modes_and_repeatable_digest(self):
        with zipfile.ZipFile(self.archive) as data:
            self.assertEqual(data.namelist(), [f"{mac.APP}/{k}" for k in sorted(mac.FILES)])
            for entry in data.infolist():
                key = entry.filename.split("/", 1)[1]
                mode = 0o755 if key == mac.BINARY else 0o644
                self.assertEqual(entry.external_attr >> 16, stat.S_IFREG | mode)
                self.assertEqual(data.read(entry), (self.app / key).read_bytes())
        second = mac.package(self.app, self.root)
        self.assertEqual(mac.sha256(second), mac.sha256(self.archive))
        self.assertEqual(mac.sidecar(self.archive).read_text(), f"{mac.sha256(second)}  {second.name}\n")

    def test_unexpected_files_and_links_leave_previous_output_alone(self):
        app = self.root / mac.APP
        shutil.copytree(self.app, app)
        previous = self.root / self.archive.name
        previous.write_bytes(b"previous")
        extra = app / "unexpected"
        extra.write_bytes(b"private")
        with self.assertRaisesRegex(ValueError, "Unexpected"):
            mac.package(app, self.root)
        extra.unlink()
        (app / mac.INFO).unlink()
        (app / mac.INFO).symlink_to(self.app / mac.INFO)
        with self.assertRaisesRegex(ValueError, "link"):
            mac.package(app, self.root)
        self.assertEqual(previous.read_bytes(), b"previous")
        self.assertFalse(mac.sidecar(previous).exists())

    def test_cask_quotes_paths_and_verifies_checksum_before_installation(self):
        folder = self.root / 'build "#{escaped}"'
        folder.mkdir()
        archive = folder / self.archive.name
        shutil.copyfile(self.archive, archive)
        shutil.copyfile(mac.sidecar(self.archive), mac.sidecar(archive))
        source = brew_local.cask(archive)
        self.assertIn(f'url "{archive.resolve().as_uri()}"', source)
        self.assertNotIn("#{", source)
        self.assertIn(f'sha256 "{mac.sha256(archive)}"', source)
        self.assertIn(f'version "{self.number}"', source)
        cpu = subprocess.check_output(["lipo", "-archs", self.app / mac.BINARY], text=True).strip()
        self.assertIn("depends_on arch: :" + {"arm64": "arm64", "x86_64": "intel"}[cpu], source)
        archive.write_bytes(b"changed")
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            brew_local.install("install", archive)

    def test_cleanup_on_brew_failure_and_no_replacement_of_existing_tap(self):
        link = self.root / "Library/Taps/firilisinof/homebrew-bluecrafting-local"
        with self.assertRaisesRegex(RuntimeError, "test failure"):
            with brew_local.local_cask(self.root, "fixture"):
                self.assertEqual((link / "Casks/bluecrafting.rb").read_text(), "fixture")
                raise RuntimeError("test failure")
        self.assertFalse(link.is_symlink())
        link.mkdir(parents=True)
        with self.assertRaises(FileExistsError):
            with brew_local.local_cask(self.root, "fixture"):
                self.fail("Existing tap was replaced")
        self.assertTrue(link.is_dir())
        self.assertEqual(list(link.iterdir()), [])

    @patch("brew_local.subprocess.run")
    @patch("brew_local.subprocess.check_output")
    def test_restore_only_new_trust_on_install_failure(self, output, run):
        token = brew_local.TOKEN
        for before in ([], [token]):
            with self.subTest(before=before), patch.object(Path, "home", return_value=self.root):
                output.side_effect = [str(self.root), "", json.dumps(before)]
                run.reset_mock()
                run.side_effect = [subprocess.CalledProcessError(1, ["brew", "install"]), None]
                with self.assertRaises(subprocess.CalledProcessError):
                    brew_local.install("install", self.archive)
                commands = [call.args[0] for call in run.call_args_list]
                self.assertIn("--require-sha", commands[0])
                self.assertEqual(commands[0][-1], token)
                self.assertEqual(commands[1:], [] if before else [["brew", "untrust", "--cask", token]])


if __name__ == "__main__":
    unittest.main()
