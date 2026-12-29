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
const TEXT_ACTION = 'Quote in receiver'
const PARTIES = 'from e2e-handoff-sender to e2e-handoff-receiver?'
const URL = 'https://example.org/handoff?item=1'
const RECEIVED = 'Received {"url":"https://example.org/handoff?item=1"}'
const SHOWN_TEXT = 'alpha⟨U+000A⟩beta⟨U+202E⟩gamma⟨U+200B⟩⟨U+00A0⟩⟨U+0020⟩'
const RECEIVED_TEXT = 'Received text alpha%0Abeta%E2%80%AEgamma%E2%80%8B%C2%A0%20'

def compose-handoffs [out: path, original: string] {
    let route = {
        title: $ACTION
        from_extension: 'e2e-handoff-sender'
        extension: 'e2e-handoff-receiver/inspect'
    }
    let quote = $route | merge {title: $TEXT_ACTION, extension: 'e2e-handoff-receiver/quote'}
    let advanced = {
        kinds: {
            url: {
                actions: [$route]
            }
            text: {
                actions: [
                    $quote
                    ($quote | merge {from_extension: 'bundled:emoji'})
                ]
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

def exactly [out: path, name: string, text: string] {
    poll $out $name {|r| has-match $r } find --app $DUPIN --name $text --exact --first | ignore
}

def open-actions [
    out: path
    name: string
    query: string
    row: string
    own: string
] {
    extension-query $out $'($name)-query' handoffsend $query
    shown $out $'($name)-row' $row
    press $out $'($name)-actions' cmd+k | ignore
    shown $out $'($name)-own-action' $own
}

def question [
    out: path
    name: string
    kind: string
    value: string
] {
    shown $out $'($name)-prompt' $'Send this ($kind) ($PARTIES)'
    exactly $out $'($name)-value' $value
    poll $out $'($name)-button' {|r| has-match $r } find --app $DUPIN --role button --name 'Send' --exact --first | ignore
}

def confirm-url [out: path, name: string, query: string] {
    open-actions $out $name $query 'Handoff sample' 'Open sample'
    type-text $out $'($name)-filter' 'inspect' | ignore
    shown $out $'($name)-offered' $ACTION
    press $out $'($name)-choose' return | ignore
    question $out $name URL $'https://example.org/handoff?item=($query)'
}

def choose-text [out: path, name: string, query: string] {
    open-actions $out $name $query 'Handoff text' 'Copy text'
    type-text $out $'($name)-filter' 'quote' | ignore
    shown $out $'($name)-offered' $TEXT_ACTION
    press $out $'($name)-choose' return | ignore
}

def send [out: path, name: string] {
    press $out $'($name)-send' down return | ignore
}

def allow [out: path, name: string, what: string] {
    extension-query $out $'($name)-query' handoffreceive '1'
    (shown
        $out
        $'($name)-request'
        $'Allow E2E Handoff Receiver to see the ($what)'
    )
    press $out $'($name)-allow' return | ignore
    (shown
        $out
        $'($name)-allowed'
        $'Allowed E2E Handoff Receiver to see the ($what)'
    )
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
    let base = $out | path join config dupin extension-grants.toml
    let declared = open --raw $base
    compose-handoffs $out $original
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out handoff-start-close escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    summon $out handoff-start-summon | ignore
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

    confirm-url $out handoff-ungranted '1'
    send $out handoff-ungranted
    shown $out handoff-refused "E2E Handoff Receiver's action didn't run"
    evidence $out handoff-needs-grant

    allow $out handoff-grant-url 'addresses of links'
    evidence $out handoff-grant

    confirm-url $out handoff-first '1'
    evidence $out handoff-confirm
    send $out handoff-first
    exactly $out handoff-received $RECEIVED
    evidence $out handoff-received

    choose-text $out handoff-text-ungranted 'text'
    question $out handoff-text-ungranted text $SHOWN_TEXT
    send $out handoff-text-ungranted
    (shown
        $out
        handoff-text-refused
        "E2E Handoff Receiver's action didn't run"
    )
    evidence $out handoff-text-refused

    confirm-url $out handoff-after-refusal '1'
    send $out handoff-after-refusal
    exactly $out handoff-received-after-refusal $RECEIVED
    evidence $out handoff-received-after-refusal

    allow $out handoff-grant-text 'text of text results'
    choose-text $out handoff-text 'text'
    question $out handoff-text text $SHOWN_TEXT
    evidence $out handoff-text-confirm
    send $out handoff-text
    exactly $out handoff-text-received $RECEIVED_TEXT
    evidence $out handoff-text-received

    extension-query $out handoff-emoji-query emoji 'rocket'
    shown $out handoff-emoji-row "\u{1f9d1}\u{200d}\u{1f680} Astronaut"
    press $out handoff-emoji-actions cmd+k | ignore
    type-text $out handoff-emoji-filter 'quote' | ignore
    shown $out handoff-emoji-offered $TEXT_ACTION
    press $out handoff-emoji-choose return | ignore
    (shown
        $out
        handoff-emoji-prompt
        'Send this text from bundled:emoji to e2e-handoff-receiver?'
    )
    exactly $out handoff-emoji-value "\u{1f9d1}⟨U+200D⟩\u{1f680}"
    evidence $out handoff-bundled-confirm
    send $out handoff-emoji
    (exactly
        $out
        handoff-emoji-received
        'Received text %F0%9F%A7%91%E2%80%8D%F0%9F%9A%80'
    )
    evidence $out handoff-bundled-received

    choose-text $out handoff-long 'long'
    (exactly
        $out
        handoff-long-note
        'Cut here: 106 more characters are sent but not shown. The end is:'
    )
    shown $out handoff-long-end 'QQTAIL'
    absent $out handoff-long-middle 'QQMIDDLE'
    evidence $out handoff-long-confirm
    press $out handoff-long-back escape escape | ignore
    shown $out handoff-long-results 'Handoff text'

    confirm-url $out handoff-push 'push'
    send $out handoff-push
    (shown
        $out
        handoff-push-refused
        'after a handoff it can only show a message'
    )
    absent $out handoff-pushed 'Pushed by the receiver'
    shown $out handoff-push-source 'Handoff sample'
    evidence $out handoff-push-refused

    confirm-url $out handoff-disk '1'
    $"($declared)\n[packages.e2e-handoff-sender]\nenabled = false\n" | save --force $base
    send $out handoff-disk
    (shown
        $out
        handoff-disk-refused
        "The handoff didn't run: an extension in it changed"
    )
    absent $out handoff-disk-dropped 'was dropped'
    evidence $out handoff-source-off-on-disk
    $declared | save --force $base
    extension-query $out handoff-disk-restore handoffreceive '1'
    shown $out handoff-disk-restored 'Receiver ready'

    confirm-url $out handoff-recovered '1'
    send $out handoff-recovered
    exactly $out handoff-recovered-received $RECEIVED

    confirm-url $out handoff-changed '1'
    rewrite $out handoff-receiver 'Receiver ready' 'Receiver changed'
    (shown
        $out
        handoff-withdrawn
        "The handoff didn't run: an extension in it changed"
    )
    absent $out handoff-withdrawn-prompt 'Send this URL'
    evidence $out handoff-changed-before-confirm

    confirm-url $out handoff-running 'slow'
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
    open-actions $out handoff-off '1' 'Handoff sample' 'Open sample'
    absent $out handoff-off-action $ACTION
    evidence $out handoff-not-offered
    press $out handoff-off-back escape | ignore
    shown $out handoff-off-results 'Handoff sample'
    write-config $out $original
}
