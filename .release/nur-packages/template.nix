{
  lib,
  rustPlatform,
  fetchFromGitHub,
}:

rustPlatform.buildRustPackage rec {
  pname = "${PKG_REPO}";
  version = "${PKG_VERSION}";
  revision = "${PKG_REV}";

  src = fetchFromGitHub {
    owner = "${PKG_OWNER}";
    repo = "${PKG_REPO}";
    rev = revision;
    hash = "${PKG_HASH}";
  };

  cargoLock = {
    lockFile = ./Cargo.lock;
  };

  cargoBuildFlags = [ "--all-features" ];
  env.NIX_BUILD_TIME = "${PKG_TIME}";

  postPatch = ''
    substituteInPlace Cargo.toml --replace-fail \
      $'[package]\n' \
      $'[package]\nversion = "$${version}"\n'
    substituteInPlace Cargo.lock "$$cargoDepsCopy/Cargo.lock" --replace-fail \
      $'name = "${PKG_REPO}"\nversion = "0.0.0"' \
      $'name = "${PKG_REPO}"\nversion = "$${version}"'
  '';

  meta = {
    homepage = "${PKG_HOMEPAGE}";
    description = "${PKG_DESC}";
    changelog = "https://github.com/${PKG_OWNER}/${PKG_REPO}/releases/tag/v$${version}";
    license = lib.licenses.mit;
    maintainers = with lib.maintainers; [ ${PKG_OWNER} ];
    mainProgram = "${PKG_REPO}";
  };
}
