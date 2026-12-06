use driver.nu [
    DUPIN
    ad
    evidence
    poll
    press
    summon
    type-text
    wait-condition
]
use ../e2e-state.nu [has-match is-focused-match]

const KEYCHAIN_SERVICE = 'app.dupin.Dupin.sync'

export def sync-stage [out: path, binary: path] {
    let folder = mktemp --directory
    let first = $'e2e-(random uuid)'
    let second = $'e2e-(random uuid)'
    let failure = try {
        sync-checks $out $binary $folder $first $second
        null
    } catch {|error|
        try { evidence $out sync-failure }
        $error
    }
    let cleanup_failure = try {
        sync-cleanup $binary
        null
    } catch {|error| $error }
    rm --recursive --force $folder
    if $failure != null { error make $failure }
    if $cleanup_failure != null { error make $cleanup_failure }
}

def sync-checks [
    out: path
    binary: path
    folder: path
    first: string
    second: string
] {
    let off = sync-call $binary '' status
    if $off.exit_code != 0 or $off.body.on != false {
        error make {msg: $'sync must start off: ($off | to json --raw)'}
    }

    (expect-refusal
        (sync-call $binary $second rotate --passphrase-stdin)
        'sync is off'
        'Rotate while sync is off'
    )
    (expect-refusal
        (sync-call $binary '' rotate --folder $folder)
        'invalid arguments'
        'Rotate with --folder'
    )

    close-settings-if-open $out
    open-sync-page $out sync-off 'Turn On Sync'
    search-settings $out sync-off-turn-on 'turn on sync'
    (poll
        $out
        sync-off-turn-on-result
        {|r| has-match $r }
        find
        --app
        $DUPIN
        --name
        'Turn On Sync, Sync'
        --exact
        --first
    ) | ignore
    search-settings $out sync-off-rotate 'rotate vault'
    expect-absent $out sync-off-rotate-absent 'Rotate Vault Key, Sync'
    (expect-absent
        $out
        sync-off-rotate-passphrase-absent
        'Rotate with your own passphrase, Sync'
    )
    expect-absent $out sync-off-rotate-button-absent 'Rotate Vault Key'
    evidence $out sync-off-no-rotate
    press $out sync-off-close cmd+w | ignore

    let on = sync-call $binary $first on --folder $folder --passphrase-stdin
    if $on.exit_code != 0 or $on.body.on != true or $on.body.epoch != 1 {
        error make {msg: $'sync on failed: ($on | to json --raw)'}
    }
    let vault = $on.body.vault
    if (header-of $folder).epoch != 1 or (header-of $folder).vault != $vault {
        error make {msg: 'the folder must hold the vault header at epoch 1'}
    }

    open-sync-page $out sync-on 'Rotate Vault Key'
    (poll
        $out
        sync-on-rotate-passphrase-button
        {|r| has-match $r }
        find
        --app
        $DUPIN
        --role
        button
        --name
        'Rotate With Passphrase…'
        --exact
        --first
    ) | ignore
    absent-now $out sync-on-no-enter-new 'Enter New Passphrase…'
    search-settings $out sync-on-rotate 'rotate vault'
    (poll
        $out
        sync-on-rotate-result
        {|r| has-match $r }
        find
        --app
        $DUPIN
        --name
        'Rotate Vault Key, Sync'
        --exact
        --first
    ) | ignore
    evidence $out sync-on-rotate-found
    press $out sync-on-rotate-reveal return | ignore
    (poll
        $out
        sync-on-rotate-revealed
        {|r| has-match $r }
        find
        --app
        $DUPIN
        --role
        button
        --name
        'Rotate Vault Key'
        --exact
        --first
    ) | ignore
    press $out sync-on-close cmd+w | ignore

    (expect-refusal
        (sync-call $binary 'short' rotate --passphrase-stdin)
        'use at least 12 characters'
        'Rotate with a short passphrase'
    )
    (expect-refusal
        (sync-call $binary '' rotate --passphrase-stdin)
        'use at least 12 characters'
        'Rotate with an empty passphrase'
    )
    if (header-of $folder).epoch != 1 or (sync-call $binary '' status).body.epoch != 1 {
        error make {msg: 'A refused rotation changed the vault'}
    }

    let rotated = sync-call $binary $second rotate --passphrase-stdin
    if $rotated.exit_code != 0 or $rotated.body.on != true or $rotated.body.epoch != 2 {
        error make {msg: $'rotate failed: ($rotated | to json --raw)'}
    }
    if 'passphrase' in ($rotated.body | columns) {
        error make {msg: 'Rotate echoed a passphrase the user chose'}
    }
    if $rotated.body.vault != $vault or $rotated.body.needs_new_passphrase != false {
        error make {
            msg: $'rotate changed the vault or flagged this Mac: ($rotated | to json --raw)'
        }
    }
    let header = header-of $folder
    if $header.epoch != 2 or $header.vault != $vault {
        error make {
            msg: $'the folder must hold the vault header at epoch 2: ($header | to json --raw)'
        }
    }
    wait-condition 'the Mac to finish moving to the new key' {
        let status = (sync-call $binary '' status).body
        $status.epoch == 2 and $status.moving_to_new_key == false
    }
    let status = (sync-call $binary '' status).body
    $status | to json | save --force ($out | path join sync-status-rotated.json)
    if $status.needs_new_passphrase != false or ($status.last?.every_device_at_epoch? == null) {
        error make {
            msg: 'status must carry needs_new_passphrase and last.every_device_at_epoch'
        }
    }

    open-sync-page $out sync-rotated 'Rotate Vault Key'
    let button = poll $out sync-rotated-button {|r| has-match $r } find --app $DUPIN --role button --name 'Rotate Vault Key' --exact --first
    ad $out sync-rotated-focus focus $button.data.match.ref_id | ignore
    poll $out sync-rotated-focused {|r| is-focused-match $r } find --app $DUPIN --role button --name 'Rotate Vault Key' --exact --first | ignore
    press $out sync-rotated-press return | ignore
    poll $out sync-rotated-confirm {|r| has-match $r } find --app $DUPIN --surface alert --role button --name 'Rotate Key' --exact --first | ignore
    poll $out sync-rotated-cancel-button {|r| has-match $r } find --app $DUPIN --surface alert --role button --name Cancel --exact --first | ignore
    evidence $out sync-rotated-confirm-shown
    press $out sync-rotated-cancel return | ignore
    poll $out sync-rotated-confirm-gone {|r| not (has-match $r) } find --app $DUPIN --surface alert --role button --name 'Rotate Key' --exact --first | ignore
    sleep 2sec
    if (header-of $folder).epoch != 2 or (sync-call $binary '' status).body.epoch != 2 {
        error make {
            msg: 'Return on the confirmation must cancel: Cancel is the default button'
        }
    }
    (absent-now
        $out
        sync-rotated-cancelled-no-passphrase
        "I've Written It Down"
    )
    evidence $out sync-rotated-cancelled
    ad $out sync-rotated-refocus focus $button.data.match.ref_id | ignore
    poll $out sync-rotated-refocused {|r| is-focused-match $r } find --app $DUPIN --role button --name 'Rotate Vault Key' --exact --first | ignore
    press $out sync-rotated-press-again return | ignore
    let proceed = poll $out sync-rotated-confirm-again {|r| has-match $r } find --app $DUPIN --surface alert --role button --name 'Rotate Key' --exact --first
    ad $out sync-rotated-proceed-focus focus $proceed.data.match.ref_id | ignore
    poll $out sync-rotated-proceed-focused {|r| is-focused-match $r } find --app $DUPIN --surface alert --role button --name 'Rotate Key' --exact --first | ignore
    press $out sync-rotated-proceed space | ignore
    let written = poll $out sync-rotated-passphrase {|r| has-match $r } find --app $DUPIN --role button --name "I've Written It Down" --exact --first
    evidence $out sync-rotated-passphrase-shown
    wait-condition 'the Settings rotation to reach the vault' {
        (header-of $folder).epoch == 3 and (sync-call $binary '' status).body.epoch == 3
    }
    ad $out sync-rotated-written-focus focus $written.data.match.ref_id | ignore
    press $out sync-rotated-written return | ignore
    poll $out sync-rotated-passphrase-gone {|r| not (has-match $r) } find --app $DUPIN --role button --name "I've Written It Down" --exact --first | ignore
    press $out sync-rotated-close cmd+w | ignore

    let after = (sync-call $binary '' status).body
    if $after.vault != $vault or (header-of $folder).vault != $vault {
        error make {msg: 'rotating must keep the vault ID'}
    }
}

