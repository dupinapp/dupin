export def prepare-sectioned-list-extension [out: path] {
    for name in [sectioned-list catalogue-first] {
        let target = $out | path join config dupin extensions $name
        mkdir $target
        let fixture = $env.PWD | path join scripts e2e fixtures $name
        cp ($fixture | path join package.json) $target
        cp ($fixture | path join main.js) $target
    }
}
