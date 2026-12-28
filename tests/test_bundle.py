"""Verify the assembled Mac app and the fail-closed checks used before replacement."""

import json
import os
from pathlib import Path
import plistlib
import re
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import bundle_mac


class MacBundle(unittest.TestCase):
    def test_installed_files(self):
        contents = ROOT / "target/release/bundle/macos/Bluecrafting.app/Contents"
        config = json.loads((ROOT / "apps/mac/tauri.conf.json").read_text())
        info = plistlib.loads((contents / "Info.plist").read_bytes())
        version = json.loads(subprocess.check_output([
            "cargo", "metadata", "--locked", "--offline", "--format-version", "1", "--no-deps"
        ]))["packages"]
        self.assertEqual({p["version"] for p in version}, {info["CFBundleVersion"]})
        self.assertEqual(info["CFBundleVersion"], info["CFBundleShortVersionString"])
        self.assertEqual(info["CFBundleName"], config["productName"])
        self.assertEqual(info["CFBundleIdentifier"], config["identifier"])
        self.assertEqual(info["LSMinimumSystemVersion"], config["bundle"]["macOS"]["minimumSystemVersion"])
        executable = contents / "MacOS" / info["CFBundleExecutable"]
        self.assertTrue(os.access(executable, os.X_OK))
        load = subprocess.check_output(["otool", "-l", executable], text=True)
        self.assertEqual(re.findall(r"^\s+minos (\S+)", load, re.M), [info["LSMinimumSystemVersion"]])
        libs = subprocess.check_output(["otool", "-L", executable], text=True)
        for lib in libs.splitlines()[1:]:
            self.assertTrue(lib.strip().startswith(("/System/Library/", "/usr/lib/")), lib)
        resources = contents / "Resources"
        self.assertTrue((resources / info["CFBundleIconFile"]).read_bytes().startswith(b"icns"))
        self.assertTrue((resources / "web/bluecrafting_web_bg.wasm").read_bytes().startswith(b"\0asm"))
        self.assertIn("WebAssembly", (resources / "web/bluecrafting_web.js").read_text())
        licenses = resources / "Licenses"
        for path in ["LICENSE", "apps/web/theme/OFL.txt", "crates/minecraft/DEEPSLATE-LICENSE"]:
            self.assertEqual((licenses / Path(path).name).read_bytes(), (ROOT / path).read_bytes())
        notices = (licenses / "Third-Party.txt").read_text()
        rust = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
        docs = rust / "share/doc/rust"
        report = "COPYRIGHT-library.html"
        self.assertIn("Rust Standard Library", notices)
        self.assertIn(report, notices)
        self.assertEqual((licenses / report).read_bytes(), (docs / report).read_bytes())
        for name in ("Apache-2.0", "MIT", "Unicode-3.0", "BSD-2-Clause"):
            self.assertIn((docs / "licenses" / f"{name}.txt").read_text().strip(), notices)
        for crate in ("tauri", "wasm-bindgen", "leptos", "sqlx", "selectors"):
            self.assertIn(f"/crates/{crate}/", notices)
        bundle_mac.check_paths(contents)

    @patch("bundle_mac.notices.collect", return_value=("1.0.0", "notices", b"report"))
    def test_rejects_embedded_paths_without_replacing_previous_app(self, collect):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            binary = out / "bluecrafting"
            wasm = out / "bluecrafting_web_bg.wasm"
            js = out / "bluecrafting_web.js"
            for file in (binary, wasm, js):
                file.write_bytes(b"ok")
            previous = out / "Bluecrafting.app"
            bundle_mac.bundle(binary, out, out)
            for path, directory in [(binary, Path.home()), (wasm, ROOT), (js, out)]:
                with self.subTest(path=path.name):
                    path.write_bytes(b"\0" + os.fsencode(directory / "source.rs") + b"\0")
                    with self.assertRaisesRegex(ValueError, "Local build path"):
                        bundle_mac.bundle(binary, out, out)
                    path.write_bytes(b"ok")
            collect.return_value = ("2.0.0", "notices", os.fsencode(ROOT / "private"))
            with self.assertRaisesRegex(ValueError, "COPYRIGHT-library"):
                bundle_mac.bundle(binary, out, out)
            collect.return_value = ("2.0.0", str(ROOT / "private"), b"report")
            with self.assertRaisesRegex(ValueError, "Third-Party"):
                bundle_mac.bundle(binary, out, out)
            old = plistlib.loads((previous / "Contents/Info.plist").read_bytes())
            self.assertEqual(old["CFBundleVersion"], "1.0.0")


if __name__ == "__main__":
    unittest.main()
