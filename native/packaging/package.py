"""Run from native/ with Python 3.11+. Never glob the Cargo target directory."""

import argparse
import os
import re
import shutil
import struct
import subprocess
import tempfile
import tomllib
from pathlib import Path

TARGET = "x86_64-pc-windows-msvc"
OUTPUT = Path("target/installer")


def msi_version(version):
    number = r"(0|[1-9][0-9]*)"
    match = re.fullmatch(rf"{number}\.{number}\.{number}(?:-dev\.{number})?", version)
    if not match:
        raise ValueError(f"Unsupported native version: {version}")
    major, minor, patch, dev = map(int, match.groups("99"))
    if not (1 <= major <= 255 and minor <= 255 and patch <= 654 and 1 <= dev <= 99):
        raise ValueError(f"Outside MSI mapping range: {version}")
    if match[4] and dev == 99:
        raise ValueError("Slot 99 is reserved for stable builds")
    return f"{major}.{minor}.{patch * 100 + dev}"


def validate(tag):
    package = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf8"))["package"]
    version = package["version"]
    locked = tomllib.loads(Path("Cargo.lock").read_text(encoding="utf8"))["package"]
    local = [
        p["version"]
        for p in locked
        if p["name"] == package["name"] and "source" not in p
    ]
    if local != [version]:
        raise ValueError("Cargo.lock disagrees with Cargo.toml")
    if tag is not None and ("-" in version or tag != "native-v" + version):
        raise ValueError("Expected a native-vX.Y.Z tag matching stable Cargo metadata")
    print(f"{version} -> MSI {msi_version(version)}", flush=True)
    return version


def authenticode(path):
    if os.getenv("NATIVE_PFX_BASE64") or os.getenv("NATIVE_PFX_PASSWORD"):
        subprocess.run(
            ["pwsh", "-NoProfile", "-File", "packaging/authenticode.ps1", path],
            check=True,
        )
    else:
        print("No Authenticode certificate configured; skipping Windows signing.")


def package(version):
    output = OUTPUT / version
    output.mkdir(parents=True, exist_ok=False)
    msi = output / f"DraftGapPlus-{version}-windows-x86_64.msi"
    with tempfile.TemporaryDirectory(dir=OUTPUT.resolve()) as tmp:
        stage = Path(tmp)
        exe = stage / "draftgap-native.exe"
        shutil.copyfile(Path("target") / TARGET / "release" / exe.name, exe)
        authenticode(exe)
        # A single PNG-backed ICO entry, using the same artwork as the tray.
        png = Path("assets/icons/32x32.png").read_bytes()
        if png[:8] != b"\x89PNG\r\n\x1a\n" or struct.unpack_from(">II", png, 16) != (
            32,
            32,
        ):
            raise ValueError("Expected 32x32 PNG")
        header = struct.pack("<HHHBBBBHHII", 0, 1, 1, 32, 32, 0, 0, 1, 32, len(png), 22)
        (stage / "DraftGap.ico").write_bytes(header + png)
        subprocess.run(
            [
                "wix",
                "build",
                "packaging/Installer.wxs",
                "-arch",
                "x64",
                "-d",
                "MsiVersion=" + msi_version(version),
                "-d",
                "Stage=" + tmp,
                "-intermediateFolder",
                tmp,
                "-pdbtype",
                "none",
                "-o",
                msi,
            ],
            check=True,
        )
    authenticode(msi)
    subprocess.run(
        [
            "powershell.exe",
            "-NoProfile",
            "-File",
            "packaging/check-msi.ps1",
            "-Path",
            msi,
            "-Version",
            msi_version(version),
        ],
        check=True,
    )
    shutil.copyfile("packaging/INSTALL.md", output / "INSTALL.md")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--tag")
    parser.add_argument("--build", action="store_true")
    args = parser.parse_args()
    version = validate(args.tag)
    if args.build:
        package(version)
    elif os.getenv("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf8") as out:
            print("version=" + version, file=out)
