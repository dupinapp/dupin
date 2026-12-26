use driver.nu [
    DUPIN
    poll
    press
    evidence
    type-text
]
use ../e2e-state.nu is-focused-query

export def calendar-stage [out: path] {
    let found = {|r| $r.ok and $r.data?.match?.ref_id? != null }
    poll $out calendar-pinned $found find --app $DUPIN --name 'Calendar /System/Applications' --exact --first | ignore
    press $out calendar-pinned-actions cmd+k | ignore
    poll $out calendar-unpin $found find --app $DUPIN --role statictext --name 'Unpin from Recent Items' --exact --first | ignore
    evidence $out calendar-pinned-actions
    press $out calendar-pinned-back escape | ignore
    poll $out calendar-query {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --name 'Search apps' --exact --first | ignore

    type-text $out calendar-keyword 'cal ' | ignore
    poll $out calendar-review $found find --app $DUPIN --name 'Design review' --first | ignore
    poll $out calendar-provider $found find --app $DUPIN --name 'Google Meet' --first | ignore
    evidence $out calendar-events

    press $out calendar-select-review down | ignore
    press $out calendar-actions cmd+k | ignore
    let action = {|r| $r.ok and $r.data?.match? != null }
    poll $out calendar-join-action $action find --app $DUPIN --role statictext --name 'Join Meeting' --exact --first | ignore
    poll $out calendar-open-action $action find --app $DUPIN --role statictext --name 'Open in Calendar' --exact --first | ignore
    evidence $out calendar-actions

    let log = $out | path join dupin.log
    let line = 'dupin-trace: held link opened host=meet.google.com'
    let opened = held-links-opened $log $line
    press $out calendar-join return | ignore
    mut tries = 30
    while (held-links-opened $log $line) <= $opened {
        $tries -= 1
        if $tries == 0 { error make {msg: $"timed out waiting for ($line) in ($log)"} }
        sleep 1sec
    }
    sleep 2sec
    let front = ^osascript -e 'tell application "System Events" to get name of first application process whose frontmost is true' | str trim
    evidence $out calendar-joined --app $front
}

def held-links-opened [log: path, line: string]: nothing -> int {
    open --raw $log | lines | where $it == $line | length
}
