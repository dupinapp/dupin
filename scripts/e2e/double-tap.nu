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
use ../e2e-state.nu is-focused-match

export def double-tap-stage [out: path] {
    let log = $out | path join dupin.log
    let config = $out | path join config dupin config.jsonc
    let focused = {|r| is-focused-match $r }
    let shows = {|value|
        {|r| $r.ok and $r.data?.match?.value? == $value }
    }

    hide-panel $out $log double-tap-hide
    set-hotkey $log $config double-ctrl
    tap-twice $out double-ctrl-tap left_ctrl | ignore
    poll $out double-ctrl-field $focused find --app $DUPIN --role textfield --first | ignore
    evidence $out double-ctrl-summoned

    hide-panel $out $log double-ctrl-hide
    set-hotkey $log $config double-right_ctrl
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
