#!/usr/bin/env bash
set -euo pipefail

args=(--find)
if [[ "$INCLUDE_RENAMED_PATHS" == "true" ]]; then
  args+=(--no-renames)
fi

"$BINARY" "${args[@]}"
