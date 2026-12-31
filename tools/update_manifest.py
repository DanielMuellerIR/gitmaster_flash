#!/usr/bin/env python3
"""Paketbelege am Bauort erzeugen und vor der Signatur gemeinsam validieren."""
import argparse
import hashlib
import json
from pathlib import Path
import tomllib

PACKAGES = {
    "darwin-aarch64-app": ("macos-arm64.app.tar.gz", "arm64", "app.tar.gz"),
    "linux-x86_64-appimage": ("linux-x64.AppImage", "x64", "AppImage"),
    "linux-x86_64-deb": ("linux-x64.deb", "x64", "deb"),
    "windows-aarch64-nsis": ("windows-arm64-setup.exe", "arm64", "nsis"),
    "windows-x86_64-nsis": ("windows-x64-setup.exe", "x64", "nsis"),
}


def measure(folder, platform, version):
    suffix, arch, kind = PACKAGES[platform]
    name = "Gitmaster-Flash-" + suffix
    digest = hashlib.sha256()
    size = 0
    with (folder / name).open("rb") as stream:
        while chunk := stream.read(1024 * 1024):
            digest.update(chunk)
            size += len(chunk)
    if not size:
        raise SystemExit(f"Leeres Paket: {platform}")
    return dict(file=name, version=version, arch=arch, format=kind, size=size,
                sha256=digest.hexdigest())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("platform", choices=[*PACKAGES, "merge"])
    args = parser.parse_args()
    version = tomllib.loads((Path(__file__).resolve().parents[1] / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    if args.platform != "merge":
        dest = args.folder / (args.platform + ".json")
        result = measure(args.folder, args.platform, version)
    else:
        dest = args.folder / "build-manifest.json"
        records = {}
        for platform in PACKAGES:
            record = json.loads((args.folder / (platform + ".json")).read_text(encoding="utf-8"))
            if not isinstance(record, dict) or record != measure(args.folder, platform, version):
                raise SystemExit(f"Paket stimmt nicht mit dem Baunachweis überein: {platform}")
            records[platform] = record
        result = dict(version=version, platforms=records)
    with dest.open("x", encoding="utf-8") as output:
        json.dump(result, output, indent=2)
        output.write("\n")


if __name__ == "__main__":
    main()
