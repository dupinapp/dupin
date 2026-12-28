use driver.nu [
    DUPIN
    ad
    evidence
    log-count
    poll
    press
    summon
    type-text
    wait-for-log
]
use ../e2e-state.nu [has-match is-focused-query]

export def sectioned-list-stage [out: path] {
    let config = $out | path join config dupin config.jsonc
    let original = open --raw $config
    let log = $out | path join dupin.log
    let ready = {|r| has-match $r }

    let closed = log-count $log 'dupin-trace: panel closed '
    press $out sectioned-start-close escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '

    for position in [center top bottom] {
        if $position != center {
            let applied = $'dupin-trace: config applied position=($position | str capitalize)'
            let before = log-count $log $applied
            let updated = $original
            | str replace --regex '"position": "[^"]*"' $'"position": "($position)"'
            | str replace '"rows": "auto"' '"rows": 12'
            $updated | save --force $config
            wait-for-log --after $before $log $applied
        }

        summon $out $'sectioned-($position)-summon' | ignore
        poll $out $'sectioned-($position)-field' {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
        type-text $out $'sectioned-($position)-keyword' 'sectiontest rows ' | ignore
        if $position == center {
            poll $out sectioned-enable $ready find --app $DUPIN --name 'Turn on E2E Sectioned List' --first | ignore
            evidence $out sectioned-off
            press $out sectioned-turn-on return | ignore
        }
        poll $out $'sectioned-($position)-first-row' $ready find --app $DUPIN --name 'Section row 1' --first | ignore
        let direction = if $position == bottom { 'up' } else { 'down' }
        let steps = 1..15 | each { $direction }
        press $out $'sectioned-($position)-scroll' ...$steps | ignore
        poll $out $'sectioned-($position)-selected-row' $ready find --app $DUPIN --name 'Section row 16' --first | ignore
        sleep 500ms
        evidence $out $'sectioned-($position)-scrolled'
        type-text $out $'windowed-($position)-keyword' 'windowed' | ignore
        poll $out $'windowed-($position)-first' $ready find --app $DUPIN --name 'Preview for row 1.' --first | ignore
        let previous = if $position == bottom { 'down' } else { 'up' }
        press $out $'windowed-($position)-wrap' $previous | ignore
        poll $out $'windowed-($position)-last' $ready find --app $DUPIN --name 'Preview for row 50.' --first | ignore
        poll $out $'windowed-($position)-title' $ready find --app $DUPIN --name 'Windowed row 50' --exact --first | ignore
        evidence $out $'windowed-($position)-wrapped'
        press $out $'windowed-($position)-return' $direction | ignore
        poll $out $'windowed-($position)-restored' $ready find --app $DUPIN --name 'Preview for row 1.' --first | ignore
        press $out $'sectioned-($position)-clear' cmd+a backspace | ignore
        poll $out $'sectioned-($position)-empty-query' {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
        let closed = log-count $log 'dupin-trace: panel closed '
        press $out $'sectioned-($position)-hide' escape | ignore
        wait-for-log --after $closed $log 'dupin-trace: panel closed '
    }

    let restored = log-count $log 'dupin-trace: config applied position=Center'
    $original | save --force $config
    wait-for-log --after $restored $log 'dupin-trace: config applied position=Center'
    summon $out sectioned-end-summon | ignore
    catalogue-first $out
}

def catalogue-first [out: path] {
    let ready = {|r| has-match $r }
    poll $out catalogue-first-field {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    type-text $out catalogue-first-keyword 'firsttest ' | ignore
    poll $out catalogue-first-enable $ready find --app $DUPIN --name 'Turn on E2E Catalogue First' --first | ignore
    press $out catalogue-first-turn-on return | ignore
    poll $out catalogue-first-listed $ready find --app $DUPIN --name 'Other entry' --first | ignore

    let log = $out | path join dupin.log
    let start = open --raw $log | lines | length
    let local = 'dupin-trace: results partial query="match" items=3'
    let before_local = log-count $log $local
    let done = 'dupin-trace: results done query="match" items=4'
    let before_done = log-count $log $done
    type-text $out catalogue-first-query 'match' | ignore
    for _ in 1..200 {
        if (log-count $log $local) > $before_local { break }
        sleep 20ms
    }
    let during = $out | path join catalogue-first-during.png
    ^screencapture -x $during
    if (log-count $log $done) > $before_done { rm $during }
    wait-for-log --after $before_done $log $done
    let traced = open --raw $log
    | lines
    | skip $start
    | parse --regex 'dupin-trace: results (?<phase>partial|done) query="match" items=(?<items>\d+)'
    | each {|line| $'($line.phase) ($line.items)' }
    let order = ['partial 1' 'partial 3' 'partial 4' 'done 4']
    if $traced != $order {
        error make {
            msg: $'Expected the request, then the local matches, then the lookup: ($order), not ($traced)'
        }
    }

    let listed = (rows-named
        $out
        catalogue-first-after
        entry
        {|names| 'Computed entry' in $names }
    )
    let expected = ['Match entry one' 'Match entry two' 'Computed entry']
    if $listed.name != $expected {
        error make {msg: $'Expected ($expected) after the lookup, not ($listed.name)'}
    }
    let asked = 'Allow E2E Catalogue First'
    let request = rows-named $out catalogue-first-request $asked {|names|
        $names | is-not-empty
    }
    if $request.0.bounds.y >= $listed.0.bounds.y {
        error make {msg: 'The permission request must be listed above the local matches'}
    }
    evidence $out catalogue-first-after

    press $out catalogue-first-clear cmd+a backspace backspace | ignore
    poll $out catalogue-first-cleared {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
}

def rows-named [
    out: path
    name: string
    containing: string
    done: closure
] {
    mut rows = []
    for _ in 1..50 {
        let reply = ad $out $name find --app $DUPIN --role statictext --name $containing --limit 0
        $rows = $reply.data?.matches? | default [] | sort-by bounds.y
        if (do $done ($rows | get --optional name | default [])) { return $rows }
        sleep 100ms
    }
    error make {msg: $'timed out waiting for ($name): ($rows)'}
}
