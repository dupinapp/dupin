use driver.nu [
    DUPIN
    poll
    press
    evidence
    log-count
    summon
    type-text
    wait-condition
    wait-for-log
    wait-frontmost
]
use ../e2e-state.nu [has-match is-focused-match is-focused-query]

export def system-commands-stage [out: path] {
    press $out lock-hotkey alt+space | ignore
    let focused = {|r| is-focused-match $r }
    poll $out lock-field $focused find --app $DUPIN --role textfield --first | ignore
    type-text $out lock-type lock | ignore
    let typed = {|r| is-focused-query $r lock }
    poll $out lock-query $typed find --app $DUPIN --role textfield --first | ignore
    let found = {|r| has-match $r }
    poll $out lock-clock $found find --app $DUPIN --name 'Clock /System/Applications' --exact --first | ignore
    poll $out lock-result $found find --app $DUPIN --name 'Lock Screen Lock this session' --exact --first | ignore
    evidence $out lock-results
    press $out lock-actions cmd+k | ignore
    let primary = (poll
        $out
        lock-selected-action
        {|r| has-match $r }
        find --app $DUPIN --role button --name '↩' --first
    )
    if $primary.data.match.name != 'Lock Screen ↩' {
        error make {msg: $'`lock` selected ($primary.data.match.name), not Lock Screen'}
    }
    evidence $out lock-selected
    type-text $out filter-record-shortcut 'record global' | ignore
    poll $out record-shortcut-selected $found find --app $DUPIN --role button --name 'Record Global Shortcut ↩' --exact --first | ignore
    press $out start-row-shortcut return | ignore
    poll $out row-shortcut-prompt $found find --app $DUPIN --name 'Press a shortcut' --first | ignore
    press $out row-shortcut-conflict alt+space | ignore
    poll $out panel-shortcut-conflict $found find --app $DUPIN --name 'is assigned to the panel shortcut' --first | ignore
    evidence $out panel-shortcut-conflict
    press $out cancel-row-shortcut escape | ignore
    poll $out row-shortcut-cancelled $found find --app $DUPIN --role button --name 'Record Global Shortcut ↩' --exact --first | ignore
    press $out lock-actions-close escape | ignore
    poll $out lock-back $typed find --app $DUPIN --role textfield --first | ignore
    press $out lock-close escape | ignore
}

export def row-shortcut-stage [out: path] {
    let log = $out | path join dupin.log
    let config = $out | path join config dupin config.jsonc
    let clock = 'file:/System/Applications/Clock.app'
    let applied = 'dupin-trace: config applied '
    let closed = 'dupin-trace: panel closed '
    let found = {|r| has-match $r }
    let typed = {|r| is-focused-query $r clock }
    let field = [
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ]
    let chords = {
        open --raw $config
        | from json
        | get --optional bindings
        | default {}
        | transpose chord target
        | where {|binding| ($binding.target | get --optional command) == $clock }
        | get chord
    }
    let open_actions = {|name: string|
        poll $out $'($name)-row' $found find --app $DUPIN --name 'Clock /System/Applications' --exact --first | ignore
        press $out $'($name)-actions' cmd+k | ignore
        poll $out $'($name)-open' $found find --app $DUPIN --role button --name '↩' --first | ignore
    }

    summon $out row-shortcut-summon | ignore
    poll $out row-shortcut-field {|r| is-focused-match $r } ...$field | ignore
    type-text $out row-shortcut-type clock | ignore
    poll $out row-shortcut-query $typed ...$field | ignore

    do $open_actions row-shortcut-send
    press $out row-shortcut-last down down down down down down down down down down down down | ignore
    poll $out row-shortcut-send-selected $found find --app $DUPIN --role button --name 'Send to… ↩' --exact --first | ignore
    press $out row-shortcut-receivers return | ignore
    poll $out row-shortcut-receivers-shown {|r| $r.ok and not (has-match $r) } find --app $DUPIN --role button --name 'Send to…' --first | ignore
    press $out row-shortcut-receivers-back escape | ignore
    poll $out row-shortcut-send-kept $found find --app $DUPIN --role button --name 'Send to… ↩' --exact --first | ignore

    type-text $out row-shortcut-filter 'record global' | ignore
    poll $out row-shortcut-unset $found find --app $DUPIN --role button --name 'Record Global Shortcut ↩' --exact --first | ignore
    press $out row-shortcut-start return | ignore
    poll $out row-shortcut-prompted $found find --app $DUPIN --name 'Press a shortcut' --first | ignore
    evidence $out row-shortcut-recording
    let before = log-count $log $applied
    press $out row-shortcut-chord ctrl+alt+k | ignore
    wait-for-log --after $before $log $applied
    let saved = do $chords
    if ($saved | length) != 1 {
        error make {
            msg: $'expected one shortcut for Clock, found ($saved | to json --raw)'
        }
    }
    poll $out row-shortcut-back $typed ...$field | ignore
    do $open_actions row-shortcut-shown
    type-text $out row-shortcut-shown-filter 'record global' | ignore
    poll $out row-shortcut-set $found find --app $DUPIN --role button --name 'Record Global Shortcut · ⌃⌥K ↩' --exact --first | ignore
    evidence $out row-shortcut-saved
    let before = log-count $log $closed
    press $out row-shortcut-hide escape escape | ignore
    wait-for-log --after $before $log $closed

    press $out row-shortcut-fire ctrl+alt+k | ignore
    wait-frontmost Clock
    evidence $out row-shortcut-opened
    ^osascript -e 'tell application "Clock" to quit'

    summon $out row-shortcut-clear-summon | ignore
    poll $out row-shortcut-clear-field {|r| is-focused-match $r } ...$field | ignore
    type-text $out row-shortcut-clear-type clock | ignore
    poll $out row-shortcut-clear-query $typed ...$field | ignore
    do $open_actions row-shortcut-clear
    type-text $out row-shortcut-clear-filter 'record global' | ignore
    poll $out row-shortcut-still-set $found find --app $DUPIN --role button --name 'Record Global Shortcut · ⌃⌥K ↩' --exact --first | ignore
    press $out row-shortcut-clear-start return | ignore
    poll $out row-shortcut-clear-prompted $found find --app $DUPIN --name 'Press a shortcut' --first | ignore
    press $out row-shortcut-remove backspace | ignore
    wait-condition 'the row shortcut to clear' { do $chords | is-empty }
    poll $out row-shortcut-cleared $typed ...$field | ignore
    let before = log-count $log $closed
    press $out row-shortcut-close escape | ignore
    wait-for-log --after $before $log $closed
}
