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

export def digit-word-start-stage [out: path] {
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out digit-word-start-close escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    summon $out digit-word-start-summon | ignore
    (poll
        $out
        digit-word-start-field
        {|r| is-focused-query $r '' }
        find --app $DUPIN --role textfield --first
    ) | ignore
    type-text $out digit-word-start-query 'pass' | ignore
    for name in ['Passphrase' '1Password' 'Compass'] {
        poll $out $'digit-word-start-($name | str lowercase)' {|r| has-match $r } find --app $DUPIN --role statictext --name $name --exact --first | ignore
    }
    evidence $out digit-word-start-ranked
    let passphrase = row-y $out 'Passphrase'
    let one_password = row-y $out '1Password'
    let compass = row-y $out 'Compass'
    if not ($passphrase < $one_password) {
        error make {
            msg: $'Passphrase at y ($passphrase) did not rank above 1Password at y ($one_password) for pass'
        }
    }
    if not ($one_password < $compass) {
        error make {
            msg: $'1Password at y ($one_password) did not rank above Compass at y ($compass) for pass'
        }
    }
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out digit-word-start-close-after escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
}

def row-y [out: path, name: string]: nothing -> number {
    let reply = ad $out $'digit-word-start-rows-($name | str lowercase)' find --app $DUPIN --role statictext --name $name --exact --limit 0
    let row = $reply.data?.matches? | default [] | first
    if $row == null or $row.bounds? == null {
        error make {msg: $'No ($name) row with bounds in the panel'}
    }
    $row.bounds.y
}
