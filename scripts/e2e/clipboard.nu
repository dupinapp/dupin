use driver.nu [
    DUPIN
    evidence
    log-count
    mentions
    poll
    press
    summon
    type-text
    wait-condition
    wait-for-log
]
use ../e2e-state.nu [has-match is-focused-query]

export def clipboard-stage [out: path] {
    type-text $out clipboard-keyword 'clip ' | ignore
    let found = {|r| has-match $r }
    poll $out clipboard-long $found find --app $DUPIN --name '1000000 characters' --first | ignore
    poll $out clipboard-short $found find --app $DUPIN --name 'Keep this copy' --first | ignore
    evidence $out clipboard-history

    press $out clipboard-actions cmd+k | ignore
    type-text $out clipboard-filter 'delete' | ignore
    poll $out clipboard-action $found find --app $DUPIN --name 'Delete from History' --first | ignore
    evidence $out clipboard-delete
    press $out clipboard-remove return | ignore
    let removed = {|r|
        let tree = $r.data? | to json --raw
        $r.ok and ($tree | str contains 'Keep this copy') and not ($tree | str contains 'Long single line')
    }
    poll $out clipboard-remaining $removed snapshot --app $DUPIN | ignore
    evidence $out clipboard-after-delete

    type-text $out clipboard-select-keep keep | ignore
    poll $out clipboard-only-keep (only 'Keep this copy' 'Then this one') snapshot --app $DUPIN | ignore
    press $out clipboard-select-first cmd+b | ignore
    poll $out clipboard-one-selected $found find --app $DUPIN --name '1 selected' --exact --first | ignore
    press $out clipboard-select-clear cmd+a | ignore
    type-text $out clipboard-select-then then | ignore
    poll $out clipboard-only-then (only 'Then this one' 'Keep this copy') snapshot --app $DUPIN | ignore
    press $out clipboard-select-second cmd+b | ignore
    poll $out clipboard-two-selected $found find --app $DUPIN --name '2 selected' --exact --first | ignore
    press $out clipboard-merge-actions cmd+k | ignore
    type-text $out clipboard-merge-filter merge | ignore
    poll $out clipboard-merge $found find --app $DUPIN --name 'Merge selected clipboard text (2)' --first | ignore
    evidence $out clipboard-merge
    press $out clipboard-merge-back escape | ignore

    press $out clipboard-clear-query cmd+a backspace backspace | ignore
    poll $out clipboard-reset {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    poll $out clipboard-selection-cleared {|r| $r.ok and not (mentions $r '2 selected') } snapshot --app $DUPIN | ignore
}

export def clipboard-merge-stage [out: path, cli: record] {
    let found = {|r| has-match $r }
    let log = $out | path join dupin.log
    let first = 'Dupin E2E first copy'
    let second = 'Dupin E2E second copy'
    let copies = [
        [word, row, text];
        [left, 'Oversize left', ('Oversize left ' | fill -a l -c x -w 600000)]
        [right, 'Oversize right', ('Oversize right ' | fill -a l -c x -w 600000)]
        [first, 'first copy', $first]
        [second, 'second copy', $second]
    ]
    set-clipboard-history $out $cli true
    summon $out clipboard-merge-summon | ignore
    poll $out clipboard-merge-panel {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    type-text $out clipboard-merge-keyword 'clip ' | ignore
    poll $out clipboard-merge-history $found find --app $DUPIN --name 'Nothing copied yet' --first | ignore
    press $out clipboard-merge-nothing-to-select cmd+b | ignore
    evidence $out clipboard-merge-empty
    (poll
        $out
        clipboard-merge-quiet
        {|r| $r.ok and not (mentions $r 'This result cannot be collected.') }
        snapshot
        --app
        $DUPIN
    ) | ignore
    for copy in $copies {
        if $copy.word == second {
            copy-slowly $copy.text
        } else {
            $copy.text | ^pbcopy
        }
        poll $out $'clipboard-merge-copied-($copy.word)' $found find --app $DUPIN --name $copy.row --first | ignore
    }
    toggle-copy $out first 'first copy' 'second copy' 1
    toggle-copy $out second 'second copy' 'first copy' 2
    toggle-copy $out left 'Oversize left' 'Oversize right' 3
    toggle-copy $out right 'Oversize right' 'Oversize left' 4

    merge-selected $out clipboard-merge-large 4
    press $out clipboard-merge-large-run return | ignore
    poll $out clipboard-merge-too-large $found find --app $DUPIN --name 'combined text exceeds 1 MiB' --first | ignore
    poll $out clipboard-merge-kept $found find --app $DUPIN --name '4 selected' --exact --first | ignore
    if (^pbpaste) != $second { error make {msg: 'A refused merge changed the clipboard'} }
    evidence $out clipboard-merge-too-large

    press $out clipboard-merge-drop-right cmd+b | ignore
    poll $out clipboard-merge-three $found find --app $DUPIN --name '3 selected' --exact --first | ignore
    toggle-copy $out left 'Oversize left' 'Oversize right' 2
    merge-selected $out clipboard-merge-retry 2
    evidence $out clipboard-merge-retry
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out clipboard-merge-retry-run return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    wait-condition 'the merged text' { (^pbpaste) != $second }
    let merged = ^pbpaste
    let expected = $"($first)\n($second)"
    if $merged != $expected {
        error make {
            msg: $'Expected the clipboard to hold ($expected | to json --raw), but it holds ($merged | str substring 0..200 | to json --raw)'
        }
    }
    set-clipboard-history $out $cli false
}

def copy-slowly [text: string] {
    let script = "
        ObjC.import('AppKit')
        function run([text]) {
            const board = $.NSPasteboard.generalPasteboard
            board.clearContents
            delay(1.5)
            if (!board.setStringForType($(text), $.NSPasteboardTypeString)) throw new Error('The copy failed')
        }
    "
    ^osascript -l JavaScript -e $script $text
}

def set-clipboard-history [out: path, cli: record, enabled: bool] {
    with-env {XDG_RUNTIME_DIR: $cli.runtime, XDG_DATA_HOME: $cli.data} {
        let base = $out | path join clipboard-config-base.json
        let desired = $out | path join clipboard-config-desired.json
        ^$cli.binary config get --json | save --force $base
        open $base
        | upsert clipboard.enabled $enabled
        | upsert clipboard.max_entry_bytes 1048576
        | to json
        | save --force $desired
        ^$cli.binary config set $base $desired | ignore
    }
}

def toggle-copy [
    out: path
    word: string
    shown: string
    hidden: string
    selected: int
] {
    press $out $'clipboard-merge-($word)-query' cmd+a | ignore
    type-text $out $'clipboard-merge-($word)-type' $word | ignore
    poll $out $'clipboard-merge-($word)-row' (only $shown $hidden) snapshot --app $DUPIN | ignore
    press $out $'clipboard-merge-($word)-toggle' cmd+b | ignore
    (poll
        $out
        $'clipboard-merge-($word)-selected'
        {|r| has-match $r }
        find
        --app
        $DUPIN
        --name
        $'($selected) selected'
        --exact
        --first
    ) | ignore
}

def merge-selected [out: path, name: string, count: int] {
    press $out $'($name)-actions' cmd+k | ignore
    type-text $out $'($name)-filter' merge | ignore
    (poll
        $out
        $name
        {|r| has-match $r }
        find
        --app
        $DUPIN
        --name
        $"Merge selected clipboard text \(($count))"
        --first
    ) | ignore
}

def only [shown: string, hidden: string]: nothing -> closure {
    {|r|
        let tree = $r.data? | to json --raw
        $r.ok and ($tree | str contains $shown) and not ($tree | str contains $hidden)
    }
}
