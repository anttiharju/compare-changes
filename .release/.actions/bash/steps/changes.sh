#!/usr/bin/env bash

set -euo pipefail

file="$(mktemp "$RUNNER_TEMP/changes.XXXXXXXX")"
"$BINARY" "$@" --output-file "$file"
printf 'file=%s\n' "$file" >> "$GITHUB_OUTPUT"
