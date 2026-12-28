use driver.nu [
    DUPIN
    poll
    press
    evidence
    log-count
    summon
    type-text
    wait-for-log
]
use ../e2e-file-fixtures.nu documents
use ../e2e-state.nu [has-match is-focused-match is-focused-query]

export def recent-folders-stage [out: path] {
    let log = $out | path join dupin.log
    let field = [
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ]
    let row = [
        find
        --app
        $DUPIN
        --name
        documents
        --first
    ]
    let folder = documents $out

    poll $out recent-folders-focused {|r| is-focused-match $r } ...$field | ignore
    press $out recent-folders-clear cmd+a backspace | ignore
    poll $out recent-folders-empty {|r| is-focused-query $r '' } ...$field | ignore
    type-text $out recent-folders-path $'($folder | path dirname)/doc' | ignore
    poll $out recent-folders-browsed {|r| has-match $r } ...$row | ignore
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out recent-folders-open return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '

    summon $out recent-folders-summon | ignore
    poll $out recent-folders-ready {|r| is-focused-query $r '' } ...$field | ignore
    type-text $out recent-folders-keyword 'folders doc' | ignore
    poll $out recent-folders-query {|r| is-focused-query $r doc } ...$field | ignore
    poll $out recent-folders-row {|r| has-match $r } ...$row | ignore
    evidence $out recent-folders
    press $out recent-folders-leave cmd+a backspace backspace | ignore
    poll $out recent-folders-left {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --name 'Search apps' --exact --first | ignore
}
