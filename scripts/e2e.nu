#!/usr/bin/env nix
#! nix shell --inputs-from .. nixpkgs#nushell --command nu --no-config-file

use e2e/driver.nu run-suite
use e2e/launcher.nu launcher-stage
use e2e/bottom.nu bottom-stage
use e2e/history.nu [pause-history-stage forget-usage-stage]
use e2e/snapshots.nu snapshot-stage
use e2e/calculator.nu calculator-stage
use e2e/settings.nu [settings-stage settings-focus-loss-stage settings-fullscreen-stage]
use e2e/system-commands.nu [system-commands-stage row-shortcut-stage]
use e2e/system-settings.nu system-pane
use e2e/files.nu [file-actions-stage finder-tags-stage preferred-apps-stage]
use e2e/scripts.nu scripts-stage
use e2e/extension-images.nu extension-images-stage
use e2e/extension-hide.nu extension-hide-stage
use e2e/permission-flow.nu permission-flow-stage
use e2e/audio.nu audio-stage
use e2e/paste.nu extension-paste-stage
use e2e/permission-trace.nu traced
use e2e/reminders.nu reminders-stage
use e2e/extension-consent.nu [extension-consent-stage saved-data-stage source-review-stage]
use e2e/extension-privacy.nu extension-privacy-stage
use e2e/cli.nu cli-stage
use e2e/sync.nu sync-stage
use e2e/calendar.nu calendar-stage
use e2e/clipboard.nu [clipboard-merge-stage clipboard-stage]
use e2e/recent-folders.nu recent-folders-stage
use e2e/kana.nu kana-stage
use e2e/sectioned-list.nu [sectioned-list-stage]
use e2e/screen-change.nu screen-change-stage
use e2e/digit-word-start.nu digit-word-start-stage
use e2e/action-helpers.nu [action-helpers-stage]
use e2e/handoff.nu handoff-stage
use e2e/window-choices.nu window-choices-stage
use e2e/text-preference.nu text-preference-stage

# Run the scenario against `app`, keeping each step's last agent-desktop reply, a snapshot and a
# screenshot per stage, and Dupin's log in `out`.
def "main run" [app: path, --out: path = 'target/e2e', --record] {
    run-suite $app $out --record=$record {|out, cli|
        launcher-stage $out
        bottom-stage $out
        pause-history-stage $out
        forget-usage-stage $out
        snapshot-stage $out
        calculator-stage $out
        settings-stage $out $cli
        system-commands-stage $out
        system-pane $out
        finder-tags-stage $out
        file-actions-stage $out
        preferred-apps-stage $out
        clipboard-merge-stage $out $cli
        scripts-stage $out
        extension-images-stage $out
        extension-hide-stage $out
        sectioned-list-stage $out
        screen-change-stage $out
        digit-word-start-stage $out
        action-helpers-stage $out
        traced $out $cli audio audio:read { audio-stage $out }
        extension-paste-stage $out
        reminders-stage $out
        extension-consent-stage $out
        source-review-stage $out $cli
        saved-data-stage $out $cli
        text-preference-stage $out $cli
        extension-privacy-stage $out $cli
        with-env {XDG_RUNTIME_DIR: $cli.runtime, XDG_DATA_HOME: $cli.data} { cli-stage $out $cli.binary }
        with-env {XDG_RUNTIME_DIR: $cli.runtime, XDG_DATA_HOME: $cli.data} { sync-stage $out $cli.binary }
        settings-focus-loss-stage $out
    }
    let row_shortcut = $out | path join row-shortcut
    run-suite $app $row_shortcut --record=$record {|out, _cli|
        launcher-stage $out
        row-shortcut-stage $out
    }
    publish $row_shortcut $out row-shortcut-
    let handoff = $out | path join handoff
    run-suite $app $handoff --record=$record {|out, _cli|
        launcher-stage $out
        handoff-stage $out
    }
    publish $handoff $out handoff-
    let calendar = $out | path join calendar
    run-suite $app $calendar --record=$record --recording {|out, cli|
        launcher-stage $out
        clipboard-stage $out
        recent-folders-stage $out
        calendar-stage $out
    }
    publish $calendar $out calendar-
    let choices = $out | path join window-choices
    run-suite $app $choices --record=$record {|out, cli|
        launcher-stage $out
        window-choices-stage $out $cli
    }
    for file in (glob ($choices | path join '*.{png,mp4}')) {
        cp $file ($out | path join $'choices-($file | path basename)')
    }
    let fullscreen = $out | path join fullscreen
    run-suite $app $fullscreen --record=$record {|out, _cli|
        launcher-stage $out
        kana-stage $out
        settings-fullscreen-stage $out
    }
    let permissions = $out | path join permission-flow
    run-suite $app $permissions --record=$record {|out, _cli|
        permission-flow-stage $out
    }
    publish $permissions $out permission-flow-
    print 'e2e: every stage passed'
}

def publish [suite: path, out: path, prefix: string] {
    for file in (glob ($suite | path join '*.{png,mp4}')) {
        let name = $file | path basename
        let name = if ($name | str starts-with $prefix) { $name } else { $'($prefix)($name)' }
        cp $file ($out | path join $name)
    }
}

def main [] {
    print 'usage: scripts/e2e.nu run <Dupin.app> [--out <dir>] [--record]'
}
