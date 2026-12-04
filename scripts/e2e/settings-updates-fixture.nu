export def prepare-settings-updates [
    out: path
    binary: path
    config: path
    data: path
    runtime: path
] {
    let source = $out | path join settings-updates-source
    let fixture = $env.PWD | path join scripts e2e fixtures settings-updates
    mkdir $source
    cp ($fixture | path join package.json) $source
    cp ($fixture | path join main.js) $source
    let installed = with-env {
        XDG_CONFIG_HOME: $config
        XDG_DATA_HOME: $data
        XDG_RUNTIME_DIR: $runtime
    } {
        ^$binary ext install $source --json | complete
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
}
