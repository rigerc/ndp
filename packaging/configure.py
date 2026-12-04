#!/usr/bin/env python3
"""Write the cargo-packager configuration for this platform.

Identity comes from project.json and VERSION, so nothing is copied by hand.
Signing is switched on only when its environment variables are present:
  APPLE_SIGNING_IDENTITY          macOS code signing identity
  WINDOWS_CERTIFICATE_THUMBPRINT  thumbprint of a certificate in the Windows store
"""
import argparse
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FORMATS = {"linux": ["appimage", "deb"], "macos": ["dmg"], "windows": ["nsis"]}


def build(root, platform, binaries_dir, out_dir, env):
    project = json.loads((root / "project.json").read_text())
    config = {
        # Without `name`, cargo-packager 0.11 searches for a Cargo package and fails.
        "name": project["name"].lower(),
        "productName": project["name"],
        "version": (root / "VERSION").read_text().strip(),
        "identifier": project["applicationId"],
        "description": project["description"],
        "authors": [project["author"]],
        "homepage": f"https://github.com/{project['repo']}",
        "licenseFile": str(root / "LICENSE"),
        "category": "Music",
        "formats": FORMATS[platform],
        "outDir": str(out_dir),
        "binariesDir": str(binaries_dir),
        "binaries": [{"path": "ndp", "main": True}],
        "icons": [str(root / "packaging/icons" / name) for name in icons(platform)],
    }
    if platform == "linux":
        config["deb"] = {"depends": ["libasound2t64 | libasound2", "libfontconfig1"]}
    if platform == "macos":
        config["macos"] = {"minimumSystemVersion": "12.0"}
        if env.get("APPLE_SIGNING_IDENTITY"):
            config["macos"]["signingIdentity"] = env["APPLE_SIGNING_IDENTITY"]
    if platform == "windows":
        thumbprint = env.get("WINDOWS_CERTIFICATE_THUMBPRINT")
        if thumbprint:
            config["windows"] = {
                "certificateThumbprint": thumbprint,
                "digestAlgorithm": "sha256",
                "timestampUrl": "http://timestamp.digicert.com",
            }
    return config


def icons(platform):
    return {
        "linux": ["32x32.png", "128x128.png", "256x256.png", "512x512.png"],
        "macos": ["segue.icns"],
        "windows": ["segue.ico"],
    }[platform]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--platform", choices=FORMATS, required=True)
    parser.add_argument("--binaries-dir", type=Path, default=ROOT / "target/release")
    parser.add_argument("--out-dir", type=Path, default=ROOT / "dist/packages")
    parser.add_argument("--output", type=Path, default=ROOT / "dist/packager.json")
    args = parser.parse_args()
    config = build(ROOT, args.platform, args.binaries_dir.resolve(), args.out_dir.resolve(), os.environ)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(config, indent=2) + "\n")
    print(args.output)


if __name__ == "__main__":
    main()
