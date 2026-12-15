#!/usr/bin/env bash
set -euo pipefail

args=(--find)
if [[ "$INCLUDE_RENAMED_PATHS" == "true" ]]; then
  args+=(--no-renames)
fi

bash "$GITHUB_ACTION_PATH/steps/changes.sh" "${args[@]}"
