# Contributing

1. Fork, branch, and make your change.
2. Run `tool/verify.sh` before opening a pull request.
3. Add a plain-language line under `## Unreleased` in `CHANGELOG.md` for anything users will notice.

Preview the documentation with `cd website && npm ci && npm run dev`.

Use `bd ready` to see available work. Edit the
[shared agent instructions](.agnostic-ai/AGNOSTIC_AI.md) and run
`agnostic-ai sync` to update the tool-specific instruction files.

The same sync installs the vendored
[Taste Skill](https://github.com/leonxlnx/taste-skill/tree/952435f63acece7d2fcb4b4d3c1786c1c43603e0/skills/taste-skill)
for the configured agents. Its source is under `.agnostic-ai/skills/`.
