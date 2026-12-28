#!/usr/bin/env nix
#! nix shell --inputs-from .. nixpkgs#nushell --command nu --no-config-file

use e2e/driver.nu run-suite
use e2e/launcher.nu launcher-stage
use e2e/bottom.nu bottom-stage
use e2e/history.nu [pause-history-stage forget-usage-stage]
use e2e/snapshots.nu snapshot-stage
use e2e/calculator.nu calculator-stage
use e2e/settings.nu [settings-stage settings-focus-loss-stage settings-fullscreen-stage]
use e2e/system-commands.nu system-commands-stage
use e2e/system-settings.nu system-pane
use e2e/files.nu file-actions-stage
use e2e/scripts.nu scripts-stage
use e2e/extension-images.nu extension-images-stage
use e2e/extension-hide.nu extension-hide-stage
use e2e/audio.nu audio-stage
use e2e/reminders.nu reminders-stage
use e2e/extension-consent.nu [extension-consent-stage source-review-stage]
use e2e/extension-privacy.nu extension-privacy-stage
use e2e/cli.nu cli-stage
use e2e/calendar.nu calendar-stage
use e2e/clipboard.nu [clipboard-merge-stage clipboard-stage]
use e2e/recent-folders.nu recent-folders-stage
use e2e/kana.nu kana-stage
use e2e/sectioned-list.nu [sectioned-list-stage]
use e2e/digit-word-start.nu digit-word-start-stage
use e2e/action-helpers.nu [action-helpers-stage]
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
        file-actions-stage $out
        clipboard-merge-stage $out $cli
        scripts-stage $out
        extension-images-stage $out
        extension-hide-stage $out
        sectioned-list-stage $out
        digit-word-start-stage $out
        action-helpers-stage $out
        audio-stage $out
        reminders-stage $out
        extension-consent-stage $out
        source-review-stage $out $cli
        text-preference-stage $out $cli
        extension-privacy-stage $out $cli
        with-env {XDG_RUNTIME_DIR: $cli.runtime, XDG_DATA_HOME: $cli.data} { cli-stage $out $cli.binary }
        settings-focus-loss-stage $out
    }
    let calendar = $out | path join calendar
    run-suite $app $calendar --record=$record --recording {|out, cli|
        launcher-stage $out
        clipboard-stage $out
        recent-folders-stage $out
        calendar-stage $out
    }
    for file in (glob ($calendar | path join '*.{png,mp4}')) {
        let name = $file | path basename
        let name = if ($name | str starts-with calendar-) { $name } else { $'calendar-($name)' }
        cp $file ($out | path join $name)
    }
    let fullscreen = $out | path join fullscreen
    run-suite $app $fullscreen --record=$record {|out, _cli|
        launcher-stage $out
        kana-stage $out
        settings-fullscreen-stage $out
    }
    print 'e2e: Bottom position, pausing search history, forgetting an app’s usage, Quick Look, Calculator, Settings and list keys, Bluetooth, selecting several files, merging clipboard history on the pasteboard, Open with…, confirmed Trash, Reminders consent, Ports consent review, extension source and sharing review, extension text preferences, private extension files, CLI picker, Snapshot controls, Script Commands, the Audio example, selecting clipboard history to merge, recent folders, joining a calendar meeting, kana folder search and fullscreen Settings passed'
}

def main [] {
    print 'usage: scripts/e2e.nu run <Dupin.app> [--out <dir>] [--record]'
}
