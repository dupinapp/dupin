export def prepare-handoff-extensions [out: path] {
    for name in [handoff-sender handoff-receiver] {
        let target = $out | path join config dupin extensions $name
        mkdir $target
        let fixture = $env.PWD | path join scripts e2e fixtures $name
        cp ($fixture | path join package.json) ($fixture | path join main.js) $target
    }
}
