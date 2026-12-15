#!/usr/bin/env bash
set -euo pipefail

if [[ -n "$WORKFLOW" && -n "$PATHS" ]]; then
  echo "compare-changes: only one of 'workflow' or 'paths' input may be set" >&2
  exit 1
fi

if [[ -z "$WORKFLOW" && -z "$PATHS" ]]; then
  echo "compare-changes: one of 'workflow' or 'paths' input must be set" >&2
  exit 1
fi

if [[ -n "$WORKFLOW" ]]; then
  "$BINARY" --workflow "$WORKFLOW" --changes "$FILE"
else
  "$BINARY" --paths "$PATHS" --changes "$FILE"
fi
