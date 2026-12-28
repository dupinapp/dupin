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

    type-text $out catalogue-first-query 'match' | ignore
    let local = ['Match entry one' 'Match entry two']
    let during = (entries
        $out
        catalogue-first-during
        {|names| 'Match entry two' in $names and 'Other entry' not-in $names }
    )
    if $during != $local {
        error make {msg: $'Expected ($local) while the lookup ran, not ($during)'}
    }
    evidence $out catalogue-first-during
    let after = entries $out catalogue-first-after {|names| 'Computed entry' in $names }
    let expected = $local | append 'Computed entry'
    if $after != $expected {
        error make {msg: $'Expected ($expected) after the lookup, not ($after)'}
    }
    evidence $out catalogue-first-after

    press $out catalogue-first-clear cmd+a backspace backspace | ignore
    poll $out catalogue-first-cleared {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
}

def entries [out: path, name: string, done: closure] {
    mut names = []
    for _ in 1..50 {
        let reply = ad $out $name find --app $DUPIN --role statictext --name entry --limit 0
        $names = $reply.data?.matches? | default [] | sort-by bounds.y | get name
        if (do $done $names) { return $names }
        sleep 100ms
    }
    error make {msg: $'timed out waiting for ($name): ($names)'}
}