def --wrapped sync-call [binary: path, input: string, ...args: string]: nothing -> record {
    let result = $input | ^$binary sync ...$args --json | complete
    let body = try {
        $result.stdout | from json
    } catch {
        null
    }
    {
        exit_code: $result.exit_code
        body: $body
        stdout: $result.stdout
        stderr: $result.stderr
    }
}

def expect-refusal [call: record, text: string, what: string] {
    let said = $'($call.stdout)($call.stderr)'
    if $call.exit_code != 1 or not ($said | str contains $text) {
        error make {
            msg: $'($what) must be refused with "($text)": ($call | to json --raw)'
        }
    }
}

def header-of [folder: path]: nothing -> record {
    open --raw ($folder | path join vault.dupin)
    | into binary
    | skip 5
    | decode utf-8
    | from json
}

def close-settings-if-open [out: path] {
    let windows = ad $out sync-windows list-windows --app $DUPIN
    if $windows.ok and ($windows.data | any {|w| $w.title == 'Dupin Settings' }) {
        press $out sync-close-open-settings cmd+w | ignore
    }
}

def open-sync-page [out: path, name: string, expected: string] {
    summon $out $'($name)-summon' | ignore
    poll $out $'($name)-field' {|r| is-focused-match $r } find --app $DUPIN --role textfield --first | ignore
    press $out $'($name)-settings' 'cmd+,' | ignore
    let sidebar = poll $out $'($name)-sidebar' {|r| has-match $r } find --app $DUPIN --name Sync --exact --first
    ad $out $'($name)-open-sync' click $sidebar.data.match.ref_id | ignore
    poll $out $'($name)-page' {|r| has-match $r } find --app $DUPIN --role button --name $expected --exact --first | ignore
}

