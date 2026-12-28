use driver.nu [
    DUPIN
    poll
    press
    evidence
    hold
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
    let staged = $out | path join config.jsonc.staged
    let clock_app = '/System/Applications/Clock.app'
    let bundle = ^plutil -extract CFBundleIdentifier raw -o - ($clock_app | path join Contents Info.plist) | str trim
    let by_path = $'file:($clock_app)'
    let by_bundle = $'app:($bundle)'
    let applied = 'dupin-trace: config applied '
    let closed = 'dupin-trace: panel closed '
    let found = {|r| has-match $r }
    let gone = {|r| $r.ok and not (has-match $r) }
    let field = [
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ]
    let recorder = {|title: string|
        [
            find
            --app
            $DUPIN
            --role
            button
            --name
            $'Record Global Shortcut · ($title)'
            --exact
            --first
        ]
    }
    let bindings = {
        open --raw $config
        | from json
        | get --optional bindings
        | default {}
        | transpose chord target
        | each {|binding| {chord: $binding.chord, command: ($binding.target | get --optional command | default '')} }
    }
    let bound = {
        do $bindings | where command in [$by_path $by_bundle]
    }
    let expect_bound = {|command: string|
        let entries = do $bound
        if ($entries | length) != 1 or ($entries | first | get command) != $command {
            error make {
                msg: $'expected one ($command) shortcut for Clock, found ($entries | to json --raw)'
            }
        }
        $entries | first | get chord
    }
    let replace_config = {|source: string, mode: string|
        $source | save --force $staged
        ^chmod $mode $staged
        let before = log-count $log $applied
        mv --force $staged $config
        wait-for-log --after $before $log $applied
    }
    let query_is = {|name: string, query: string|
        poll $out $name {|r| is-focused-query $r $query } ...$field | ignore
    }
    let search = {|name: string, query: string|
        summon $out $'($name)-summon' | ignore
        poll $out $'($name)-field' {|r| is-focused-match $r } ...$field | ignore
        type-text $out $'($name)-type' $query | ignore
    }
    let search_clock = {|name: string|
        do $search $name clock
        do $query_is $'($name)-query' clock
    }
    let open_actions = {|name: string|
        poll $out $'($name)-row' $found find --app $DUPIN --name 'Clock /System/Applications' --exact --first | ignore
        press $out $'($name)-actions' cmd+k | ignore
        poll $out $'($name)-open' $found find --app $DUPIN --role button --name '↩' --first | ignore
    }
    let choose = {|name: string, title: string|
        type-text $out $'($name)-filter' 'record global' | ignore
        poll $out $'($name)-choice' $found find --app $DUPIN --role button --name $'($title) ↩' --exact --first | ignore
    }
    let start = {|name: string, row: string|
        press $out $'($name)-start' return | ignore
        poll $out $'($name)-recorder' $found ...(do $recorder $row) | ignore
    }
    let record = {|name: string, chord: string|
        let before = log-count $log $applied
        press $out $'($name)-chord' $chord | ignore
        wait-for-log --after $before $log $applied
    }
    let hide = {|name: string, keys: list<string>|
        let before = log-count $log $closed
        press $out $name ...$keys | ignore
        wait-for-log --after $before $log $closed
    }

    do $hide row-shortcut-launched [escape]
    do $search_clock row-shortcut
    do $open_actions row-shortcut-send
    type-text $out row-shortcut-send-filter 'send to' | ignore
    poll $out row-shortcut-send-selected $found find --app $DUPIN --role button --name 'Send to… ↩' --exact --first | ignore
    press $out row-shortcut-receivers return | ignore
    poll $out row-shortcut-receivers-shown $gone find --app $DUPIN --role button --name 'Send to…' --first | ignore
    press $out row-shortcut-receivers-back escape | ignore
    poll $out row-shortcut-send-kept $found find --app $DUPIN --role button --name 'Send to… ↩' --exact --first | ignore
    press $out row-shortcut-send-close escape | ignore

    do $open_actions row-shortcut-unset
    do $choose row-shortcut-unset 'Record Global Shortcut'
    do $start row-shortcut-unset Clock
    evidence $out row-shortcut-recording
    let fired = 'dupin-trace: hotkey fired ctrl+alt+k '
    let fired_before = log-count $log $fired
    let applied_before = log-count $log $applied
    hold $out row-shortcut-held-chord ctrl+alt+k | ignore
    wait-for-log --after $applied_before $log $applied
    do $query_is row-shortcut-back clock
    sleep 1sec
    if (log-count $log $fired) != $fired_before or (^pgrep -x Clock | complete).exit_code == 0 {
        error make {msg: 'Holding the chord while recording it fired the new shortcut'}
    }
    let first = do $expect_bound $by_path

    do $open_actions row-shortcut-replace
    do $choose row-shortcut-replace 'Record Global Shortcut · ⌃⌥K'
    evidence $out row-shortcut-saved
    do $start row-shortcut-replace Clock
    let refreshed = open --raw $config | from json | upsert show_recent true | to json
    do $replace_config $refreshed '644'
    poll $out row-shortcut-refreshed $found ...(do $recorder Clock) | ignore
    do $record row-shortcut-replaced ctrl+alt+h
    do $query_is row-shortcut-replaced-back clock
    if (do $expect_bound $by_path) == $first {
        error make {msg: $'($first) was not replaced'}
    }
    do $hide row-shortcut-hide [escape]

    press $out row-shortcut-fire ctrl+alt+h | ignore
    wait-frontmost Clock
    evidence $out row-shortcut-opened
    ^osascript -e 'tell application "Clock" to quit' | complete | ignore
    wait-condition 'Clock to quit' { (^pgrep -x Clock | complete).exit_code == 1 }

    do $search_clock row-shortcut-clear
    do $open_actions row-shortcut-clear
    do $choose row-shortcut-clear 'Record Global Shortcut · ⌃⌥H'
    do $start row-shortcut-clear Clock
    hold $out row-shortcut-held-clear backspace | ignore
    wait-condition 'the row shortcut to clear' { do $bound | is-empty }
    sleep 500ms
    do $query_is row-shortcut-cleared clock
    hold $out row-shortcut-held-search backspace | ignore
    do $query_is row-shortcut-repeats ''
    do $hide row-shortcut-close [escape]
    let shown = open --raw $config | from json | reject show_recent | to json
    do $replace_config $shown '644'

    let original = open --raw $config
    let invalid = 'config.jsonc is invalid'
    let invalid_before = log-count $log $invalid
    '{' | save --force $staged
    mv --force $staged $config
    wait-for-log --after $invalid_before $log $invalid
    do $search_clock row-shortcut-failed
    do $open_actions row-shortcut-failed
    do $choose row-shortcut-failed 'Record Global Shortcut'
    do $start row-shortcut-failed Clock
    press $out row-shortcut-failed-chord ctrl+alt+j | ignore
    poll $out row-shortcut-failed-kept {|r| $r.ok and $r.data?.match?.value? == '⌃⌥J' } ...(do $recorder Clock) | ignore
    poll $out row-shortcut-failed-once $gone find --app $DUPIN --name 'column 2; config.jsonc' --first | ignore
    evidence $out row-shortcut-save-failed
    do $hide row-shortcut-failed-close [escape escape escape]
    let released = 'dupin-trace: hotkey fired ctrl+alt+j '
    let released_before = log-count $log $released
    press $out row-shortcut-failed-released ctrl+alt+j | ignore
    sleep 1sec
    if (log-count $log $released) != $released_before {
        error make {msg: 'Dupin still holds the chord whose save failed'}
    }

    let settings = $original | from json
    let by_hand = $settings
    | upsert bindings (
        $settings
        | get --optional bindings
        | default {}
        | insert 'ctrl+alt+l' {target: dupin, command: $by_bundle}
    )
    | upsert advanced {kinds: {app: {hide: [open]}, file: {hide: [open]}}}
    do $replace_config ($by_hand | to json) '644'
    do $search_clock row-shortcut-adopted
    do $open_actions row-shortcut-adopted
    do $choose row-shortcut-adopted 'Record Global Shortcut · ⌃⌥L'
    evidence $out row-shortcut-adopted
    do $start row-shortcut-adopted Clock
    do $record row-shortcut-rewritten ctrl+alt+k
    do $query_is row-shortcut-rewritten-back clock
    do $expect_bound $by_bundle
    do $hide row-shortcut-adopted-close [escape]

    do $search row-shortcut-browse '/System/Applications/Clock'
    poll $out row-shortcut-browse-row $found find --app $DUPIN --name 'Clock.app' --first | ignore
    press $out row-shortcut-browse-actions cmd+k | ignore
    do $choose row-shortcut-browse 'Record Global Shortcut · ⌃⌥K'
    evidence $out row-shortcut-browsed
    do $hide row-shortcut-browse-close [alt+space]

    do $search_clock row-shortcut-unbind
    do $open_actions row-shortcut-unbind
    do $choose row-shortcut-unbind 'Record Global Shortcut · ⌃⌥K'
    do $start row-shortcut-unbind Clock
    press $out row-shortcut-unbind-key backspace | ignore
    wait-condition 'the app: shortcut to clear' { do $bound | is-empty }
    do $query_is row-shortcut-unbound clock
    do $hide row-shortcut-unbind-close [escape]

    let aliased = open --raw $config | from json | upsert aliases {ck: $by_bundle} | to json
    do $replace_config $aliased '644'
    do $search row-shortcut-alias ck
    do $query_is row-shortcut-alias-query ck
    poll $out row-shortcut-alias-row $found find --app $DUPIN --name 'Clock' --first | ignore
    press $out row-shortcut-alias-actions cmd+k | ignore
    do $choose row-shortcut-alias 'Record Global Shortcut'
    do $start row-shortcut-alias Clock
    do $record row-shortcut-alias-recorded ctrl+alt+l
    do $query_is row-shortcut-alias-back ck
    do $expect_bound $by_bundle
    do $hide row-shortcut-alias-close [escape]

    let current = open --raw $config | from json
    let entry = do $expect_bound $by_bundle
    let managed = $current
    | upsert bindings (
        $current.bindings
        | reject $entry
        | insert 'ctrl+alt+j' {target: dupin, command: $by_bundle}
    )
    do $replace_config ($managed | to json) '444'
    let title = 'Record Global Shortcut · ⌃⌥J · Set in config.jsonc'
    do $search_clock row-shortcut-locked
    do $open_actions row-shortcut-locked
    type-text $out row-shortcut-locked-filter 'record global' | ignore
    poll $out row-shortcut-locked-choice $found find --app $DUPIN --role button --name $title --exact --first | ignore
    press $out row-shortcut-locked-start return | ignore
    poll $out row-shortcut-locked-kept $found find --app $DUPIN --role button --name $title --exact --first | ignore
    poll $out row-shortcut-locked-recorder $gone ...(do $recorder Clock) | ignore
    evidence $out row-shortcut-locked
    do $hide row-shortcut-locked-close [escape escape]

    let picked = $out | path join row-selection
    mkdir $picked
    for name in [a.txt b.txt] {
        'fixture' | save --force ($picked | path join $name)
    }
    let mark_and_open = {|name: string|
        do $search $name $'($picked)/'
        poll $out $'($name)-listed' $found find --app $DUPIN --name 'b.txt' --first | ignore
        press $out $'($name)-mark' cmd+b | ignore
        poll $out $'($name)-one' $found find --app $DUPIN --name '1 selected' --exact --first | ignore
        press $out $'($name)-actions' down cmd+k | ignore
    }
    let run_operation = {|name: string, filter: string, title: string|
        type-text $out $'($name)-filter' $filter | ignore
        poll $out $'($name)-offered' $found find --app $DUPIN --role button --name $title --first | ignore
        press $out $'($name)-run' return | ignore
    }
    let selected = {|name: string, count: int|
        poll $out $name $found find --app $DUPIN --name $'($count) selected' --exact --first | ignore
    }

    do $mark_and_open row-shortcut-locked-selection
    type-text $out row-shortcut-locked-dimmed-filter 'record global' | ignore
    poll $out row-shortcut-locked-dimmed $found find --app $DUPIN --role button --name 'Record Global Shortcut · Set in config.jsonc' --exact --first | ignore
    press $out row-shortcut-locked-dimmed-clear cmd+a backspace | ignore
    (do
        $run_operation
        row-shortcut-locked-add
        'add to selection'
        'Add to selection'
    )
    do $selected row-shortcut-locked-two 2
    do $hide row-shortcut-locked-selection-close [alt+space]
    do $replace_config $original '644'

    do $mark_and_open row-shortcut-selection
    do $choose row-shortcut-selection 'Record Global Shortcut'
    do $start row-shortcut-selection b.txt
    press $out row-shortcut-selection-toggle cmd+b | ignore
    poll $out row-shortcut-selection-refused $found find --app $DUPIN --name '⌘B is assigned to the selection.' --first | ignore
    evidence $out row-shortcut-selection-refused
    press $out row-shortcut-selection-back escape escape | ignore
    do $selected row-shortcut-selection-kept 1
    press $out row-shortcut-selection-add-actions cmd+k | ignore
    (do
        $run_operation
        row-shortcut-selection-add
        'add to selection'
        'Add to selection'
    )
    do $selected row-shortcut-selection-two 2
    evidence $out row-shortcut-selection
    press $out row-shortcut-selection-send-actions cmd+k | ignore
    do $run_operation row-shortcut-selection-send 'send to' 'Send to…'
    poll $out row-shortcut-selection-receivers $gone find --app $DUPIN --role button --name 'Send to…' --first | ignore
    press $out row-shortcut-selection-receivers-back escape escape | ignore
    press $out row-shortcut-selection-remove-actions cmd+k | ignore
    (do
        $run_operation
        row-shortcut-selection-remove
        'remove from selection'
        'Remove from selection'
    )
    do $selected row-shortcut-selection-removed 1
    do $hide row-shortcut-selection-close [alt+space]

    let folder = $out | path join row-gone
    mkdir $folder
    'fixture' | save --force ($folder | path join gone.txt)
    do $search row-shortcut-gone ($folder | path join gone)
    poll $out row-shortcut-gone-row $found find --app $DUPIN --name 'gone.txt' --first | ignore
    press $out row-shortcut-gone-actions cmd+k | ignore
    do $choose row-shortcut-gone 'Record Global Shortcut'
    do $start row-shortcut-gone gone.txt
    rm ($folder | path join gone.txt)
    do $replace_config (
        $original
        | from json
        | upsert show_recent true
        | to json
    ) '644'
    poll $out row-shortcut-gone-kept $found ...(do $recorder gone.txt) | ignore
    press $out row-shortcut-gone-chord ctrl+alt+u | ignore
    poll $out row-shortcut-gone-notice $found find --app $DUPIN --name 'gone.txt is no longer listed' --first | ignore
    poll $out row-shortcut-gone-closed $gone ...(do $recorder gone.txt) | ignore
    evidence $out row-shortcut-gone
    if (do $bindings | any {|binding| $binding.command | str ends-with gone.txt }) {
        error make {msg: 'A shortcut was recorded for a row that is no longer listed'}
    }
    do $hide row-shortcut-gone-close [alt+space]
    do $replace_config $original '644'

    do $search row-shortcut-extension passphrase
    poll $out row-shortcut-extension-row $found find --app $DUPIN --role statictext --name 'Passphrase' --exact --first | ignore
    press $out row-shortcut-extension-actions cmd+k | ignore
    do $choose row-shortcut-extension 'Record Global Shortcut'
    do $start row-shortcut-extension Passphrase
    do $record row-shortcut-extension-recorded ctrl+alt+u
    do $query_is row-shortcut-extension-back passphrase
    let listed = do $bindings | where {|binding| $binding.command | str ends-with '/passphrase' }
    if ($listed | length) != 1 {
        error make {
            msg: $'expected one shortcut for the Passphrase row, found ($listed | to json --raw)'
        }
    }
    do $hide row-shortcut-extension-close [escape]
    '' | ^pbcopy
    press $out row-shortcut-extension-fire ctrl+alt+u | ignore
    wait-condition 'the extension row to copy its text' { (^pbpaste) == 'dupin-e2e-passphrase' }
    do $replace_config $original '644'
}
