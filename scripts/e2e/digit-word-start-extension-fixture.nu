export def prepare-digit-word-start-extension [out: path, binary: path] {
    let target = $out | path join config dupin extensions digit-word-start
    mkdir $target
    let fixture = $env.PWD | path join scripts e2e fixtures digit-word-start
    cp ($fixture | path join package.json) $target
    cp ($fixture | path join main.js) $target
    let package = ^$binary ext revision $target --json | from json
    let name = $package.package
    {
        version: 1
        packages: {
            $name: {enabled: true, revision: $package.revision}
        }
    }
    | to toml
    | save --force ($out | path join config dupin extension-grants.toml)
}
