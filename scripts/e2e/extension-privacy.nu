use driver.nu [
    DUPIN
    evidence
    log-count
    poll
    press
    summon
    type-text
    wait-for-log
]
use ../e2e-state.nu [has-match is-focused-query]

export def extension-privacy-stage [out: path, cli: record] {
    let source = $out | path join folder-check
    let config = $out | path join config
    let binary = $cli.binary
    mkdir $source
    'ordinary file' | save --force ($config | path join sample.txt)
    {
        name: e2e-folder-check
        version: '1.0.0'
        dupin: {
            title: 'Folder Check'
            keyword: foldercheck
            main: main.js
            capabilities: {
                files: {
                    parent: {
                        kind: directory
                        access: [list]
                        path: $config
                    }
                }
            }
        }
    } | to json | save --force ($source | path join package.json)
    [
        'import { files } from "dupin";'
        'export async function search() {'
        '    const names = (await files.list("parent")).map(entry => entry.name);'
        '    if (!names.includes("sample.txt") || names.includes("dupin")) throw new Error("Unexpected listing");'
        '    return [{ title: "sample.txt is visible", subtitle: "Dupin settings and extensions are hidden" }];'
        '}'
    ] | str join (char newline) | save --force ($source | path join main.js)
    with-env {XDG_CONFIG_HOME: $config, XDG_DATA_HOME: $cli.data, XDG_RUNTIME_DIR: $cli.runtime} {
        ^$binary ext install $source --json | from json | ignore
        let found = {|r| has-match $r }
        summon $out folder-summon | ignore
        poll $out folder-field {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
        type-text $out folder-query 'foldercheck list' | ignore
        poll $out folder-enable $found find --app $DUPIN --name 'Turn on Folder Check' --first | ignore
        press $out folder-turn-on return | ignore
        poll $out folder-request $found find --app $DUPIN --name 'Allow Folder Check to list' --first | ignore
        evidence $out folder-request
        press $out folder-allow return | ignore
        poll $out folder-result $found find --app $DUPIN --name 'sample.txt is visible' --first | ignore
        evidence $out folder-private
        let log = $out | path join dupin.log
        let closed = log-count $log 'dupin-trace: panel closed '
        press $out folder-close escape | ignore
        wait-for-log --after $closed $log 'dupin-trace: panel closed '
        ^$binary ext remove e2e-folder-check --json | from json | ignore
    }
}
