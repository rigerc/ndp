#!/usr/bin/env python3
"""Build the desktop installers for this platform and collect them for release.

Run `cargo build --release --locked -p ndp-app --bin ndp` first, and have
cargo-packager on the PATH (see docs/RELEASING.md). Files land in --dest named
<name>-<version>-<os>-<arch>.<extension>. Signing is described in configure.py.
"""
import argparse
import json
import os
from pathlib import Path
import platform as host
import shutil
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).parent))
import configure  # noqa: E402

ROOT = configure.ROOT
SUFFIXES = {".AppImage", ".deb", ".dmg", ".exe"}
ARCHES = {"x86_64": "x86_64", "amd64": "x86_64", "arm64": "aarch64", "aarch64": "aarch64"}


def run(command, env, cwd=None):
    print("+", " ".join(map(str, command)), flush=True)
    return subprocess.run(command, env=env, cwd=cwd).returncode


def package_linux_appimage(packager, config_path, out_dir, env):
    """cargo-packager 0.11 writes AppRun as mode 0744, which current appimagetool
    rejects. Fix the mode and rerun the script it generated."""
    command = [packager, "--config", str(config_path), "--formats", "appimage"]
    if run(command, env) == 0:
        return
    work = out_dir / ".cargo-packager/appimage"
    app_run = next(work.glob("*.AppDir/AppRun"), None)
    script = work / "build_appimage.sh"
    if app_run is None or not script.exists():
        raise SystemExit("cargo-packager failed before it built the AppDir.")
    app_run.chmod(0o755)
    if run([str(script)], env, cwd=work) != 0:
        raise SystemExit("Building the AppImage failed.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--platform", choices=configure.FORMATS, required=True)
    parser.add_argument("--binaries-dir", type=Path, default=ROOT / "target/release")
    parser.add_argument("--work", type=Path, default=ROOT / "dist/packages")
    parser.add_argument("--dest", type=Path, default=ROOT / "dist/installers")
    parser.add_argument("--packager", default="cargo-packager")
    args = parser.parse_args()

    shutil.rmtree(args.work, ignore_errors=True)
    args.work.mkdir(parents=True)
    config_path = args.work / "packager.json"
    config = configure.build(ROOT, args.platform, args.binaries_dir.resolve(), args.work.resolve(), os.environ)
    config_path.write_text(json.dumps(config, indent=2) + "\n")

    env = {**os.environ, "NO_STRIP": "1", "APPIMAGE_EXTRACT_AND_RUN": "1"}
    if args.platform == "linux":
        deb = [args.packager, "--config", str(config_path), "--formats", "deb"]
        if run(deb, env):
            raise SystemExit("Building the .deb failed.")
        package_linux_appimage(args.packager, config_path, args.work, env)
    elif run([args.packager, "--config", str(config_path)], env):
        raise SystemExit("cargo-packager failed.")

    arch = ARCHES.get(host.machine().lower(), host.machine().lower())
    args.dest.mkdir(parents=True, exist_ok=True)
    found = [p for p in sorted(args.work.iterdir()) if p.suffix in SUFFIXES]
    if not found:
        raise SystemExit(f"No installers were produced in {args.work}.")
    for path in found:
        suffix = "-setup.exe" if path.suffix == ".exe" else path.suffix
        target = args.dest / f"{config['name']}-{config['version']}-{args.platform}-{arch}{suffix}"
        shutil.copy2(path, target)
        print(target)


if __name__ == "__main__":
    main()
