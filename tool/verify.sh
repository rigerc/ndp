#!/usr/bin/env bash
# Run the project's own checks. Add your stack here or provide a `make check`.
set -euo pipefail
cd "$(dirname "$0")/.."
python_command="${VERIFY_PYTHON:-python3}"

if [[ -f Makefile ]] && grep -q '^check:' Makefile; then
  make check
elif [[ -f package.json ]]; then
  npm ci --no-audit --no-fund
  npm test --if-present
elif [[ -f Cargo.toml ]]; then
  cargo fmt --all --check
  "$python_command" -I tool/check-gpui-boundary.py
  cargo test --workspace --locked
elif [[ -f go.mod ]]; then
  go test ./...
elif [[ -f pyproject.toml ]]; then
  "$python_command" -m pytest
else
  echo "No project checks found. Add a Makefile 'check' target or edit tool/verify.sh."
fi

"$python_command" -I tool/release.py check
