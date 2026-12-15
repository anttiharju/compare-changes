#!/usr/bin/env bash
set -euo pipefail

triple="$OS-$ARCH"
case "$triple" in
  Linux-ARM64) triple=aarch64-unknown-linux-musl ;;
  Linux-X64) triple=x86_64-unknown-linux-musl ;;
  macOS-ARM64) triple=aarch64-apple-darwin ;;
  *) echo "Unsupported os-arch target: $triple" >&2; exit 1 ;;
esac
echo "target-triple=$triple"
echo "target-triple=$triple" >> "$GITHUB_OUTPUT"

directory="$RUNNER_TEMP/anttiharju/compare-changes/${VERSION#v}"
mkdir -p "$directory"
echo "cache-key=compare-changes_${VERSION}_${triple}" >> "$GITHUB_OUTPUT"
echo "directory=$directory" >> "$GITHUB_OUTPUT"
cd "$directory"

if [[ -f ./compare-changes ]]; then
  if [[ ! -x ./compare-changes ]]; then
    chmod +x compare-changes
  fi

  if [[ -x ./compare-changes ]]; then
    echo "installed=true" >> "$GITHUB_OUTPUT"
  fi
fi
