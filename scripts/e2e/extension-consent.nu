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

export def press-settings-button [
    out: path
    name: string
    title: string
    reveal: string
] {
    let selector = [
        find
        --app
        $DUPIN
        --role
        button
        --name
        $title
        --exact
        --first
    ]
    let button = poll $out $'($name)-button' {|r| has-match $r } ...$selector
    let focus = ad $out $'($name)-focus' focus $button.data.match.ref_id
    if not $focus.ok {
        error make {msg: $"Could not focus ($title): ($focus | to json --raw)"}
    }
    let control = poll $out $'($name)-focused' {|r| is-focused-match $r } ...$selector
    if 'offscreen' in $control.data.match.states {
        press $out $'($name)-reveal' $reveal | ignore
        let visible = {|r| (is-focused-match $r) and ('offscreen' not-in $r.data.match.states) }
        poll $out $'($name)-visible' $visible ...$selector | ignore
    }
    press $out $name space | ignore
}

def commit-fixture [source: path] {
    ^git -C $source -c user.name=Fixture -c user.email=fixture@example.org commit --quiet --allow-empty -m Fixture
}

def create-fixture-repository [source: path] {
    ^git init --quiet --initial-branch main $source
    ^git -C $source add -- package.json main.js
    commit-fixture $source
}

export def source-review-stage [out: path, cli: record] {
    let source = $out | path join source-check
    let binary = $cli.binary
    mkdir $source
    {
        name: e2e-source-check
        version: '1.0.0'
        dupin: {
            title: 'Source Check'
            keyword: sourcecheck
            main: main.js
            capabilities: {
                http: [
                    {
                        origin: 'https://lookup.example.invalid'
                        methods: [GET POST]
                    }
                ]
                storage: {quotaBytes: 1024}
            }
        }
    } | to json | save --force ($source | path join package.json)
    [
        'import { http } from "dupin";'
        'export async function search(query) {'
        '    if (query.trim() === "review") await http.fetch("https://lookup.example.invalid");'
        '    return [{ title: "Source accepted" }];'
        '}'
    ] | str join (char newline) | save --force ($source | path join main.js)
    with-env {
        GIT_CONFIG_NOSYSTEM: '1'
        GIT_CONFIG_GLOBAL: /dev/null
        XDG_CONFIG_HOME: ($out | path join config)
        XDG_DATA_HOME: $cli.data
        XDG_RUNTIME_DIR: $cli.runtime
    } {
        create-fixture-repository $source
        let first = ^$binary ext install $'file://($source)' --json | from json
        let folder = $out | path join config dupin extensions e2e-source-check
        let pin = ^$binary ext revision $folder --json | from json | get revision
        let relative = do {
            cd $folder
            ^$binary ext revision . --json | from json | get revision
        }
        if $relative != $pin {
            error make {msg: 'A relative path lost the installed source'}
        }
        let found = {|r| has-match $r }
        summon $out source-summon | ignore
        extension-query $out source-keyword sourcecheck test
        poll $out source-enable $found find --app $DUPIN --name 'Turn on Source Check' --first | ignore
        press $out source-turn-on return | ignore
        poll $out source-result $found find --app $DUPIN --name 'Source accepted' --first | ignore
        evidence $out source-enabled
        commit-fixture $source
        let next = ^$binary ext update e2e-source-check --json | from json | get packages.0
        if $first.commit == $next.commit or $first.content_hash != $next.content_hash {
            error make {msg: 'The source fixture must change commit without changing any package bytes'}
        }
        extension-query $out source-updated sourcecheck test
        poll $out source-review $found find --app $DUPIN --name 'Turn on Source Check' --first | ignore
        evidence $out source-requires-review
        press $out source-approve return | ignore
        poll $out source-confirmed $found find --app $DUPIN --name 'Source accepted' --first | ignore
        extension-query $out sharing-keyword sourcecheck review
        poll $out sharing-review $found find --app $DUPIN --name 'Review data sharing for Source Check' --first | ignore
        evidence $out sharing-review
        press $out sharing-open return | ignore
        poll $out sharing-input $found find --app $DUPIN --name 'submitted form values' --first | ignore
        poll $out sharing-saved $found find --app $DUPIN --name 'saved extension data' --first | ignore
        poll $out sharing-destination $found find --app $DUPIN --name 'GET to https://lookup.example.invalid' --first | ignore
        poll $out sharing-action $found find --app $DUPIN --name 'only when you choose an action' --first | ignore
        evidence $out sharing-settings
        press-settings-button $out build-block 'Block This Build' pagedown
        poll $out build-blocked $found find --app $DUPIN --name 'Blocked on this Mac' --first | ignore
        evidence $out build-blocked
        press-settings-button $out build-unblock 'Unblock This Build' home
        poll $out build-unblocked $found find --app $DUPIN --role button --name 'Block This Build' --exact --first | ignore
        poll $out build-off $found find --app $DUPIN --name 'From the extensions folder. Off.' --first | ignore
        evidence $out build-off
        press $out sharing-close-settings cmd+w | ignore
        poll $out sharing-closed {|r| $r.ok and not ($r.data | any {|w| $w.title == 'Dupin Settings' }) } list-windows --app $DUPIN | ignore
        ^$binary ext remove e2e-source-check --json | from json | ignore
    }
}

