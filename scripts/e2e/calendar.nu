use driver.nu [
    DUPIN
    log-count
    poll
    press
    evidence
    type-text
    wait-for-log
    wait-frontmost
]

# Calendar search over the fixture events a recording shows: Design review's Google Meet call,
# which Dupin found in its notes, is tagged on the row and joined from ⌘K, and the browser opens
# the meeting though the extension only ever held a `held://` link to it.
export def calendar-stage [out: path] {
    type-text $out calendar-keyword 'cal ' | ignore
    let found = {|r| $r.ok and $r.data?.match?.ref_id? != null }
    poll $out calendar-review $found find --app $DUPIN --name 'Design review' --first | ignore
    poll $out calendar-provider $found find --app $DUPIN --name 'Google Meet' --first | ignore
    evidence $out calendar-events

    press $out calendar-select-review down | ignore
    press $out calendar-actions cmd+k | ignore
    let action = {|r| $r.ok and $r.data?.match? != null }
    poll $out calendar-join-action $action find --app $DUPIN --role statictext --name 'Join Meeting' --exact --first | ignore
    poll $out calendar-open-action $action find --app $DUPIN --role statictext --name 'Open in Calendar' --exact --first | ignore
    evidence $out calendar-actions

    # What Dupin controls: the held link it resolved names the meeting's host, which only the
    # host ever knew. The browser that then opens it, already running or not, must come to the
    # front; what Google's page shows is no part of the check.
    let log = $out | path join dupin.log
    let opened = log-count $log 'dupin-trace: held link opened host=meet.google.com'
    let browser = https-handler
    press $out calendar-join return | ignore
    wait-for-log --after $opened $log 'dupin-trace: held link opened host=meet.google.com'
    wait-frontmost $browser
    evidence $out calendar-joined --app $browser
}

# The name of the app macOS opens `https` links with.
def https-handler []: nothing -> string {
    let script = 'ObjC.import("AppKit"); const app = $.NSWorkspace.sharedWorkspace.URLForApplicationToOpenURL($.NSURL.URLWithString("https://example.com")); $.NSFileManager.defaultManager.displayNameAtPath(app.path).js.replace(/\.app$/, "")'
    let reply = ^osascript -l JavaScript -e $script | complete
    if $reply.exit_code != 0 or ($reply.stdout | str trim | is-empty) {
        error make {msg: $"could not find the app that opens https links: ($reply.stderr)"}
    }
    $reply.stdout | str trim
}
