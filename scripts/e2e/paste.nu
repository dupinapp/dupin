use driver.nu [
    summon
    DUPIN
    activate-app
    log-count
    mentions
    poll
    press
    evidence
    type-text
    wait-condition
    wait-focused-window
    wait-for-log
]
use ../e2e-state.nu [has-match is-focused-query]

export def extension-paste-stage [out: path] {
    if (textedit-running) {
        error make {
            msg: 'TextEdit is already running, and this stage would close its documents'
        }
    }
    let note = $out | path join 'Party plan.txt'
    'Bring: ' | save --force $note
    ^open -a TextEdit $note
    let failure = try {
        paste-emoji $out
        null
    } catch {|error| $error }
    ^pkill -x TextEdit | complete | ignore
    if $failure != null { error make $failure }
    wait-condition 'TextEdit quitting' { not (textedit-running) }
}

def textedit-running []: nothing -> bool {
    (^pgrep -x TextEdit | complete).exit_code == 0
}

def paste-emoji [out: path] {
    let found = {|r| has-match $r }
    let log = $out | path join dupin.log
    activate-app TextEdit
    wait-focused-window $out paste-note-focused TextEdit
    wait-note 'Bring: '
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
    let only_paste = {|r| $r.ok and (mentions $r 'Paste') and not (mentions $r 'Copy') }
    poll $out paste-action $only_paste snapshot --app $DUPIN | ignore
    evidence $out paste-chosen
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out paste-run return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    wait-note 'Bring: 😀'
    evidence $out paste-arrived
    sleep 1sec
}

def wait-note [expected: string] {
    mut reply = {}
    for _ in 1..20 {
        $reply = ^osascript -e 'tell application "System Events" to get value of text area 1 of scroll area 1 of window 1 of process "TextEdit"' | complete
        if $reply.exit_code == 0 and ($reply.stdout | str trim --right --char (char newline)) == $expected { return }
        sleep 500ms
    }
    error make {
        msg: $"expected the note to read ($expected | to json); saw ($reply | to json --raw)"
    }
}
