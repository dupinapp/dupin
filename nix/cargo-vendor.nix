{ craneLib }:
let
  outputHashes = {
    "git+https://github.com/anomalyco/rune?rev=fa5b145ac433f7a3b326f16fedc237e2bbf5a47f#fa5b145ac433f7a3b326f16fedc237e2bbf5a47f" =
      "sha256-CKWU7UlPzKd25NJ50aJoPx8xtS2g6VZR2JUIk2a+uZQ=";
  };
  lockedGitSources = builtins.filter (source: builtins.substring 0 4 source == "git+") (
    map (package: package.source or "") (builtins.fromTOML (builtins.readFile ../Cargo.lock)).package
  );
  unhashed = builtins.filter (source: !(outputHashes ? ${source})) lockedGitSources;
in
assert
  unhashed == [ ]
  || throw ''
    nix/cargo-vendor.nix has no hash for ${builtins.head unhashed}.
    For Rune, run `./scripts/update-rune.nu`; for another Git source, add it to outputHashes
    with the hash "" and build .#dupin, and Nix prints the hash to use.
  '';
craneLib.vendorCargoDeps {
  cargoLock = ../Cargo.lock;
  inherit outputHashes;
}
