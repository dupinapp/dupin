export def prepare-image-extension [out: path] {
    let target = $out | path join config dupin extensions e2e-image-output
    mkdir $target
    let fixture = $env.PWD | path join scripts e2e fixtures image-output
    cp ($fixture | path join package.json) $target
    cp ($fixture | path join main.js) $target
}

# The Reminders example, installed as a user would from the repository.
export def prepare-reminders-extension [out: path] {
    let target = $out | path join config dupin extensions reminders
    mkdir $target
    let example = $env.PWD | path join examples extensions reminders
    cp ($example | path join package.json) $target
    cp ($example | path join main.ts) $target
}
