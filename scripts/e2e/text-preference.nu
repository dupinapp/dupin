use driver.nu [
    DUPIN
    ad
    evidence
    extension-query
    poll
    press
    summon
    type-text
    wait-condition
]
use ../e2e-state.nu [has-match is-focused-match]

export def text-preference-stage [out: path, cli: record] {
    let found = {|r| has-match $r }
    let row = [
        find
        --app
        $DUPIN
        --role
        statictext
        --exact
        --first
        --name
    ]

    summon $out text-preference-summon | ignore
    extension-query $out text-preference-off e2etext one
    poll $out text-preference-enable $found find --app $DUPIN --name 'Turn on E2E Text Preference' --first | ignore
    press $out text-preference-turn-on return | ignore
    poll $out text-preference-default $found ...$row 'Project: not set' | ignore
    evidence $out text-preference-default

    open-field $out text-preference-set
    type-text $out text-preference-type 'Apollo 11' | ignore
    poll $out text-preference-unsaved $found find --app $DUPIN --name 'Press Return to save. Never enter secrets.' --first | ignore
    if (saved $cli) != null {
        error make {msg: 'The text preference was stored before Return'}
    }
    press $out text-preference-save return | ignore
    wait-condition 'the text preference to save' {
        (saved $cli) == {e2e-text-preference: {project: 'Apollo 11'}}
    }
    poll $out text-preference-saved-hint $found find --app $DUPIN --name 'Plain text shared with this extension. Never enter secrets.' --first | ignore
    evidence $out text-preference-saved
    close-settings $out text-preference-saved-close

    summon $out text-preference-search-summon | ignore
    extension-query $out text-preference-search e2etext two
    poll $out text-preference-shown $found ...$row 'Project: Apollo 11' | ignore
    evidence $out text-preference-shown

    open-field $out text-preference-clear
    press $out text-preference-erase cmd+a backspace return | ignore
    wait-condition 'the cleared text preference to leave the configuration' {
        (saved $cli) == null and not (open --raw ($out | path join config dupin config.jsonc) | str contains extension_preferences)
    }
    evidence $out text-preference-cleared
    close-settings $out text-preference-cleared-close
}

def saved [cli: record] {
    with-env {XDG_RUNTIME_DIR: $cli.runtime, XDG_DATA_HOME: $cli.data} {
        ^$cli.binary config get --json | from json | get --optional extension_preferences
    }
}

def open-field [out: path, name: string] {
    press $out $'($name)-settings' cmd+, | ignore
    let page = poll $out $'($name)-page' {|r| has-match $r } find --app $DUPIN --role group --name Extensions --exact --first
    ad $out $'($name)-page-open' click $page.data.match.ref_id | ignore
    focus-field $out $'($name)-search' 'Search extensions'
    press $out $'($name)-search-clear' cmd+a backspace | ignore
    type-text $out $'($name)-search-type' 'e2e text' | ignore
    focus-field $out $'($name)-field' Project
}

def focus-field [out: path, name: string, label: string] {
    let selector = [
        find
        --app
        $DUPIN
        --role
        textfield
        --name
        $label
        --exact
        --first
    ]
    let field = poll $out $name {|r| has-match $r } ...$selector
    let focus = ad $out $'($name)-focus' focus $field.data.match.ref_id
    if not $focus.ok {
        error make {msg: $"Could not focus ($label): ($focus | to json --raw)"}
    }
    poll $out $'($name)-focused' {|r| is-focused-match $r } ...$selector | ignore
}

def close-settings [out: path, name: string] {
    press $out $name cmd+w | ignore
    let closed = {|r| $r.ok and not ($r.data | any {|w| $w.title == 'Dupin Settings' }) }
    poll $out $'($name)d' $closed list-windows --app $DUPIN | ignore
}
