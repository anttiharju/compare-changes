#!/usr/bin/env bash
set -euo pipefail

args=(--filter --paths "$FILTER" --changes -)
if [[ "$DEBUG" = "true" ]]; then
  args+=(--debug)
fi

"$BINARY" "${args[@]}" < "${FILE:?Set the changes input.}"
