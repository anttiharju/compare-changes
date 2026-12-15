#!/usr/bin/env bash
set -euo pipefail

args=(--filter --paths "$FILTER" --changes -)
if [[ "$DEBUG" = "true" ]]; then
  args+=(--debug)
fi

bash "$GITHUB_ACTION_PATH/steps/changes.sh" "${args[@]}" < "${FILE:?Set the changes input.}"
