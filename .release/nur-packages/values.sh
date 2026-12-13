#!/usr/bin/env bash
set -euo pipefail

cache() {
  echo "export $1=\"$2\""
}

repo="${GITHUB_REPOSITORY##*/}"
cache PKG_FILENAME "default"
cache PKG_EXTENSION nix
cache PKG_OUTPUT "* ../../Cargo.lock"
cache PKG_REPO "$repo"
cache PKG_VERSION "$VERSION"
cache PKG_OWNER "${GITHUB_REPOSITORY%%/*}"
cache PKG_REV "$GITHUB_SHA"
sha256="$(nix-prefetch-url --quiet --unpack "https://github.com/$GITHUB_REPOSITORY/archive/$GITHUB_SHA.tar.gz")"
hash="$(nix hash convert --hash-algo sha256 --to sri "$sha256")"
cache PKG_HASH "$hash"
time=$(TZ=UTC git show -s --date=format-local:%Y-%m-%dT%H:%M:%SZ --format=%cd "$GITHUB_SHA")
cache PKG_TIME "$time"
gh auth status >&2
homepage="$(gh api "repos/{owner}/{repo}" --jq .homepage)"
cache PKG_HOMEPAGE "$homepage"
desc="$(gh repo view --json description --jq .description)"
cache PKG_DESC "$desc"
