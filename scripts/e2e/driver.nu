use ../e2e-recording.nu record
use ../e2e-script-fixtures.nu [prepare-scripts cleanup-scripts]
use ../e2e-file-fixtures.nu [prepare cleanup viewer-running]
use image-extension-fixture.nu prepare-image-extension
use permission-flow-fixture.nu prepare-permission-flow-extension
use sectioned-list-extension-fixture.nu prepare-sectioned-list-extension
use extension-manager-fixture.nu prepare-extension-manager
use digit-word-start-extension-fixture.nu prepare-digit-word-start-extension
use action-helpers-extension-fixture.nu prepare-action-helpers-extension
use text-preference-extension-fixture.nu prepare-text-preference-extension
use keys.nu [hold-arguments key-script]
use handoff-extension-fixture.nu prepare-handoff-extensions
use ../e2e-state.nu [is-focused-match is-focused-query]

export const DUPIN = 'app.dupin.Dupin'
const HOTKEY = 'alt+space'

export def run-suite [
    app: path
    out: path
    suite: closure
    --record
    --recording
] {
    mkdir $out
    let out = $out | path expand
    let app = $app | path expand
    let bundle_id = ^plutil -extract CFBundleIdentifier raw -o - ($app | path join Contents Info.plist) | str trim
    if $bundle_id != $DUPIN {
        error make {msg: $"($app) is ($bundle_id), not ($DUPIN)"}
    }

    for command in [version status] {
        ad $out $command $command | to json | print
    }
    wake-system-events
    let denied = ad $out permissions permissions
    | get data
    | transpose permission grant
    | where permission in [accessibility automation screen_recording] and grant.state != granted
    if ($denied | is-not-empty) {
        error make {msg: $"not granted: ($denied.permission | str join ', ')"}
    }

    if ($out | path join script-fixtures | path exists) or ($out | path join config dupin scripts | path exists) {
        error make {msg: 'Script fixtures already exist'}
    }
    if (viewer-running) {
        error make {msg: 'Cannot establish ownership of the file-action viewer'}
    }
    if ($out | path join fixtures | path exists) {
        error make {msg: 'File-action fixtures already exist'}
    }
    try { prepare $out } catch {|failure|
        try { cleanup $out }
        error make $failure
    }

    let config = $out | path join config
    let binary = $app | path join Contents MacOS dupin
    mkdir ($config | path join dupin)
    prepare-image-extension $out
    for name in [audio reminders port window-switcher menu-search] {
        let target = $config | path join dupin extensions $name
        mkdir $target
        let example = $env.PWD | path join examples extensions $name
        cp ($example | path join package.json) ($example | path join main.ts) $target
    }
    prepare-permission-flow-extension $out
    prepare-sectioned-list-extension $out
    prepare-extension-manager $out
    prepare-digit-word-start-extension $out $binary
    prepare-action-helpers-extension $out
    prepare-handoff-extensions $out
    prepare-text-preference-extension $out
    let config_toml = [
        $'hotkey = "($HOTKEY)"'
        'backdrop = "flow"'
        'up_key = "ctrl+p"'
        'down_key = "ctrl+n"'
        'list_keys_stop_at_ends = true'
        'position = "center"'
        'rows = "auto"'
        'extensions = true'
        'calculator_currency = true'
    ] | append (
        if $recording {
            [
                'show_recent = true'
                'pinned_apps = ["/System/Applications/Calendar.app"]'
                ""
                "[calendar]"
                "enabled = true"
                ""
                "[clipboard]"
                "enabled = true"
            ]
        } else {
            []
        }
    )
    $config_toml | str join (char newline) | save --force ($config | path join dupin config.toml)
    try { prepare-scripts $out } catch {|failure|
        try { cleanup-scripts $out }
        try { cleanup $out }
        error make $failure
    }
    let log = $out | path join dupin.log
    let data = $out | path join data
    rm --recursive --force $data
    mkdir $data
    let runtime = $out | path join runtime
    mkdir $runtime
    ^chmod 700 $runtime
    if not $recording {
        let seeded = [word-count-js colour] | each {|example|
            with-env {XDG_CONFIG_HOME: $config, XDG_DATA_HOME: $data} {
                ^$binary ext install ($env.PWD | path join examples extensions $example) | complete
            }
        }
        let unseeded = $seeded | where exit_code != 0
        if ($unseeded | is-not-empty) {
            error make {
                msg: $"Could not install an example for the extensions stage: ($unseeded.0.stderr)"
            }
        }
    }
    let cache = $out | path join cache
    let rates = $cache | path join dupin calculator
    mkdir $rates
    cp ($env.PWD | path join scripts e2e fixtures eurofxref-daily.xml) ($rates | path join eurofxref-daily.xml)
    touch ($rates | path join eurofxref-daily.xml)
    let recording = if $recording {
        let home = $out | path join home
        mkdir $home
        let clipboard = $out | path join clipboard.json
        [
            {text: "Keep this copy", age: 60}
            {text: "Then this one", age: 30}
            {
                text: ("Long single line " | fill -a l -c x -w 1000000)
                age: 5
            }
        ] | to json | save --force $clipboard
        {
            DUPIN_RECORDING: '1'
            DUPIN_HEADLESS_CLIPBOARD: $clipboard
            HOME: $home
            DUPIN_HEADLESS_APPS: '/System/Applications'
        }
    } else {
        {}
    }
    let dupin = job spawn {
        with-env ({
            XDG_CONFIG_HOME: $config
            XDG_DATA_HOME: $data
            XDG_CACHE_HOME: $cache
            XDG_RUNTIME_DIR: $runtime
            DUPIN_TRACE: '1'
            DUPIN_E2E_SCRIPT_OUT: ($out | path join script-fixtures)
        } | merge $recording) {
            ^($app | path join Contents MacOS dupin) o+e> $log
        }
    }

    let failure = try {
        wait-for-log $log $'dupin-trace: hotkey ($HOTKEY) registered'
        evidence $out launched
        let run = {
            (do
                $suite
                $out
                {binary: $binary, runtime: $runtime, data: $data}
            )
        }
        if $record {
            record $out $run
        } else {
            do $run
        }
        null
    } catch {|error| $error }

    let stop_failure = try {
        job kill $dupin
        null
    } catch {|error|
        $error
    }
    let script_cleanup_failure = try {
        cleanup-scripts $out
        null
    } catch {|error|
        $error
    }
    let cleanup_failure = try {
        cleanup $out
        null
    } catch {|error|
        $error
    }
    if $failure != null { error make $failure }
    if $stop_failure != null { error make $stop_failure }
    if $script_cleanup_failure != null { error make $script_cleanup_failure }
    if $cleanup_failure != null { error make $cleanup_failure }
    if (backdrop-fell-back $log) {
        error make {msg: $"the backdrop shader failed; see ($log)"}
    }
}

