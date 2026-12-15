#!/usr/bin/env bash

set -euo pipefail

file="$(mktemp "$RUNNER_TEMP/changes.XXXXXXXX")"
"$BINARY" "$@" --output-file "$file"
printf 'changes=%s\n' "$file" >> "$GITHUB_OUTPUT"
