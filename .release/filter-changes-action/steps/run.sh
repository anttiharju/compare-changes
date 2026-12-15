#!/usr/bin/env bash
set -euo pipefail

"$BINARY" --filter --paths "$FILTER" --changes "$FILE"
