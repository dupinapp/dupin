export def prepare-action-helpers-extension [out: path] {
    let target = $out | path join config dupin extensions action-helpers
    mkdir $target
    let fixture = $env.PWD | path join scripts e2e fixtures action-helpers
    cp ($fixture | path join package.json) $target
    cp ($fixture | path join main.js) $target
}
