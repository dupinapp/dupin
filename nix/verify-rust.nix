{
  fetchurl,
  jq,
  lib,
  ripgrep,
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
  sources = lib.fileset.toSource {
    root = ../crates;
    fileset = lib.fileset.fileFilter (file: file.hasExt "rs") ../crates;
  };
in
runCommand "dupin-verify-rust"
  {
    nativeBuildInputs = [
      jq
      ripgrep
      unzip
    ];
  }
  ''
    set -o pipefail
    unzip -q ${archive}
    cd verus-arm64-macos
    export DYLD_FALLBACK_LIBRARY_PATH=${rust}/lib VERUS_Z3_PATH="$PWD/z3"
    verify() {
      local source="$1"
      shift
      sha256sum "$source" >> verified
      ./rust_verify --sysroot ${rust} --edition=2024 --crate-type=lib --crate-name dupin \
        --no-cheating --time-expanded --output-json "$source" > result.json
      jq -er --args '
        $ARGS.positional as $targets |
        [."times-ms".smt."smt-run-module-times"[]."function-breakdown"[]
          | select(.success) | .function | ltrimstr("dupin::")] as $names |
        if ($targets | length > 0) and ($names | unique) == ($targets | sort)
          and (."verification-results" | .success and ."is-verifying-entire-crate" and .verified == ($targets | length)
            and .errors == 0 and ."encountered-error" == false and ."encountered-vir-error" == false)
        then "Verified \($targets | join(", "))"
        else error("Expected \($targets | join(", ")), got \($names | join(", ")) with \(."verification-results".verified) verified")
        end
      ' "$@" < result.json
    }
    verify ${../crates/dupin-broker/src/calendar.rs} CalendarBounds::new CalendarBounds::from_offsets CalendarBounds::covers approved_days
    verify ${../crates/dupin-broker/src/enablement.rs} for_revision base_choice after_block_change resolve \
      reload_respects_launch_choice unblocking_never_reactivates
    verify ${../crates/dupin-broker/src/exec.rs} EXEC_OUTPUT_BYTES MAX_EXEC_OUTPUT_BYTES ExecAccess::limit \
      ExecAccess::covers repeated_edits_stay_within_grant
    verify ${../crates/dupin-broker/src/generation.rs} successor Generation::accepts stale_authority_stays_invalid
    verify ${../crates/dupin-broker/src/os_access.rs} OsAccess::allows OsAccess::update invalidate_once_per_loss \
      refusal_cancels_pending_request
    verify ${../crates/dupin-broker/src/renewal.rs} GrantMatch::applies GrantMatch::renewal review_withholds_authority
    verify ${../crates/dupin-broker/src/storage.rs} MAX_QUOTA_BYTES MAX_RETENTION_DAYS StorageBounds::covers \
      StorageBounds::clamped narrower_storage_stays_covered
    verify ${../crates/dupin/src/view/results/window.rs} icon_ranges result_range result_index
    verify ${../crates/dupin/src/extensions/catalogue/refresh.rs} Refresh::begin Refresh::supersede Refresh::accepts superseded_answer_is_rejected
    verify ${../crates/dupin-storage/src/store/journal.rs} Journal::record Journal::since discarded_read_keeps_changes
    verify ${../crates/dupin-storage/src/hlc.rs} TICKS_PER_MILLISECOND from_millis millis ahead next observe \
      drift_source carry_for write_after_observation writing_preserves_drift edit_at_drift_limit \
      AgeLimit::new AgeLimit::expired retention_by_age
    verify ${../crates/dupin/src/control/frame.rs} MAX_FRAME append payload_len wire_len accepted_length_round_trips
    verify ${../crates/dupin/src/scripts/runner/bounded.rs} append split_writes_retain_exact_prefix
    verify ${../crates/dupin-core/src/item/system_command.rs} SystemCommand::is_available
    verify ${../crates/dupin-core/src/script/decoder.rs} MAX_LINE_BYTES LineDecoder::default LineDecoder::push_byte \
      LineDecoder::clear_line split_crlf_ends_one_line
    verify ${../crates/dupin/src/telemetry/policy.rs} SECONDS_PER_DAY decide plan notice_before_send
    rg -0l --hidden --word-regexp verus_keep_ghost ${sources} | xargs -0 sha256sum > marked
    cut -d ' ' -f1 marked | sort > expected
    cut -d ' ' -f1 verified | sort > actual
    if ! diff -u expected actual; then
      cat marked verified
      exit 1
    fi
    touch "$out"
  ''
