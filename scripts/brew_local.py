"""Install or upgrade a local Bluecrafting archive with Homebrew."""

import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import plistlib
import stat
from string import Template
import struct
import subprocess
import tempfile
import zipfile

from package_mac import APP, BINARY, FILES, INFO, filename, sha256, sidecar, version


TEMPLATE = Path(__file__).resolve().parents[1] / "packaging/homebrew/bluecrafting.rb.in"
TOKEN = "firilisinof/bluecrafting-local/bluecrafting"


def cask(archive):
    archive = archive.resolve(strict=True)
    digest = sha256(archive)
    if sidecar(archive).read_bytes() != f"{digest}  {archive.name}\n".encode("utf-8"):
        raise ValueError("The SHA-256 file does not match the archive")
    with zipfile.ZipFile(archive) as data:
        if sorted(data.namelist()) != sorted(f"{APP}/{name}" for name in FILES):
            raise ValueError("Expected the local Bluecrafting package")
        for entry in data.infolist():
            if not stat.S_ISREG(entry.external_attr >> 16):
                raise ValueError("The archive must contain only regular files")
        number = version(data.read(f"{APP}/{INFO}"))
        if archive.name != filename(number):
            raise ValueError("The archive name does not match its version")
        # the local build produces a single 64-bit Mach-O for the build Mac
        with data.open(f"{APP}/{BINARY}") as binary:
            magic, cpu = struct.unpack("<II", binary.read(8))
        arch = {0x0100000C: "arm64", 0x01000007: "intel"}.get(cpu)
        if magic != 0xFEEDFACF or not arch:
            raise ValueError("Unrecognized Mac executable")
    return Template(TEMPLATE.read_text(encoding="utf-8")).substitute(
        version=number, digest=digest, arch=arch, url=archive.as_uri()
    )


@contextmanager
def local_cask(repository, source):
    # Homebrew resolves qualified names in Library/Taps and rejects loose Ruby paths
    owner, tap, name = TOKEN.split("/")
    parent = repository / "Library/Taps" / owner
    link = parent / f"homebrew-{tap}"
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        (root / "Casks").mkdir()
        (root / f"Casks/{name}.rb").write_text(source, encoding="utf-8")
        created = not parent.exists()
        parent.mkdir(parents=True, exist_ok=True)
        try:
            link.symlink_to(root, target_is_directory=True)
            try:
                yield
            finally:
                if link.is_symlink() and link.readlink() == root:
                    link.unlink()
        finally:
            if created and not any(parent.iterdir()):
                parent.rmdir()


def install(action, archive):
    source = cask(archive)
    apps = Path.home() / "Applications"
    if action == "install" and os.path.lexists(apps / APP):
        raise FileExistsError(f"An app already exists at {apps / APP}")
    env = dict(os.environ, HOMEBREW_NO_AUTO_UPDATE="1")
    repository = Path(subprocess.check_output(["brew", "--repository"], env=env, text=True).strip())
    installed = subprocess.check_output(["brew", "list", "--cask", "--full-name"], text=True, env=env)
    if action == "upgrade":
        if TOKEN not in installed.splitlines() or (apps / APP).is_symlink():
            raise ValueError("Upgrade requires the locally installed Bluecrafting cask")
        version((apps / APP / INFO).read_bytes())
    elif any(name.split("/")[-1] == "bluecrafting" for name in installed.splitlines()):
        raise ValueError("Homebrew already has a Bluecrafting cask")
    apps.mkdir(exist_ok=True)
    command = ["brew", action, "--cask", "--require-sha", f"--appdir={apps}"]
    if action == "upgrade":
        command.append("--no-quit")
    with local_cask(repository, source):
        # even a failed install can record trust for the qualified cask name
        trusted = json.loads(subprocess.check_output(["brew", "trust", "--cask", "--json=v1"], env=env))
        if not isinstance(trusted, list):
            raise ValueError("Could not read the trusted Homebrew casks")
        try:
            subprocess.run([*command, TOKEN], check=True, env=env)
        finally:
            if TOKEN not in trusted:
                subprocess.run(["brew", "untrust", "--cask", TOKEN], check=True, env=env)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["install", "upgrade"])
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    try:
        install(args.action, args.archive)
    except subprocess.CalledProcessError as error:
        parser.exit(1, f"Homebrew reported an error during {error.cmd[1]}. Check the messages above.\n")
    except (OSError, ValueError, plistlib.InvalidFileException, struct.error, zipfile.BadZipFile) as error:
        parser.exit(1, f"Could not {args.action} Bluecrafting. {error}\n")
