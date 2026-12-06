#!/usr/bin/env bash
set -euo pipefail

args=(--filter --paths "$FILTER" --changes "$CHANGES")
if [[ "$DEBUG" = "true" ]]; then
  args+=(--debug)
fi

if [[ -n "$OUTPUT_FILE" ]]; then
  [[ "$OUTPUT_FILE" == /* ]] || OUTPUT_FILE="$GITHUB_WORKSPACE/$OUTPUT_FILE"
  args+=(--output-file "$OUTPUT_FILE")
fi

"$BINARY" "${args[@]}"
