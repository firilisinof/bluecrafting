"""Lay out a local Tauri app without invoking signing or distribution tools."""

import argparse
import json
import os
from pathlib import Path
import plistlib
import shutil
import tempfile

import notices


def check_paths(app):
    # inspect the copied files too, including compiled code, Wasm and generated notices
    directories = {Path.home(), Path.cwd(), Path(tempfile.gettempdir())}
    prefixes = [os.fsencode(str(d) + os.sep) for d in directories if d != Path(d.anchor)]
    for path in app.rglob("*"):
        if path.is_file():
            contents = path.read_bytes()
            if any(prefix in contents for prefix in prefixes):
                raise ValueError(f"Local build path in {path.relative_to(app)}")


def bundle(binary, web, output):
    mac = Path("apps/mac")
    config = json.loads((mac / "tauri.conf.json").read_text(encoding="utf-8"))
    name = config["productName"]
    version, credits, rust_notices = notices.collect()
    icon = next(mac / p for p in config["bundle"]["icon"] if p.endswith(".icns"))
    info = {
        "CFBundleName": name,
        "CFBundleDisplayName": name,
        "CFBundleIdentifier": config["identifier"],
        "CFBundlePackageType": "APPL",
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
        "CFBundleExecutable": binary.name,
        "CFBundleIconFile": icon.name,
        "CFBundleDevelopmentRegion": "en",
        "LSMinimumSystemVersion": config["bundle"]["macOS"]["minimumSystemVersion"],
        "NSHighResolutionCapable": True,
        "NSPrincipalClass": "NSApplication",
    }
    output.mkdir(parents=True, exist_ok=True)
    app = output / f"{name}.app"
    with tempfile.TemporaryDirectory(dir=output) as temp:
        staging = Path(temp) / app.name
        contents = staging / "Contents"
        resources = contents / "Resources"
        licenses = resources / "Licenses"
        (contents / "MacOS").mkdir(parents=True)
        (resources / "web").mkdir(parents=True)
        licenses.mkdir()
        (contents / "Info.plist").write_bytes(plistlib.dumps(info))
        shutil.copy(binary, contents / "MacOS")
        shutil.copy(icon, resources)
        for asset in ["bluecrafting_web.js", "bluecrafting_web_bg.wasm"]:
            shutil.copy(web / asset, resources / "web")
        for file in ["LICENSE", "apps/web/theme/OFL.txt", "crates/minecraft/DEEPSLATE-LICENSE"]:
            shutil.copy(file, licenses)
        (licenses / "Third-Party.txt").write_text(credits, encoding="utf-8")
        (licenses / "COPYRIGHT-library.html").write_bytes(rust_notices)
        check_paths(staging)
        previous = Path(temp) / "previous"
        if app.is_symlink():
            raise ValueError("The app output must not be a symlink")
        if app.exists():
            old = plistlib.loads((app / "Contents" / "Info.plist").read_bytes())
            if old.get("CFBundleIdentifier") != config["identifier"]:
                raise ValueError(f"Another app already exists at {app}")
            app.rename(previous)
        try:
            staging.rename(app)
        except OSError:
            if previous.exists():
                previous.rename(app)
            raise
    print(f"Built {app} ({version})")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("binary", "web", "output"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    bundle(args.binary, args.web, args.output)
