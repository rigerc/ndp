# Releasing

Releases are driven by `VERSION` and `CHANGELOG.md`. Versions look like `1.2.3`.

## Cut a release

1. Add plain, user-facing sentences under `## Unreleased` in `CHANGELOG.md`.
2. Run `tool/release.py prepare 1.2.3`. It stamps the changelog and bumps `VERSION`.
3. Commit, open a pull request, and merge it.
4. Tag the merge commit and push the tag:

   ```bash
   git tag v1.2.3 && git push origin v1.2.3
   ```

The **Release** workflow checks that the tag matches `VERSION`, points at a
commit on the default branch, and has a changelog entry. It then creates a
GitHub release whose notes come from that entry.

To rehearse without publishing, run the workflow manually from the Actions tab
with **dry run** on.

## What a release contains

When a tag is pushed, the **Release** workflow builds these files and attaches
them to the GitHub release, together with `SHA256SUMS`:

| File | Built on | Notes |
|---|---|---|
| `segue-X.Y.Z-linux-x86_64.AppImage` | Ubuntu 24.04 | Runs on most Linux desktops. Make it executable and start it. |
| `segue-X.Y.Z-linux-x86_64.deb` | Ubuntu 24.04 | For Debian and Ubuntu. |
| `segue-X.Y.Z-macos-aarch64.dmg` | macOS 15 | Apple silicon only. Intel Macs are not built. |
| `segue-X.Y.Z-windows-x86_64-setup.exe` | Windows 2025 | An NSIS installer. It is used instead of an MSI because it needs no extra tooling. |
| `segue-X.Y.Z-android.aab` | Ubuntu 24.04 | The app bundle for the Play Store. |
| `segue-X.Y.Z-android-<abi>.apk` | Ubuntu 24.04 | One APK each for arm64-v8a, armeabi-v7a and x86_64. |

