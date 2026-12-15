#!/usr/bin/env bash
set -euo pipefail

args=(--filter --paths "$FILTER" --changes "$FILE")
if [[ "$DEBUG" = "true" ]]; then
  args+=(--debug)
fi

"$BINARY" "${args[@]}"
