#!/usr/bin/env bash
set -euo pipefail

directory="$RUNNER_TEMP/anttiharju/compare-changes/${VERSION#v}"
mkdir -p "$directory"
echo "directory=$directory" >> "$GITHUB_OUTPUT"
cd "$directory"

if [[ ! -f ./compare-changes ]]; then
  echo 'File check failed: no compare-changes found'
  exit 0
fi

if [[ ! -x ./compare-changes ]]; then
  chmod +x compare-changes
fi

if [[ -x ./compare-changes ]]; then
  echo "installed=true" >> "$GITHUB_OUTPUT"
fi
