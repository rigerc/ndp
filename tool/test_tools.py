"""Tests for the release and bootstrap tools. Run with: python3 -m unittest discover tool"""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).parent))
import release  # noqa: E402

sys.path.insert(0, str(Path(__file__).parents[1] / "packaging"))
import android_version  # noqa: E402
import configure  # noqa: E402

CHANGELOG = "# Changelog\n\n## Unreleased\n\n- Added a thing.\n\n## 0.1.0 - 2026-01-01\n\n- First.\n"


def project(root, changelog=CHANGELOG, version="0.1.0"):
    (root / "VERSION").write_text(version + "\n")
    (root / "CHANGELOG.md").write_text(changelog)
    (root / "project.json").write_text(json.dumps({"name": "X"}))


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        project(self.root)

    def tearDown(self):
        self.dir.cleanup()

    def test_prepare_stamps_changelog_and_version(self):
        release.prepare(self.root, "0.2.0", "2026-02-02")
        text = (self.root / "CHANGELOG.md").read_text()
        self.assertIn("## Unreleased\n\n## 0.2.0 - 2026-02-02\n\n- Added a thing.", text)
        self.assertEqual((self.root / "VERSION").read_text(), "0.2.0\n")
        self.assertEqual(release.section(text, "0.2.0"), "- Added a thing.")

    def test_prepare_rejects_older_version_and_empty_notes(self):
        with self.assertRaises(SystemExit):
            release.prepare(self.root, "0.1.0", "2026-02-02")
        (self.root / "CHANGELOG.md").write_text("# Changelog\n\n## Unreleased\n\n## 0.1.0\n\n- x\n")
        with self.assertRaises(SystemExit):
            release.prepare(self.root, "0.2.0", "2026-02-02")

    def test_check_accepts_unreleased_or_version_entry(self):
        release.check(self.root)
        (self.root / "CHANGELOG.md").write_text("# Changelog\n")
        with self.assertRaises(SystemExit):
            release.check(self.root)

    def test_version_must_be_plain_semver(self):
        with self.assertRaises(SystemExit):
            release.parse("1.2")
        self.assertEqual(release.parse("1.20.3"), (1, 20, 3))

    def test_tagged_check_requires_matching_tag_and_notes(self):
        git = lambda *a: subprocess.run(["git", *a], cwd=self.root, check=True, capture_output=True)
        git("init", "-q")
        git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "x")
        git("tag", "v0.1.0")
        release.git = lambda *a: subprocess.check_output(["git", *a], text=True, cwd=self.root).strip()
        out = self.root / "dist"
        meta = release.check(self.root, "v0.1.0", out)
        self.assertEqual(meta["version"], "0.1.0")
        self.assertEqual((out / "RELEASE_NOTES.md").read_text(), "- First.\n")
        with self.assertRaises(SystemExit):
            release.check(self.root, "v0.2.0", out)


class PackagingTests(unittest.TestCase):
    def test_android_build_number_rises_with_the_version(self):
        self.assertEqual(android_version.android_version("0.1.0"), ("0.1.0", 1000))
        self.assertEqual(android_version.android_version("1.20.3"), ("1.20.3", 1_020_003))
        with self.assertRaises(SystemExit):
            android_version.android_version("1.1000.0")

    def test_installer_config_comes_from_project_files_and_signs_only_with_secrets(self):
        root = configure.ROOT
        plain = configure.build(root, "macos", root / "target/release", root / "dist", {})
        self.assertEqual(plain["version"], (root / "VERSION").read_text().strip())
        self.assertEqual(plain["identifier"], json.loads((root / "project.json").read_text())["applicationId"])
        self.assertNotIn("signingIdentity", plain["macos"])
        signed = configure.build(root, "macos", root, root, {"APPLE_SIGNING_IDENTITY": "Developer ID"})
        self.assertEqual(signed["macos"]["signingIdentity"], "Developer ID")
        windows = configure.build(root, "windows", root, root, {"WINDOWS_CERTIFICATE_THUMBPRINT": "AB"})
        self.assertEqual(windows["windows"]["certificateThumbprint"], "AB")
        self.assertNotIn("windows", configure.build(root, "windows", root, root, {}))
        for platform in configure.FORMATS:
            for icon in configure.build(root, platform, root, root, {})["icons"]:
                self.assertTrue(Path(icon).is_file(), icon)


if __name__ == "__main__":
    unittest.main()
