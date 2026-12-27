use driver.nu [
    summon
    DUPIN
    activate-app
    log-count
    poll
    press
    evidence
    type-text
    wait-condition
    wait-for-log
]
use ../e2e-state.nu [has-match is-focused-query]

export def extension-paste-stage [out: path] {
    let found = {|r| has-match $r }
    let log = $out | path join dupin.log
    let note = $out | path join 'Party plan.txt'
    'Bring: ' | save --force $note
    ^open -a TextEdit $note
    activate-app TextEdit
    let typed = {||
        ^osascript -e 'tell application "TextEdit" to get text of document 1' | complete | get stdout | str trim --right --char (char newline)
    }
    wait-condition 'TextEdit opening the note' { (do $typed) == 'Bring: ' }
    press $out paste-to-end cmd+a right | ignore

    summon $out paste-summon | ignore
    (poll
        $out
        paste-field
        {|r| is-focused-query $r '' }
        find --app $DUPIN --role textfield --first
    ) | ignore
    type-text $out paste-query 'emoji grinning face' | ignore
    poll $out paste-row $found find --app $DUPIN --name '😀 Grinning face' --first | ignore
    press $out paste-actions cmd+k | ignore
    type-text $out paste-filter 'paste' | ignore
    poll $out paste-action $found find --app $DUPIN --role statictext --name 'Paste' --exact --first | ignore
    evidence $out paste-chosen
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out paste-run return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    wait-condition 'the emoji reaching the note' { (do $typed) == 'Bring: 😀' }
    evidence $out paste-arrived
    sleep 1sec
    ^osascript -e 'tell application "TextEdit" to quit saving no'
}
