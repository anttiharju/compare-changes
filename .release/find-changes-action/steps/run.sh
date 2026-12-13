#!/usr/bin/env bash
set -euo pipefail

args=(--find)
if [[ "$INCLUDE_RENAMED_PATHS" == "true" ]]; then
  args+=(--no-renames)
fi

if [[ -n "$OUTPUT_FILE" ]]; then
  [[ "$OUTPUT_FILE" == /* ]] || OUTPUT_FILE="$GITHUB_WORKSPACE/$OUTPUT_FILE"
  args+=(--output-file "$OUTPUT_FILE")
fi

"$BINARY" "${args[@]}"
