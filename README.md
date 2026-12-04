# Navidrome Desktop Player

A Navidrome desktop player with an Android remote.

The workspace currently opens a GPUI desktop window and an unpaired Flutter
remote. The [project plan](docs/plan-gpui-navidrome-desktop-player-with-android-remote.md)
covers playback, library loading, smart playlists, and phone pairing.

## Desktop

Install [rustup](https://rustup.rs/). The repository pins Rust 1.100.0 and
GPUI Kit 0.12.0. On Ubuntu, install the native build dependencies before building.

```bash
sudo apt-get install pkg-config libasound2-dev libfontconfig1-dev libwayland-dev \
  libxkbcommon-dev libxkbcommon-x11-dev
cargo run --locked
tool/verify.sh
```

GPUI Kit uses its default upstream GPUI backend.

## Android

Use the Flutter version in [android/.fvmrc](android/.fvmrc), JDK 17, Android
SDK Platform 36 with Build Tools, and NDK 28.2.13676358. Set `ANDROID_HOME` to
that SDK. From the repository root, run the following with Flutter on `PATH`.

```bash
cd android
tool/verify.sh
flutter build apk --debug --no-pub
flutter run
```

The APK is built at `android/build/app/outputs/flutter-apk/app-debug.apk` from
the repository root. `flutter run` requires a connected Android 10 or later
device or emulator.

## Project references

See the [docs index](docs/README.md) for the plan, research, Navidrome API
snapshot, mockups, and Android template provenance. Run `tool/site.sh` to
build the landing and documentation sites into `site/dist/`.

## Release

1. Write notes under `## Unreleased` in `CHANGELOG.md`.
2. Run `tool/release.py prepare X.Y.Z`, commit, and merge.
3. Tag the merge commit `vX.Y.Z` and push the tag.

See the [release guide](docs/RELEASING.md) and [MIT license](LICENSE).
