export def prepare-extension-manager [out: path] {
    let target = $out | path join config dupin extensions extension-manager
    mkdir $target
    let example = $env.PWD | path join examples extensions extension-manager
    cp ($example | path join package.json) $target
    cp ($example | path join main.ts) $target
}