def wake-system-events [] {
    ^open -gj -b com.apple.systemevents
}

def backdrop-fell-back [log: path]: nothing -> bool {
    open --raw $log | lines | any {|line| $line =~ '^dupin: backdrop (shader|pipeline)' }
}

export def wait-condition [name: string, ready: closure] {
    for _ in 1..20 {
        if (do $ready) { return }
        sleep 1sec
    }
    error make {msg: $'Timed out waiting for ($name)'}
}

export def file-proof [file: path]: nothing -> record {
    if ($file | path exists) {
        {
            exists: true
            sha256: (open --raw $file | hash sha256)
        }
    } else {
        {exists: false, sha256: null}
    }
}

export def dir-proof [dir: path]: nothing -> list<record> {
    if not ($dir | path exists) { return [] }
    glob ($dir | path join '**' '*') --no-dir
    | sort
    | each {|file| {path: ($file | path relative-to $dir), sha256: (open --raw $file | hash sha256)} }
}

export def assert-sealed [dir: path, text: string] {
    let clear = glob ($dir | path join '**' '*') --no-dir
    | where {|file| open --raw $file | into binary | bytes index-of ($text | into binary) | $in >= 0 }
    if ($clear | is-not-empty) {
        error make {msg: $'($text) is on disk in the clear: ($clear | str join ", ")'}
    }
}

export def log-count [log: path, text: string]: nothing -> int {
    open --raw $log | lines | where {|line| $line | str contains $text } | length
}

export def --wrapped ad [out: path, name: string, ...args: string]: nothing -> record {
    let result = ^agent-desktop ...$args | complete
    $result.stdout | save --force ($out | path join $'($name).json')
    $result.stderr | save --append ($out | path join agent-desktop.stderr)
    try {
        $result.stdout | from json
    } catch {
        {ok: false}
    }
}

export def summon [out: path, name: string]: nothing -> record {
    press $out $name $HOTKEY
}

export def press [out: path, name: string, ...chords: string]: nothing -> record {
    let result = ^osascript -e (key-script ...$chords) | complete
    system-events-reply $out $name {chords: $chords} $result
}

const HOLD_KEY = path self fixtures/hold-key.js

export def hold [out: path, name: string, chord: string]: nothing -> record {
    let result = ^osascript -l JavaScript $HOLD_KEY ...(hold-arguments $chord) 1.2 | complete
    system-events-reply $out $name {held: $chord} $result
}

export def click-menu-item [
    out: path
    name: string
    app: string
    menu: string
    item: string
    --if-enabled
] {
    let script = 'on run argv
        set processName to item 1 of argv
        set menuName to item 2 of argv
        set itemName to item 3 of argv
        tell application "System Events"
            tell process processName
                set targetMenu to menu bar item menuName of menu bar 1
                click targetMenu
                delay 0.2
                if exists (menu item itemName of menu 1 of targetMenu) then
                    set targetItem to menu item itemName of menu 1 of targetMenu
                    set targetEnabled to enabled of targetItem
                    if targetEnabled then
                        click targetItem
                    else
                        click targetMenu
                        if not IF_ENABLED then error "Target menu item is disabled"
                    end if
                    return targetEnabled
                else
                    click targetMenu
                    if not IF_ENABLED then error "Target menu item is disabled"
                    return false
                end if
            end tell
        end tell
    end run'
    let script = $script | str replace --all 'IF_ENABLED' ($if_enabled | into string)
    let result = ^osascript -e $script $app $menu $item | complete
    let reply = (system-events-reply
        $out
        $name
        {app: $app, menu: $menu, item: $item, if_enabled: $if_enabled}
        $result
    )
    $reply | merge {stdout: ($result.stdout | str trim)}
}

