use driver.nu [
    DUPIN
    evidence
    poll
    press
    summon
    type-text
]
use ../e2e-state.nu [has-match is-focused-query]

export def source-review-stage [out: path, cli: record] {
    let source = $out | path join source-check
    let binary = $cli.binary
    mkdir $source
    {
        name: e2e-source-check
        version: '1.0.0'
        dupin: {title: 'Source Check', keyword: sourcecheck, main: main.js}
    } | to json | save --force ($source | path join package.json)
    'export function search() { return [{ title: "Source accepted" }]; }' | save --force ($source | path join main.js)
    with-env {
        GIT_CONFIG_NOSYSTEM: '1'
        GIT_CONFIG_GLOBAL: /dev/null
        XDG_CONFIG_HOME: ($out | path join config)
        XDG_DATA_HOME: $cli.data
        XDG_RUNTIME_DIR: $cli.runtime
    } {
        ^git init --quiet --initial-branch main $source
        ^git -C $source add -- package.json main.js
        let commit = {|| ^git -C $source -c user.name=Fixture -c user.email=fixture@example.org commit --quiet --allow-empty -m Fixture }
        do $commit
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
        poll $out source-field {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
        type-text $out source-keyword 'sourcecheck test' | ignore
        poll $out source-enable $found find --app $DUPIN --name 'Turn on Source Check' --first | ignore
        press $out source-turn-on return | ignore
        poll $out source-result $found find --app $DUPIN --name 'Source accepted' --first | ignore
        evidence $out source-enabled
        press $out source-clear cmd+a backspace | ignore
        do $commit
        let next = ^$binary ext update e2e-source-check --json | from json | get packages.0
        if $first.commit == $next.commit or $first.content_hash != $next.content_hash {
            error make {msg: 'The source fixture must change commit without changing any package bytes'}
        }
        type-text $out source-updated 'sourcecheck test' | ignore
        poll $out source-review $found find --app $DUPIN --name 'Turn on Source Check' --first | ignore
        evidence $out source-requires-review
        press $out source-approve return | ignore
        poll $out source-confirmed $found find --app $DUPIN --name 'Source accepted' --first | ignore
        press $out source-close cmd+a backspace escape | ignore
        ^$binary ext remove e2e-source-check --json | from json | ignore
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
    press $out ports-open-settings return | ignore
    poll $out ports-warning $found find --app $DUPIN --name 'your full user access' --first | ignore
    poll $out ports-program $found find --app $DUPIN --name '/usr/sbin/lsof' --first | ignore
    poll $out ports-allow $found find --app $DUPIN --role button --name 'Allow Background Runs' --exact --first | ignore
    poll $out ports-deny $found find --app $DUPIN --role button --name Deny --exact --first | ignore
    sleep 500ms
    evidence $out ports-settings
    press $out ports-close-settings cmd+w | ignore
    poll $out ports-closed {|r| $r.ok and not ($r.data | any {|w| $w.title == 'Dupin Settings' }) } list-windows --app $DUPIN | ignore
}