The installers are made with [cargo-packager](https://github.com/crabnebula-dev/cargo-packager)
(version pinned in the workflow). Its settings are written by
`packaging/configure.py` from `project.json` and `VERSION`, so the name,
application id and version always match the rest of the project. App icons
are in `packaging/icons/`; run `packaging/icons.sh` after changing
`packaging/icons/segue.svg`.

The Android version name is `VERSION`. The build number is
`major * 1,000,000 + minor * 1,000 + patch`, so `1.2.3` is `1002003`. It rises
with every release, and a minor or patch number must stay below 1000.

## Signing secrets

Add these under **Settings → Secrets and variables → Actions → Secrets**,
either as repository secrets or as secrets of the **release** environment.
Every group is optional. When a group is missing, the workflow prints a
warning and carries on.

### macOS

| Secret | Value |
|---|---|
| `APPLE_CERTIFICATE` | A "Developer ID Application" certificate exported as `.p12`, encoded with `base64 -i cert.p12`. |
| `APPLE_CERTIFICATE_PASSWORD` | The password you chose when exporting it. |
| `APPLE_SIGNING_IDENTITY` | The certificate name, for example `Developer ID Application: Your Name (TEAMID)`. |
| `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD` | Your Apple ID, team id and an app-specific password from appleid.apple.com. This turns on notarization. |
| `APPLE_API_KEY`, `APPLE_API_ISSUER`, `APPLE_API_PRIVATE_KEY` | An App Store Connect API key id, issuer id and the text of its `.p8` file. Use this instead of the three Apple ID secrets. |

To export the certificate, open Keychain Access, find the Developer ID
Application certificate, right-click it, choose **Export**, and save it as
`.p12` with a password. Without these secrets the disk image is unsigned and
macOS asks people to approve it in System Settings. With a certificate but
without notarization credentials, it is signed but not notarized.

### Windows

| Secret | Value |
|---|---|
| `WINDOWS_CERTIFICATE` | A code-signing certificate exported as `.pfx` (with its private key), encoded with `base64 -w0 cert.pfx`. |
| `WINDOWS_CERTIFICATE_PASSWORD` | The password of the `.pfx` file. |

The workflow imports the certificate and signs the installer with
`signtool`, adding a timestamp. Without these secrets the installer is
unsigned and Windows SmartScreen warns on first run. Buy the certificate from
a code-signing certificate authority; an EV certificate removes the warning
fastest.

### Linux

| Secret | Value |
|---|---|
| `LINUX_GPG_PRIVATE_KEY` | An armored private key from `gpg --armor --export-secret-keys KEYID`. |
| `LINUX_GPG_PASSPHRASE` | Its passphrase (leave empty for none). |

When set, a detached signature `segue-X.Y.Z-linux-x86_64.AppImage.asc` is
attached next to the AppImage. Check it with `gpg --verify file.AppImage.asc file.AppImage`.
Without the key there is simply no `.asc` file.

### Android

Create the upload keystore once and keep a safe copy of it. Losing it means
you cannot update the app for the same listing.

```bash
keytool -genkeypair -v -keystore segue-release.jks -alias segue \
  -keyalg RSA -keysize 2048 -validity 10000
base64 -w0 segue-release.jks   # paste the output into ANDROID_KEYSTORE_BASE64
```

| Secret | Value |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | The keystore file, base64 encoded. |
| `ANDROID_KEYSTORE_PASSWORD` | The keystore password. |
| `ANDROID_KEY_ALIAS` | The alias, `segue` in the example. |
| `ANDROID_KEY_PASSWORD` | The key password. |

All four must be set. The workflow decodes the keystore to a temporary file
and passes the other three to Gradle (`android/android/app/build.gradle.kts`).
It then checks the signature of every APK. If any secret is missing, the
files are built unsigned. Unsigned files cannot be installed, so they are not
attached to the release. They are kept for 30 days as the workflow artifact
`android-unsigned` and carry `-unsigned` in their names.

## Rehearse a release

Open **Actions → Release → Run workflow**.

- With **dry run** on and **package** off (the default), only `VERSION`, the
  changelog and the tests are checked.
- Turn **package** on to also build every installer and the Android files. They
  are kept as workflow artifacts (`pkg-linux`, `pkg-macos`, `pkg-windows`,
  `pkg-android`) and nothing is published. Run it from any branch.

To build one platform on your own machine, install cargo-packager
(`cargo install cargo-packager --version 0.11.8 --locked`), build the app with
`cargo build --release --locked -p ndp-app --bin ndp`, and run
`python3 packaging/package.py --platform linux` (or `macos`, `windows`). The
files appear in `dist/installers/`. For Android, run
`(cd android && flutter build apk --release $(python3 -I ../packaging/android_version.py))`.

## Where the files appear

The publish job collects everything and creates a draft GitHub release for the
tag (or a published one when `RELEASE_PUBLISH` is `true`). The files are also
kept for 30 days as the workflow artifact `release-<tag>`. If you set a
**release** environment with required reviewers, GitHub asks for approval
before each of the build jobs and again before publishing.

The app can check for new versions with `ndp_platform::update::check`, which
reads the latest published release (not drafts or prereleases) of this
repository. So a release shows up in that check as soon as you publish the
draft.

## Settings

Set these under **Settings → Secrets and variables → Actions → Variables**.

| Variable | Effect |
|---|---|
| `RELEASE_PUBLISH` | `true` publishes the release immediately. Otherwise it is a draft for you to review. |
| `ATTEST_RELEASES` | `true` signs files in `dist/release/` with a GitHub build provenance attestation. |
| `PAGES_ENABLED` | `true` deploys the site to GitHub Pages from the default branch. |
| `PUBLIC_SITE_URL` | Overrides the site URL, for example when using a custom domain. |

For manual approval before publishing, create a **release** environment with
required reviewers. Registry publishing (npm, PyPI, crates.io) belongs in
`tool/build_release.sh` or a separate job; prefer trusted publishing over
long-lived tokens where the registry supports it.

## Verify an attested release

```bash
gh attestation verify path/to/file --repo OWNER/REPO
```
