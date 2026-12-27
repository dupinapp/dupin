{
  fetchurl,
  jq,
  runCommand,
  rust-bin,
  unzip,
}:
let
  version = "0.2026.12.20.7c69201";
  rust = rust-bin.stable."1.100.1".minimal;
  archive = fetchurl {
    url = "https://github.com/verus-lang/verus/releases/download/release/${version}/verus-${version}-arm64-macos.zip";
    hash = "sha256-K00XNpyOjhnSBFXNqKwFdoXA8HNUg+qWT5n0x7pWYnw=";
  };
in
runCommand "dupin-verify-rust"
  {
    nativeBuildInputs = [
      jq
      unzip
    ];
  }
  ''
    unzip -q ${archive}
    cd verus-arm64-macos
    export DYLD_FALLBACK_LIBRARY_PATH=${rust}/lib VERUS_Z3_PATH="$PWD/z3"
    verify() {
      local source="$1"
      shift
      ./rust_verify --sysroot ${rust} --edition=2024 --crate-type=lib --crate-name dupin \
        --output-json "$source" > result.json
      jq -er --args '
        $ARGS.positional as $targets |
        if (."verification-results" | ."is-verifying-entire-crate" and .verified == ($targets | length)
            and .errors == 0 and ."encountered-error" == false and ."encountered-vir-error" == false)
          and (."func-details" as $d | $targets | all(. as $t | $d | has("dupin::" + $t)))
        then "Verified \($targets | join(", "))"
        else error("Missing or failed proofs for \($targets | join(", "))")
        end
      ' "$@" < result.json
    }
    verify ${../crates/dupin/src/view/results/window.rs} icon_ranges result_range result_index
    verify ${../crates/dupin/src/extensions/catalogue/refresh.rs} Refresh::begin Refresh::supersede Refresh::accepts superseded_answer_is_rejected
    verify ${../crates/dupin-storage/src/store/journal.rs} Journal::record Journal::since discarded_read_keeps_changes
    touch "$out"
  ''
