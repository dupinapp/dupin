export def prepare-settings-updates [
    out: path
    binary: path
    config: path
    data: path
    runtime: path
] {
    let remote = $out | path join settings-updates.git
    let source = $out | path join settings-updates-source
    let fixture = $env.PWD | path join scripts e2e fixtures settings-updates
    ^git init --bare --initial-branch=main $remote | ignore
    ^git clone $remote $source | ignore
    cp ($fixture | path join package.json) $source
    cp ($fixture | path join main.js) $source
    ^git -C $source config user.name 'Dupin E2E'
    ^git -C $source config user.email e2e@dupin.test
    ^git -C $source config commit.gpgsign false
    ^git -C $source add package.json main.js
    ^git -C $source commit -m 'Add the Settings updates fixture' | ignore
    ^git -C $source push --set-upstream origin main | ignore
    let installed = with-env {
        XDG_CONFIG_HOME: $config
        XDG_DATA_HOME: $data
        XDG_RUNTIME_DIR: $runtime
    } {
        ^$binary ext install $'file://($remote)' --json | complete
    }
    if $installed.exit_code != 0 {
        error make {
            msg: $'Could not install the Settings updates fixture: ($installed.stderr)'
        }
    }
    let manifest = $source | path join package.json
    let next = open --raw $manifest | str replace '"version": "0.1.0"' '"version": "0.2.0"'
    if $next == (open --raw $manifest) {
        error make {msg: 'Could not prepare a newer Settings updates fixture'}
    }
    $next | save --force $manifest
    ^git -C $source add package.json
    ^git -C $source commit -m 'Prepare a newer Settings updates fixture' | ignore
    ^git -C $source push | ignore
}
