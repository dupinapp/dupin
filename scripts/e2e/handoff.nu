use driver.nu [
    DUPIN
    ad
    evidence
    extension-query
    log-count
    poll
    press
    summon
    type-text
    wait-for-log
]
use ../e2e-state.nu [has-match is-focused-match is-focused-query]

const ACTION = 'Inspect in receiver'
const PROMPT = 'Send this URL from e2e-handoff-sender to e2e-handoff-receiver?'
const RECEIVED = 'Received {"url":"https://example.org/handoff?item=1"}'

def compose-handoffs [out: path, original: string] {
    let route = {
        title: $ACTION
        from_extension: 'e2e-handoff-sender'
        extension: 'e2e-handoff-receiver/inspect'
    }
    let elsewhere = $route | merge {title: 'Inspect from elsewhere', frontmost: 'com.example.absent'}
    let advanced = {
        kinds: {
            url: {
                actions: [$route $elsewhere]
            }
        }
    } | to json --raw
    write-config $out ($original | str replace '{' $"{\n  \"advanced\": ($advanced),")
}

def write-config [out: path, text: string] {
    let log = $out | path join dupin.log
    let applied = log-count $log 'dupin-trace: config applied '
    $text | save --force ($out | path join config dupin config.jsonc)
    wait-for-log --after $applied $log 'dupin-trace: config applied '
}

def shown [out: path, name: string, text: string] {
    poll $out $name {|r| has-match $r } find --app $DUPIN --name $text --first | ignore
}

def absent [out: path, name: string, text: string] {
    let reply = ad $out $name find --app $DUPIN --name $text --first
    if not $reply.ok or $reply.data?.match? != null {
        error make {msg: $'($text) should not be shown: ($reply | to json --raw)'}
    }
}

def reopen [out: path, name: string] {
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out $'($name)-close' escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    summon $out $'($name)-summon' | ignore
}

def open-actions [out: path, name: string, query: string] {
    reopen $out $name
    extension-query $out $'($name)-query' handoffsend $query
    shown $out $'($name)-row' 'Handoff sample'
    press $out $'($name)-actions' cmd+k | ignore
    shown $out $'($name)-own-action' 'Open sample'
}

def confirm-handoff [out: path, name: string, query: string] {
    open-actions $out $name $query
    type-text $out $'($name)-filter' 'inspect' | ignore
    shown $out $'($name)-offered' $ACTION
    absent $out $'($name)-elsewhere' 'Inspect from elsewhere'
    press $out $'($name)-choose' return | ignore
    shown $out $'($name)-prompt' $PROMPT
}

def send [out: path, name: string] {
    press $out $'($name)-send' down return | ignore
}

def rewrite [
    out: path
    name: string
    from: string
    to: string
] {
    let main = $out | path join config dupin extensions $name main.js
    let source = open --raw $main
    if not ($source | str contains $from) {
        error make {msg: $'($main) no longer contains ($from)'}
    }
    $source | str replace $from $to | save --force $main
}

def turn-off-receiver [out: path] {
    let found = {|r| has-match $r }
    press $out handoff-settings 'cmd+,' | ignore
    poll $out handoff-settings-window {|r| $r.ok and ($r.data | any {|w| $w.title == 'Dupin Settings' and $w.is_focused }) } list-windows --app $DUPIN | ignore
    press $out handoff-settings-find cmd+f | ignore
    poll $out handoff-settings-field {|r| is-focused-match $r } find --app $DUPIN --role textfield --name 'Search settings' --exact --first | ignore
    type-text $out handoff-settings-query 'E2E Handoff Receiver' | ignore
    shown $out handoff-settings-result 'E2E Handoff Receiver, Extensions'
    press $out handoff-settings-open return | ignore
    let selector = [
        find
        --app
        $DUPIN
        --role
        switch
        --name
        'E2E Handoff Receiver'
        --exact
        --first
    ]
    let switch = poll $out handoff-switch $found ...$selector
    let focus = ad $out handoff-switch-focus focus $switch.data.match.ref_id
    if not $focus.ok {
        error make {msg: $'Could not focus the receiver switch: ($focus | to json --raw)'}
    }
    poll $out handoff-switch-focused {|r| is-focused-match $r } ...$selector | ignore
    press $out handoff-switch-toggle space | ignore
    shown $out handoff-off 'From the extensions folder. Off.'
    evidence $out handoff-recipient-off
    press $out handoff-settings-close cmd+w | ignore
    poll $out handoff-settings-closed {|r| $r.ok and not ($r.data | any {|w| $w.title == 'Dupin Settings' }) } list-windows --app $DUPIN | ignore
}

export def handoff-stage [out: path] {
    let original = open --raw ($out | path join config dupin config.jsonc)
    compose-handoffs $out $original
    reopen $out handoff-start
    poll $out handoff-field {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore

    for package in [
        [keyword, title, result];
        [handoffsend, 'E2E Handoff Sender', 'Handoff sample']
        [handoffreceive, 'E2E Handoff Receiver', 'Receiver ready']
    ] {
        extension-query $out $'($package.keyword)-off' $package.keyword '1'
        (shown
            $out
            $'($package.keyword)-enable'
            $'Turn on ($package.title)'
        )
        press $out $'($package.keyword)-turn-on' return | ignore
        shown $out $'($package.keyword)-on' $package.result
    }

    confirm-handoff $out handoff-ungranted '1'
    send $out handoff-ungranted
    shown $out handoff-refused "E2E Handoff Receiver's action didn't run"
    evidence $out handoff-needs-grant

    reopen $out handoff-grant
    extension-query $out handoff-grant-query handoffreceive '1'
    (shown
        $out
        handoff-grant
        'Allow E2E Handoff Receiver to see the addresses of links'
    )
    evidence $out handoff-grant
    press $out handoff-allow return | ignore
    shown $out handoff-allowed 'Allowed E2E Handoff Receiver to see'

    confirm-handoff $out handoff-first '1'
    evidence $out handoff-confirm
    send $out handoff-first
    poll $out handoff-received {|r| has-match $r } find --app $DUPIN --name $RECEIVED --exact --first | ignore
    evidence $out handoff-received

    confirm-handoff $out handoff-changed '1'
    rewrite $out handoff-receiver 'Receiver ready' 'Receiver changed'
    (shown
        $out
        handoff-withdrawn
        "The handoff didn't run: an extension in it changed"
    )
    absent $out handoff-withdrawn-prompt $PROMPT
    evidence $out handoff-changed-before-confirm

    confirm-handoff $out handoff-running 'slow'
    send $out handoff-running
    rewrite $out handoff-sender 'Handoff sample' 'Edited sample'
    shown $out handoff-source-edited 'Edited sample'
    shown $out handoff-dropped "E2E Handoff Receiver's result was dropped"
    absent $out handoff-dropped-result 'Received {'
    evidence $out handoff-changed-while-running
    rewrite $out handoff-sender 'Edited sample' 'Handoff sample'
    shown $out handoff-source-restored 'Handoff sample'

    turn-off-receiver $out
    summon $out handoff-after-settings | ignore
    open-actions $out handoff-off '1'
    absent $out handoff-off-action $ACTION
    evidence $out handoff-not-offered
    press $out handoff-off-back escape | ignore
    shown $out handoff-off-results 'Handoff sample'
    write-config $out $original
}
