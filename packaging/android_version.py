#!/usr/bin/env python3
"""Print the Android build name and build number for VERSION.

The build number is major * 1,000,000 + minor * 1,000 + patch, so it rises with
every release and never depends on the CI run. Minor and patch must stay
below 1000. Output is `--build-name=X.Y.Z --build-number=N`, for flutter build.
"""
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tool"))
import release  # noqa: E402


def android_version(version):
    major, minor, patch = release.parse(version)
    if minor >= 1000 or patch >= 1000 or major >= 2000:
        raise SystemExit(f"{version} is too large for an Android build number.")
    return version, major * 1_000_000 + minor * 1_000 + patch


if __name__ == "__main__":
    name, number = android_version(release.read_version())
    print(f"--build-name={name} --build-number={number}")
