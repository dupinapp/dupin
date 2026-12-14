#!/usr/bin/env nix
#! nix shell --inputs-from .. nixpkgs#nushell --command nu --no-config-file

use e2e/driver.nu run-suite
use e2e/launcher.nu launcher-stage
use e2e/double-tap.nu [double-tap-stage double-tap-launch-stage]
use e2e/bottom.nu bottom-stage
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
use e2e/cli.nu cli-stage
use e2e/calendar.nu calendar-stage
use e2e/sectioned-list.nu [sectioned-list-stage]

# Run the scenario against `app`, keeping each step's last agent-desktop reply, a snapshot and a
# screenshot per stage, and Dupin's log in `out`.
def "main run" [app: path, --out: path = 'target/e2e', --record] {
    run-suite $app $out --record=$record {|out, cli|
        launcher-stage $out
        double-tap-stage $out
        bottom-stage $out
        snapshot-stage $out
        calculator-stage $out
        settings-stage $out $cli
        system-commands-stage $out
        system-pane $out
        file-actions-stage $out
        scripts-stage $out
        extension-images-stage $out
        extension-hide-stage $out
        sectioned-list-stage $out
        audio-stage $out
        reminders-stage $out
        with-env {XDG_RUNTIME_DIR: $cli.runtime, XDG_DATA_HOME: $cli.data} { cli-stage $out $cli.binary }
        settings-focus-loss-stage $out
    }
    let calendar = $out | path join calendar
    run-suite $app $calendar --record=$record --recording {|out, cli|
        launcher-stage $out
        calendar-stage $out
    }
    publish $calendar $out calendar
    let fullscreen = $out | path join fullscreen
    run-suite $app $fullscreen --record=$record {|out, _cli|
        launcher-stage $out
        settings-fullscreen-stage $out
    }
    let shared_key = $out | path join double-tap-launch
    (run-suite
        $app
        $shared_key
        --record=$record
        --hotkey ctrl+ctrl
        --selection-hotkey left_ctrl+left_ctrl
        {|out, _cli| double-tap-launch-stage $out }
    )
    publish $shared_key $out double-tap-launch
    print 'e2e: Double-tap hotkeys and a double press sharing the panel modifier at launch, Bottom position, Quick Look, Calculator, Settings and list keys, Bluetooth, Open with…, confirmed Trash, Reminders consent, CLI picker, Snapshot controls, Script Commands, the Audio example, joining a calendar meeting and fullscreen Settings passed'
}

def publish [from: path, out: path, prefix: string] {
    for file in (glob ($from | path join '*.{png,mp4}')) {
        let name = $file | path basename
        let name = if ($name | str starts-with $'($prefix)-') { $name } else { $'($prefix)-($name)' }
        cp $file ($out | path join $name)
    }
}

def main [] {
    print 'usage: scripts/e2e.nu run <Dupin.app> [--out <dir>] [--record]'
}