export def saved-data-stage [out: path, cli: record] {
    let source = $out | path join save-check
    let binary = $cli.binary
    mkdir $source
    let fixture = $env.PWD | path join scripts e2e fixtures saved-data
    cp ($fixture | path join package.json) ($fixture | path join main.js) $source
    with-env {
        GIT_CONFIG_NOSYSTEM: '1'
        GIT_CONFIG_GLOBAL: /dev/null
        XDG_CONFIG_HOME: ($out | path join config)
        XDG_DATA_HOME: $cli.data
        XDG_RUNTIME_DIR: $cli.runtime
    } {
        create-fixture-repository $source
        let first = ^$binary ext install $'file://($source)' --json | from json
        let found = {|r| has-match $r }
        let sentence = 'Data already saved is still here'
        summon $out saved-summon | ignore
        extension-query $out saved-keyword savecheck save
        poll $out saved-enable $found find --app $DUPIN --name 'Turn on Save Check' --first | ignore
        press $out saved-turn-on return | ignore
        poll $out saved-first-question $found find --app $DUPIN --name 'Allow Save Check to keep' --first | ignore
        let asked = {|r| $r.ok and ($r | to json --raw | str contains 'Allow Save Check to keep') }
        let question = poll $out saved-first-snapshot $asked snapshot --app $DUPIN
        if ($question | to json --raw | str contains 'already saved') {
            error make {msg: $"The first storage question mentioned saved data: ($question | to json --raw)"}
        }
        press $out saved-first-allow return | ignore
        poll $out saved-record $found find --app $DUPIN --name 'Record saved' --first | ignore
        commit-fixture $source
        let next = ^$binary ext update e2e-save-check --json | from json | get packages.0
        if $first.commit == $next.commit or $first.content_hash != $next.content_hash {
            error make {msg: 'The saved data fixture must change commit without changing any package bytes'}
        }
        extension-query $out saved-updated savecheck list
        poll $out saved-turn-on-again $found find --app $DUPIN --name 'Turn on Save Check' --first | ignore
        press $out saved-approve return | ignore
        poll $out saved-warned $found find --app $DUPIN --name 'Allowing lets it read data already saved' --first | ignore
        evidence $out saved-data-question
        press $out saved-open-settings cmd+return | ignore
        poll $out saved-settings $found find --app $DUPIN --name $sentence --first | ignore
        let warned = {|r| $r.ok and ($r | to json --raw | split row $sentence | length) > 2 }
        poll $out saved-settings-snapshot $warned snapshot --app $DUPIN | ignore
        evidence $out saved-data-settings
        press-settings-button $out saved-delete 'Delete Data' pagedown
        let deleted = {|r|
            let tree = $r | to json --raw
            $r.ok and ($tree | str contains 'Delete Data') and not ($tree | str contains $sentence)
        }
        poll $out saved-deleted $deleted snapshot --app $DUPIN | ignore
        press $out saved-close-settings cmd+w | ignore
        poll $out saved-closed {|r| $r.ok and not ($r.data | any {|w| $w.title == 'Dupin Settings' }) } list-windows --app $DUPIN | ignore
        summon $out saved-summon-again | ignore
        extension-query $out saved-emptied savecheck list
        poll $out saved-last-question $found find --app $DUPIN --name 'Allow Save Check to keep' --first | ignore
        let question = poll $out saved-last-snapshot $asked snapshot --app $DUPIN
        if ($question | to json --raw | str contains 'already saved') {
            error make {msg: $"The storage question still mentioned deleted data: ($question | to json --raw)"}
        }
        press $out saved-last-allow return | ignore
        poll $out saved-empty $found find --app $DUPIN --name 'No records found' --first | ignore
        evidence $out saved-data-deleted
        let log = $out | path join dupin.log
        let closed = log-count $log 'dupin-trace: panel closed '
        press $out saved-close escape | ignore
        wait-for-log --after $closed $log 'dupin-trace: panel closed '
        ^$binary ext remove e2e-save-check --json | from json | ignore
    }
}

export def extension-consent-stage [out: path] {
    let found = {|r| has-match $r }
    summon $out ports-summon | ignore
    poll $out ports-field {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    type-text $out ports-keyword 'port ' | ignore
    poll $out ports-enable $found find --app $DUPIN --name 'Turn on Ports' --first | ignore
    press $out ports-turn-on return | ignore
    poll $out ports-review $found find --app $DUPIN --name 'Review background execution for Ports' --first | ignore
    sleep 500ms
    evidence $out ports-review
    type-text $out ports-query '80' | ignore
    poll $out ports-queried {|r| is-focused-query $r '80' } find --app $DUPIN --role textfield --first | ignore
    poll $out ports-still-asking $found find --app $DUPIN --name 'Review background execution for Ports' --first | ignore
    press $out ports-open-settings return | ignore
    poll $out ports-warning $found find --app $DUPIN --name 'your full user access' --first | ignore
    poll $out ports-program $found find --app $DUPIN --name '/usr/sbin/lsof' --first | ignore
    poll $out ports-allow $found find --app $DUPIN --role button --name 'Allow Background Runs' --exact --first | ignore
    poll $out ports-deny $found find --app $DUPIN --role button --name Deny --exact --first | ignore
    sleep 500ms
    evidence $out ports-settings
    press $out ports-close-settings cmd+w | ignore
    poll $out ports-closed {|r| $r.ok and not ($r.data | any {|w| $w.title == 'Dupin Settings' }) } list-windows --app $DUPIN | ignore
    summon $out ports-reopen | ignore
    let main_search = {|r| (is-focused-query $r '') and 'Ports' not-in $r.data.match.name }
    poll $out ports-reopened $main_search find --app $DUPIN --role textfield --first | ignore
    evidence $out ports-reopened
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out ports-close-panel escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
}
