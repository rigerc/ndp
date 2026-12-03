# Agent notes

Edit these shared instructions in `.agnostic-ai/AGNOSTIC_AI.md`, then run `agnostic-ai sync`.

This workspace contains a Rust desktop player in `crates/` and a Flutter
Android remote in `android/`. See `docs/README.md` for the supplied plan,
research, mockups, and API snapshot.

## Commands

```bash
cargo run --locked                   # open the desktop window
tool/verify.sh                       # desktop checks and release metadata
(cd android && tool/verify.sh)       # Flutter checks
python3 -m unittest discover tool    # tests for the release and bootstrap tools
tool/site.sh                         # build the site into site/dist
tool/release.py prepare X.Y.Z        # stamp the changelog and bump VERSION
tool/media.sh                        # screenshots and video of the built site
```

## Conventions

- `project.json` is the single source of project identity. Read it; do not copy its values.
- Keep GPUI dependencies in the desktop app and UI crates.
- Use the root Cargo lockfile and the Android template's Flutter version in `android/.fvmrc`.
- Pin GitHub Actions to full commit SHAs with a version comment.
- Every release adds a `CHANGELOG.md` entry written in plain user-facing sentences.
- Never pass Markdown or non-code files to formatters.

## Issue tracking

Use Beads for project issues. Run `bd prime` for repository context and
`bd ready` for unblocked work.

## Lessons

Record agent mistakes in `AGENTS_LEARNING.md`. Append only; never rewrite past entries.
