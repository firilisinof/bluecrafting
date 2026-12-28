"""Archive the checked local Mac build and write its SHA-256 sidecar."""

import hashlib
from pathlib import Path
import plistlib
import re
import stat
import tempfile
import zipfile

import bundle_mac


OUTPUT = Path("target/release")
APP = "Bluecrafting.app"
BINARY = "Contents/MacOS/bluecrafting"
INFO = "Contents/Info.plist"
FILES = {
    BINARY,
    INFO,
    "Contents/Resources/Bluecrafting.icns",
    "Contents/Resources/Licenses/COPYRIGHT-library.html",
    "Contents/Resources/Licenses/DEEPSLATE-LICENSE",
    "Contents/Resources/Licenses/LICENSE",
    "Contents/Resources/Licenses/OFL.txt",
    "Contents/Resources/Licenses/Third-Party.txt",
    "Contents/Resources/web/bluecrafting_web.js",
    "Contents/Resources/web/bluecrafting_web_bg.wasm",
}


def version(plist):
    info = plistlib.loads(plist)
    number = info.get("CFBundleVersion", "")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", number) or any(
        info.get(key) != value for key, value in {
            "CFBundleIdentifier": "org.bluecrafting.app",
            "CFBundleExecutable": "bluecrafting",
            "CFBundleShortVersionString": number,
            "LSMinimumSystemVersion": "26.0",
        }.items()
    ):
        raise ValueError("Check the bundle identity, version and minimum macOS")
    return number


def filename(number):
    return f"Bluecrafting-v{number}-macOS.zip"


def sha256(archive):
    return hashlib.sha256(archive.read_bytes()).hexdigest()


def sidecar(archive):
    return archive.with_suffix(".zip.sha256")


def package(app, output):
    if app.is_symlink() or not app.is_dir():
        raise ValueError("Choose the local app bundle")
    found = set()
    for path in app.rglob("*"):
        if path.is_symlink() or not (path.is_dir() or path.is_file()):
            raise ValueError("Rejecting a link or special file in the bundle")
        if path.is_file():
            found.add(path.relative_to(app).as_posix())
    if found != FILES:
        raise ValueError(f"Unexpected or missing bundle files: {sorted(found ^ FILES)}")
    bundle_mac.check_paths(app)
    name = filename(version((app / INFO).read_bytes()))
    with tempfile.TemporaryDirectory(dir=output) as temp:
        archive = Path(temp) / name
        with zipfile.ZipFile(archive, "w") as data:
            # fixed timestamps, order and Unix permissions for the same input bundle
            for key in sorted(FILES):
                entry = zipfile.ZipInfo(f"{APP}/{key}")
                entry.create_system = 3
                mode = 0o755 if key == BINARY else 0o644
                entry.external_attr = (stat.S_IFREG | mode) << 16
                data.writestr(entry, (app / key).read_bytes(), zipfile.ZIP_DEFLATED)
        digest = sha256(archive)
        sidecar(archive).write_text(f"{digest}  {name}\n", encoding="ascii")
        archive.replace(output / name)
        sidecar(archive).replace(sidecar(output / name))
    return output / name


if __name__ == "__main__":
    result = package(OUTPUT / "bundle/macos" / APP, OUTPUT)
    print(f"Built {result} and {sidecar(result)}")
