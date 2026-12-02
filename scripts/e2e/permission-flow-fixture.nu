export def prepare-permission-flow-extension [out: path] {
    let target = $out | path join config dupin extensions e2e-permission-flow
    mkdir $target
    let fixture = $env.PWD | path join scripts e2e fixtures permission-flow
    cp ($fixture | path join package.json) $target
    cp ($fixture | path join main.js) $target
}
