export def prepare-digit-word-start-extension [out: path] {
    let target = $out | path join config dupin extensions digit-word-start
    mkdir $target
    let fixture = $env.PWD | path join scripts e2e fixtures digit-word-start
    cp ($fixture | path join package.json) $target
    cp ($fixture | path join main.js) $target
}
