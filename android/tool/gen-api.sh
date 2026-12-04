#!/usr/bin/env bash
# Regenerates android/packages/segue_remote_api from crates/remote/openapi.json
# with openapi-generator (dart-dio) in Docker, then runs build_runner for the
# json_serializable parts. CI runs this and fails on any difference.
set -euo pipefail
# Local machines may have several Docker contexts; CI has only the default.
export DOCKER_CONTEXT="${DOCKER_CONTEXT:-default}"
cd "$(dirname "$0")/.."

GENERATOR_IMAGE=openapitools/openapi-generator-cli:v7.17.0
OUT=packages/segue_remote_api

rm -rf "$OUT"
docker run --rm --user "$(id -u):$(id -g)" \
  -v "$(cd .. && pwd):/repo" -w /repo "$GENERATOR_IMAGE" generate \
  -g dart-dio \
  -i /repo/crates/remote/openapi.json \
  -o /repo/android/$OUT \
  --additional-properties=pubName=segue_remote_api,pubVersion=1.0.0,serializationLibrary=json_serializable,nullSafe=true \
  --skip-validate-spec \
  --global-property=apiTests=false,modelTests=false,apiDocs=false,modelDocs=false

# The generator output is not formatted and ships its own lockfile/ignore
# files; the app depends on the package by path.
# The generated sdk range predates null-aware elements, which the generated
# json_serializable code uses.
sed -i "s|sdk: '>=3.5.0 <4.0.0'|sdk: ^3.12.0|" "$OUT/pubspec.yaml"
rm -f "$OUT/pubspec.lock" "$OUT/.openapi-generator-ignore" "$OUT/.travis.yml"
rm -rf "$OUT/.openapi-generator" "$OUT/.dart_tool"
(cd "$OUT" && flutter pub get >/dev/null && dart run build_runner build --delete-conflicting-outputs >/dev/null && dart format . >/dev/null && rm -rf .dart_tool pubspec.lock)