export def extension-query [
    out: path
    name: string
    keyword: string
    argument: string
] {
    let field = [
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ]
    poll $out $'($name)-focus' {|r| is-focused-match $r } ...$field | ignore
    press $out $'($name)-clear' cmd+a backspace backspace | ignore
    poll $out $'($name)-empty' {|r| is-focused-query $r '' } ...$field | ignore
    type-text $out $name $'($keyword) ($argument)' | ignore
    (poll
        $out
        $'($name)-argument'
        {|r| is-focused-query $r $argument }
        ...$field
    ) | ignore
}

export def type-text [out: path, name: string, text: string]: nothing -> record {
    let result = (
        ^osascript -e 'on run argv
            tell application "System Events"
                repeat with typedKey in characters of (item 1 of argv)
                    keystroke (typedKey as text)
                    delay 0.12
                end repeat
            end tell
        end run' $text
        | complete
    )
    system-events-reply $out $name {text: $text} $result
}

def system-events-reply [
    out: path
    name: string
    sent: record
    result: record
]: nothing -> record {
    let reply = {
        ok: ($result.exit_code == 0)
        ...$sent
        stderr: $result.stderr
    }
    $reply | to json | save --force ($out | path join $'($name).json')
    if not $reply.ok {
        error make {msg: $'System Events could not send ($name): ($result.stderr)'}
    }
    $reply
}

export def --wrapped poll [
    out: path
    name: string
    done: closure
    --tries: int = 10
    ...args: string
] {
    mut reply = {ok: false}
    for _ in (attempts $tries) {
        $reply = ad $out $name ...$args
        if (do $done $reply) { return $reply }
        sleep 1sec
    }
    error make {msg: $"timed out waiting for ($name): ($reply | to json --raw)"}
}

export def wait-for-log [
    log: path
    line: string
    --tries: int = 30
    --after: int = 0
] {
    for _ in (attempts $tries) {
        if ($log | path exists) and ((log-count $log $line) > $after) { return }
        sleep 1sec
    }
    error make {msg: $"timed out waiting for ($line) in ($log)"}
}

export def mentions [reply: record, name: string]: nothing -> bool {
    $reply.data? | to json --raw | str contains $'"($name)"'
}

export def evidence [out: path, name: string, --app: string = $DUPIN] {
    ad $out $'($name)-snapshot' snapshot --app $app | ignore
    let shot = ^screencapture -x ($out | path join $'($name).png') | complete
    if $shot.exit_code != 0 {
        error make {msg: $"screencapture failed for ($name): ($shot.stderr)"}
    }
}

export def wait-frontmost [app: string, --tries: int = 20] {
    let script = 'tell application "System Events" to get name of first application process whose frontmost is true'
    mut front = ''
    for _ in (attempts $tries) {
        let reply = (^osascript -e $script | complete)
        $front = ($reply.stdout | str trim)
        if (
            $reply.exit_code == 0
            and ($front | str lowercase) == ($app | str lowercase)
        ) { return }
        sleep 500ms
    }
    error make {msg: $"timed out waiting for ($app) to be frontmost; ($front) is"}
}

export def wait-focused-window [out: path, name: string, app: string] {
    let focused = {|r| $r.ok and (
        $r.data | any {|window| $window.visible and $window.is_focused }
    ) }
    poll $out $name $focused list-windows --app $app | ignore
}

export def activate-app [app: string] {
    let reply = (^open -a $app | complete)
    if $reply.exit_code != 0 {
        error make {msg: $'Could not activate ($app): ($reply.stderr)'}
    }
    wait-frontmost $app
}

export def wait-full-screen [app: string, expected: bool, --tries: int = 20] {
    let script = 'tell application "System Events"
        set targetWindow to value of attribute "AXFocusedWindow" of process "APP"
        get value of attribute "AXFullScreen" of targetWindow
    end tell'
    let script = $script | str replace APP $app
    let expected = $expected | into string
    mut actual = ''
    for _ in (attempts $tries) {
        let reply = (^osascript -e $script | complete)
        $actual = $reply.stdout | str trim | str downcase
        if $reply.exit_code == 0 and $actual == $expected { return }
        sleep 500ms
    }
    error make {
        msg: $"timed out waiting for ($app) full-screen state to be ($expected); it is ($actual)"
    }
}

def attempts [tries: int]: nothing -> range {
    if $tries < 1 { error make {msg: '--tries must be at least 1'} }
    1..$tries
}
