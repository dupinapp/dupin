{
  fetchurl,
  runCommand,
  rust-bin,
  unzip,
}:
let
  version = "0.2026.12.20.7c69201";
  rust = rust-bin.stable."1.100.1".minimal;
  verus = fetchurl {
    url = "https://github.com/verus-lang/verus/releases/download/release/${version}/verus-${version}-arm64-macos.zip";
    hash = "sha256-K00XNpyOjhnSBFXNqKwFdoXA8HNUg+qWT5n0x7pWYnw=";
  };
in
runCommand "dupin-result-windows" { nativeBuildInputs = [ unzip ]; } ''
  unzip -q ${verus}
  cd verus-arm64-macos
  export DYLD_FALLBACK_LIBRARY_PATH=${rust}/lib
  export VERUS_Z3_PATH="$PWD/z3"
  for function in icon_ranges result_range result_index; do
    ./rust_verify --sysroot ${rust} --edition=2024 --crate-type=lib --crate-name window \
      --verify-root --verify-function "$function" ${../crates/dupin/src/view/results/window.rs}
  done
  touch "$out"
''
