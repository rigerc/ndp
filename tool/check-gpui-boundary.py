#!/usr/bin/env python3
"""Verify that GPUI is reachable only from the desktop app and UI crates."""

import json
from pathlib import Path
import subprocess


def main():
    root = Path(__file__).resolve().parents[1]
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--all-features"],
        cwd=root,
    ))
    names = {package["id"]: package["name"] for package in metadata["packages"]}
    dependencies = {
        node["id"]: node["dependencies"] for node in metadata["resolve"]["nodes"]
    }

    failed = False
    for member in metadata["workspace_members"]:
        if names[member] in {"ndp-app", "ndp-ui"}:
            continue

        pending = [(member,)]
        visited = set()
        while pending:
            chain = pending.pop()
            package = chain[-1]
            if package in visited:
                continue
            visited.add(package)
            name = names[package]
            if name in {"gpui", "ndp-app", "ndp-ui"} or name.startswith("gpui-"):
                print("GUI dependency: " + " -> ".join(names[item] for item in chain))
                failed = True
                break
            pending.extend((*chain, dependency) for dependency in dependencies[package])

    if not failed:
        print("GPUI is isolated to the desktop app and UI crates.")
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
