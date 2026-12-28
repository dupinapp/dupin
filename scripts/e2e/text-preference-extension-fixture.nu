export def prepare-text-preference-extension [out: path] {
    let target = $out | path join config dupin extensions e2e-text-preference
    mkdir $target
    let fixture = $env.PWD | path join scripts e2e fixtures text-preference
    cp ($fixture | path join package.json) $target
    cp ($fixture | path join main.js) $target
}
