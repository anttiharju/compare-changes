#!/usr/bin/env bash
set -euo pipefail

exec < "${FILE:?Set the changes input.}"

debug_flag=""
if [[ "$DEBUG" = "true" ]]; then
  debug_flag="--debug"
fi

if [[ -n "$WORKFLOW" && -n "$PATHS" ]]; then
  echo "compare-changes: only one of 'workflow' or 'paths' input may be set" >&2
  exit 1
fi

if [[ -z "$WORKFLOW" && -z "$PATHS" ]]; then
  echo "compare-changes: one of 'workflow' or 'paths' input must be set" >&2
  exit 1
fi

if [[ -n "$WORKFLOW" ]]; then
  "$BINARY" --workflow "$WORKFLOW" --changes - $debug_flag
else
  "$BINARY" --paths "$PATHS" --changes - $debug_flag
fi