def search-settings [out: path, name: string, query: string] {
    press $out $'($name)-find' cmd+f | ignore
    let field = ad $out $'($name)-field' find --app $DUPIN --role textfield --name 'Search settings' --exact --first
    if ($field.data?.match?.value? | default '' | is-empty) {
        poll $out $'($name)-find-focused' {|r| is-focused-match $r } find --app $DUPIN --role textfield --name 'Search settings' --exact --first | ignore
    } else {
        sleep 1sec
    }
    press $out $'($name)-select-all' cmd+a | ignore
    type-text $out $'($name)-query' $query | ignore
    poll $out $'($name)-query-applied' {|r| has-match $r } find --app $DUPIN --role textfield --name 'Search settings' --exact --value $query --first | ignore
}

def expect-absent [out: path, name: string, label: string] {
    sleep 2sec
    absent-now $out $name $label
}

def absent-now [out: path, name: string, label: string] {
    let reply = ad $out $name find --app $DUPIN --name $label --exact --first
    if (has-match $reply) {
        error make {msg: $'($label) must not be shown here'}
    }
}

def sync-cleanup [binary: path] {
    let status = (sync-call $binary '' status).body
    if $status.on != true { return }
    let vault = $status.vault
    let epoch = $status.epoch
    let off = sync-call $binary '' off
    if $off.exit_code != 0 { error make {msg: $'sync off failed: ($off | to json --raw)'} }
    wait-condition 'sync to turn off' {
        let current = (sync-call $binary '' status).body
        $current.on == false and ($current.leaving? | default false) == false
    }
    for number in 1..$epoch {
        ^security delete-generic-password -s $KEYCHAIN_SERVICE -a $'vault-($vault)-($number).local' | complete | ignore
    }
}
