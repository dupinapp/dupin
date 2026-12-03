use driver.nu [
    DUPIN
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
    let config = $out | path join config dupin config.toml
    let original = open --raw $config
    let log = $out | path join dupin.log
    let ready = {|r| has-match $r }

    let closed = log-count $log 'dupin-trace: panel closed '
    press $out sectioned-start-close escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '

    for position in [center top bottom] {
        let label = $position | str capitalize
        let applied = log-count $log $'dupin-trace: config applied position=($label)'
        if $position != center {
            let updated = $original
            | str replace --regex '(?m)^position = "[^"]*"$' $'position = "($position)"'
            | str replace 'rows = "auto"' 'rows = 12'
            $updated | save --force $config
        }

        summon $out $'sectioned-($position)-summon' | ignore
        if $position != center {
            wait-for-log --after $applied $log $'dupin-trace: config applied position=($label)'
        }
        poll $out $'sectioned-($position)-field' {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
        type-text $out $'sectioned-($position)-keyword' 'sectiontest rows ' | ignore
        poll $out $'sectioned-($position)-first-row' $ready find --app $DUPIN --name 'Section row 1' --first | ignore
        let direction = if $position == bottom { 'up' } else { 'down' }
        let steps = 1..15 | each { $direction }
        press $out $'sectioned-($position)-scroll' ...$steps | ignore
        poll $out $'sectioned-($position)-selected-row' $ready find --app $DUPIN --name 'Section row 16' --first | ignore
        sleep 500ms
        evidence $out $'sectioned-($position)-scrolled'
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
}
