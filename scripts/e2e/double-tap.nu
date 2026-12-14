use driver.nu [
    DUPIN
    ad
    poll
    press
    summon
    tap-twice
    evidence
    wait-condition
    wait-for-log
    log-count
]
use launcher.nu close-startup-welcome
use ../e2e-state.nu is-focused-match

export def double-tap-stage [out: path] {
    let log = $out | path join dupin.log
    let config = $out | path join config dupin config.jsonc
    let focused = {|r| is-focused-match $r }
    let shows = {|value|
        {|r| $r.ok and $r.data?.match?.value? == $value }
    }

    hide-panel $out $log double-tap-hide
    set-hotkey $log $config ctrl+ctrl
    tap-twice $out double-ctrl-tap left_ctrl | ignore
    poll $out double-ctrl-field $focused find --app $DUPIN --role textfield --first | ignore
    evidence $out double-ctrl-summoned

    hide-panel $out $log double-ctrl-hide
    set-hotkey $log $config right_ctrl+right_ctrl
    tap-twice $out double-right-ctrl-tap right_ctrl | ignore
    poll $out double-right-ctrl-field $focused find --app $DUPIN --role textfield --first | ignore
    evidence $out double-right-ctrl-summoned

    press $out double-tap-open-settings 'cmd+,' | ignore
    let recorder = (poll
        $out
        settings-double-press
        (do $shows 'Right ⌃⌃')
        find --app $DUPIN --role button --name 'Show Dupin' --exact --first
    )
    evidence $out settings-double-press

    ad $out double-press-recorder click $recorder.data.match.ref_id | ignore
    poll $out double-press-recording $focused find --app $DUPIN --role button --name 'Show Dupin' --exact --first | ignore
    press $out double-press-remove backspace | ignore
    let cleared = (poll
        $out
        double-press-cleared
        (do $shows 'Not set')
        find --app $DUPIN --role button --name 'Show Dupin' --exact --first
    )
    wait-condition 'the cleared hotkey save' { (open --raw $config | from json | get hotkey) == '' }

    ad $out chord-recorder click $cleared.data.match.ref_id | ignore
    poll $out chord-recording $focused find --app $DUPIN --role button --name 'Show Dupin' --exact --first | ignore
    press $out chord-record alt+space | ignore
    (poll
        $out
        chord-recorded
        (do $shows '⌥Space')
        find --app $DUPIN --role button --name 'Show Dupin' --exact --first
    ) | ignore
    wait-condition 'the recorded hotkey save' { (open --raw $config | from json | get hotkey) == 'alt+space' }
    evidence $out settings-chord-recorded

    press $out double-tap-close-settings cmd+w | ignore
    summon $out double-tap-chord-summon | ignore
    poll $out double-tap-chord-field $focused find --app $DUPIN --role textfield --first | ignore

    let accepted = open --raw $config
    hide-panel $out $log double-tap-reject-hide
    (reject-config
        $log
        $config
        $accepted
        {hotkey: 'ctrl+ctrl', selection_hotkey: 'left_ctrl+left_ctrl'}
        '⌃⌃ and Left ⌃⌃ share a key.'
    )
    (reject-config
        $log
        $config
        $accepted
        {bindings: {'ctrl+ctrl': {target: app, bundle_id: com.apple.calculator}}}
        'A shortcut in bindings is invalid.'
    )
    summon $out double-tap-kept-summon | ignore
    poll $out double-tap-kept-field $focused find --app $DUPIN --role textfield --first | ignore
    evidence $out double-tap-rejected-kept
    $accepted | save --force $config
}

export def double-tap-launch-stage [out: path] {
    let log = $out | path join dupin.log
    let config = $out | path join config dupin config.jsonc
    close-startup-welcome $out
    wait-for-log $log "Couldn't register the selection hotkey (Left ⌃⌃): the panel hotkey uses the same modifier."
    wait-condition 'the migrated config.jsonc' { $config | path exists }
    set-hotkey $log $config alt+space

    let fired = log-count $log 'dupin-trace: hotkey fired left_ctrl+left_ctrl '
    tap-twice $out selection-double-tap left_ctrl | ignore
    wait-for-log --after $fired $log 'dupin-trace: hotkey fired left_ctrl+left_ctrl '
    poll $out selection-double-tap-field {|r| is-focused-match $r } find --app $DUPIN --role textfield --first | ignore
    evidence $out selection-double-tap
}

def reject-config [
    log: path
    config: path
    accepted: string
    change: record
    problem: string
] {
    let line = $'dupin: ($problem)'
    let rejected = log-count $log $line
    $accepted | from json | merge $change | to json --indent 2 | save --force $config
    wait-for-log --after $rejected $log $line
}

def hide-panel [out: path, log: path, name: string] {
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out $name escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
}

def set-hotkey [log: path, config: path, hotkey: string] {
    let applied = log-count $log 'dupin-trace: config applied '
    open --raw $config
    | str replace --regex '"hotkey": "[^"]*"' $'"hotkey": "($hotkey)"'
    | save --force $config
    wait-for-log --after $applied $log 'dupin-trace: config applied '
}
