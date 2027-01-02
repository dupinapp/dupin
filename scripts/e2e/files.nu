use driver.nu [
    summon
    DUPIN
    ad
    log-count
    mentions
    poll
    press
    evidence
    type-text
    wait-condition
    wait-for-log
]
use ../e2e-file-fixtures.nu [alternate-viewer documents trashed viewer-running]
use ../e2e-state.nu [has-match is-focused-query]

export def finder-tags-stage [out: path] {
    let log = $out | path join dupin.log
    let config = $out | path join config dupin config.jsonc
    let original = open --raw $config
    let file = documents $out | path join open-me.dupine2e
    let folder = documents $out | path join tag-folder
    let link = documents $out | path join tag-link
    let kept = "Dupine2eKept\n4"
    let lowercase = "dupine2eadded\n2"
    let decomposed = "Accente\u{301}\n2"
    let composed = "Accent\u{e9}"
    try {
        mkdir $folder
        ^ln -s $file $link
        let applied = log-count $log 'dupin-trace: config applied '
        $original
        | str replace '{' '{"advanced":{"kinds":{"finder_tags":["Dupine2eAdded","Purple","Accent\u00e9"]}},'
        | save --force $config
        wait-for-log --after $applied $log 'dupin-trace: config applied '

        run-tag-action $out finder-tags-first Add Dupine2eAdded Added
        (wait-for-tags
            'the first tag on an untagged file'
            $file
            ["Dupine2eAdded\n0"]
        )

        write-tags $file [$kept $lowercase]
        run-tag-action $out finder-tags-spelling Add Dupine2eAdded Added
        run-tag-action $out finder-tags-standard Add Purple Purple
        (wait-for-tags
            'Purple in its colour beside an unchanged spelling'
            $file
            [$kept $lowercase "Purple\n3"]
        )
        wait-for-label 'the old label following the last colour' $file 3
        (run-tag-action
            $out
            finder-tags-other-spelling
            Remove
            Dupine2eAdded
            Added
        )
        (wait-for-tags
            'removal of another spelling'
            $file
            [$kept "Purple\n3"]
        )
        run-tag-action $out finder-tags-remove Remove Purple Purple
        wait-for-tags 'removal keeping the tag colour' $file [$kept]
        wait-for-label 'the old label after removal' $file 4

        ^xattr -d com.apple.metadata:_kMDItemUserTags $file
        ^xattr -wx com.apple.FinderInfo (finder-info '0005') $file
        run-tag-action $out finder-tags-label-only Add Purple Purple
        (wait-for-tags
            'a tag kept from the old label alone'
            $file
            ["Green\n2" "Purple\n3"]
        )
        wait-condition 'only the label bits of the Finder information changing' {
            (read-attribute $file com.apple.FinderInfo) == (finder-info '0007' | decode hex)
        }

        write-tags $file ["Dup\u{131}ne2eAdded\n2" "DUPINE2EADDED\n0"]
        (run-tag-action
            $out
            finder-tags-dotless
            Remove
            Dupine2eAdded
            Added
        )
        (wait-for-tags
            'removal leaving the dotless spelling'
            $file
            ["Dup\u{131}ne2eAdded\n2"]
        )

        write-tags $file [$decomposed]
        run-tag-action $out finder-tags-accent Remove $composed Accent
        wait-for-tags 'removal of a decomposed name' $file []
        wait-for-label 'the old label cleared' $file 0

        browse-actions $out finder-tags-folder $folder
        (choose-tag-action
            $out
            finder-tags-folder
            Add
            Dupine2eAdded
            Added
        )
        wait-for-tags 'a tag on a folder' $folder ["Dupine2eAdded\n0"]

        browse-actions $out finder-tags-link $link
        type-text $out finder-tags-link-filter 'Add Added' | ignore
        (poll
            $out
            finder-tags-link-query
            {|r| is-focused-query $r 'Add Added' }
            find
            --app
            $DUPIN
            --role
            textfield
            --first
        ) | ignore
        evidence $out finder-tags-link
        let listed = ad $out finder-tags-link-actions snapshot --app $DUPIN
        if not $listed.ok or ($listed.data | to json --raw | str contains 'Finder tag “') {
            error make {msg: 'A symbolic link was offered a Finder tag action'}
        }
        let closed = log-count $log 'dupin-trace: panel closed '
        press $out finder-tags-link-leave escape | ignore
        press $out finder-tags-link-clear cmd+a backspace | ignore
        press $out finder-tags-link-close escape | ignore
        wait-for-log --after $closed $log 'dupin-trace: panel closed '

        write-tags $file [$kept]
        ^chmod 400 $file
        run-tag-action $out finder-tags-refused Add Purple Purple
        (poll
            $out
            finder-tags-notice
            {|r| $r.ok and ($r.data | to json --raw | str contains 'change the Finder tags of') }
            snapshot
            --app
            $DUPIN
        ) | ignore
        evidence $out finder-tags-notice
        if (read-tags $file) != [$kept] { error make {msg: 'A refused edit changed the tags'} }
        let closed = log-count $log 'dupin-trace: panel closed '
        press $out finder-tags-close escape | ignore
        wait-for-log --after $closed $log 'dupin-trace: panel closed '

        let restored = log-count $log 'dupin-trace: config applied '
        $original | save --force $config
        wait-for-log --after $restored $log 'dupin-trace: config applied '
        restore-tag-fixtures $file $folder $link
    } catch {|failure|
        try { evidence $out finder-tags-failure }
        try { cp $log ($out | path join finder-tags-failure.log) }
        try {
            $original | save --force $config
        }
        try { restore-tag-fixtures $file $folder $link }
        error make $failure
    }
}

def restore-tag-fixtures [file: path, folder: path, link: path] {
    ^chmod 644 $file
    ^xattr -c $file
    rm $link
    rm --recursive $folder
}

def run-tag-action [
    out: path
    name: string
    verb: string
    tag: string
    hint: string
] {
    file-search $out open-me {|r| has-match $r }
    choose-tag-action $out $name $verb $tag $hint
}

def choose-tag-action [
    out: path
    name: string
    verb: string
    tag: string
    hint: string
] {
    let title = $'($verb) Finder tag “($tag)”'
    type-text $out $'($name)-filter' $'($verb) ($hint)' | ignore
    (poll
        $out
        $'($name)-selected'
        {|r| (has-match $r) and $r.data.match.name == $'($title) ↩' }
        find
        --app
        $DUPIN
        --role
        button
        --name
        '↩'
        --first
    ) | ignore
    evidence $out $name
    let closed = log-count ($out | path join dupin.log) 'dupin-trace: panel closed '
    press $out $'($name)-run' return | ignore
    wait-for-log --after $closed ($out | path join dupin.log) 'dupin-trace: panel closed '
}

def browse-actions [out: path, name: string, target: path] {
    let log = $out | path join dupin.log
    browse-row $out $name $target
    let right = log-count $log 'dupin-trace: key Right '
    press $out $'($name)-actions' right | ignore
    wait-for-log --after $right $log 'dupin-trace: key Right '
    (poll
        $out
        $'($name)-screen'
        {|r| has-match $r }
        find
        --app
        $DUPIN
        --name
        'Filter actions'
        --exact
        --first
    ) | ignore
}

def finder-info [flags: string]: nothing -> string {
    let type_and_creator = '4470327444703263'
    $type_and_creator + $flags + ('' | fill --width 44 --character '0')
}

def write-tags [file: path, entries: list<string>] {
    let plist = $entries | to json | ^plutil -convert binary1 -o - - | encode hex
    ^xattr -wx com.apple.metadata:_kMDItemUserTags $plist $file
}

def read-attribute [file: path, attribute: string]: nothing -> any {
    let stored = ^xattr -px $attribute $file | complete
    if $stored.exit_code != 0 { return null }
    $stored.stdout | str replace --all --regex '\s' '' | decode hex
}

def read-tags [file: path]: nothing -> list<string> {
    let stored = read-attribute $file com.apple.metadata:_kMDItemUserTags
    if $stored == null { return [] }
    $stored | ^plutil -convert json -o - - | from json
}

def read-label [file: path]: nothing -> int {
    let info = read-attribute $file com.apple.FinderInfo
    if $info == null { return 0 }
    (($info | bytes at 9..9 | into int) // 2) mod 8
}

def wait-for-tags [name: string, file: path, expected: list<string>] {
    wait-condition $name { (read-tags $file) == $expected }
}

def wait-for-label [name: string, file: path, expected: int] {
    wait-condition $name { (read-label $file) == $expected }
}

export def preferred-apps-stage [out: path] {
    let log = $out | path join dupin.log
    let config = $out | path join config dupin config.jsonc
    let original = open --raw $config
    let file = documents $out | path join open-me.dupine2e
    let package = documents $out | path join bundle-me.rtfd
    let preferred = alternate-viewer $out | path dirname | path join opened.json
    let default = $out | path join fixtures opened.json
    let alternate = {dupine2e: org.dupin.e2e.alternate}
    try {
        mkdir $package
        '{\rtf1\ansi Dupin disposable fixture}' | save ($package | path join TXT.rtf)
        rm --force $default
        file-find $out open-me {|r| has-match $r }
        open-row $out preferred-apps-default
        expect-delivery preferred-apps-default $file $default $preferred

        configure $log $config $original {
            preferred_apps: {dupine2e: org.dupin.e2e.missing}
        }
        file-find $out open-me {|r| has-match $r }
        (wait-for-notice
            $out
            preferred-apps-missing
            'org.dupin.e2e.missing'
        )
        open-row $out preferred-apps-fallback
        (expect-delivery
            preferred-apps-fallback
            $file
            $default
            $preferred
        )

        configure $log $config $original {preferred_apps: $alternate}
        file-find $out open-me {|r| has-match $r }
        open-row $out preferred-apps-open
        expect-delivery preferred-apps-open $file $preferred $default

        write-configuration $config $original {
            preferred_apps: ($alternate | insert MD org.dupin.e2e.viewer)
        }
        file-find $out open-me {|r| has-match $r }
        (wait-for-notice
            $out
            preferred-apps-refused
            'a lowercase file extension without a dot'
        )
        open-row $out preferred-apps-kept
        expect-delivery preferred-apps-kept $file $preferred $default

        configure $log $config $original {
            preferred_apps: $alternate
            bindings: {
                'ctrl+alt+o': {
                    target: dupin
                    command: $'file:($file)'
                }
            }
        }
        press $out preferred-apps-shortcut ctrl+alt+o | ignore
        (expect-delivery
            preferred-apps-shortcut
            $file
            $preferred
            $default
        )

        configure $log $config $original {
            preferred_apps: {rtfd: org.dupin.e2e.alternate}
        }
        browse-row $out preferred-apps-package $package
        open-row $out preferred-apps-package
        (expect-delivery
            preferred-apps-package
            $package
            $preferred
            $default
        )

        let restored = log-count $log 'dupin-trace: config applied '
        $original | save --force $config
        wait-for-log --after $restored $log 'dupin-trace: config applied '
        rm --recursive $package
    } catch {|failure|
        try { evidence $out preferred-apps-failure }
        try { cp $log ($out | path join preferred-apps-failure.log) }
        try {
            $original | save --force $config
        }
        try { rm --recursive $package }
        error make $failure
    }
}

def write-configuration [config: path, original: string, added: record] {
    let entries = $added | to json --raw | str substring 1..-2
    $original | str replace '{' $'{($entries),' | save --force $config
}

def configure [
    log: path
    config: path
    original: string
    added: record
] {
    let applied = log-count $log 'dupin-trace: config applied '
    write-configuration $config $original $added
    wait-for-log --after $applied $log 'dupin-trace: config applied '
}

def wait-for-notice [out: path, name: string, text: string] {
    (poll
        $out
        $'($name)-notice'
        {|r| $r.ok and ($r.data | to json --raw | str contains $text) }
        snapshot
        --app
        $DUPIN
    ) | ignore
}

def open-row [out: path, name: string] {
    evidence $out $'($name)-row'
    press $out $name return | ignore
}

def expect-delivery [
    name: string
    target: path
    expected: path
    other: path
] {
    wait-condition $'($name) delivering the exact path' {
        (
            ($expected | path exists)
            and (open $expected | each {|opened| $opened | str trim --right --char '/' }) == [$target]
        )
    }
    if ($other | path exists) { error make {msg: $'($name) opened the file in both fixture apps'} }
    for app in [org.dupin.e2e.viewer org.dupin.e2e.alternate] {
        ^osascript -e $'if application id "($app)" is running then tell application id "($app)" to quit'
    }
    wait-condition 'fixture viewers quitting' {
        (^pgrep -f 'DupinE2E[A-Za-z]*.app/Contents/MacOS/viewer' | complete).exit_code == 1
    }
    rm $expected
}

def browse-row [out: path, name: string, target: path] {
    summon $out $'($name)-summon' | ignore
    (poll
        $out
        $'($name)-panel'
        {|r| is-focused-query $r '' }
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ) | ignore
    type-text $out $'($name)-path' $target | ignore
    (poll
        $out
        $'($name)-listed'
        {|r| has-match $r }
        find
        --app
        $DUPIN
        --name
        ($target | path basename)
        --first
    ) | ignore
}

export def file-actions-stage [out: path] {
    let found = {|r| has-match $r }
    let log = $out | path join dupin.log
    let root = $out | path join fixtures
    let open_path = documents $out | path join open-me.dupine2e
    let trash_path = documents $out | path join trash-me.dupine2e
    try {
        select-files $out $found
        refuse-line-break-path $out $found
        file-search $out open-me $found
        let loading = log-count $log 'dupin-trace: action-screen applications loading'
        let ready = log-count $log 'dupin-trace: action-screen applications ready'
        click-file-action $out file-actions-choose 'Open with…'
        wait-for-log --after $loading $log 'dupin-trace: action-screen applications loading'
        wait-for-log --after $ready $log 'dupin-trace: action-screen applications ready'
        let viewer = (poll
            $out
            file-actions-viewer
            $found
            find
            --app
            $DUPIN
            --name
            'DupinE2EViewer Default'
            --exact
            --first
        )
        evidence $out file-actions-chooser
        ad $out file-actions-open click $viewer.data.match.ref_id | ignore
        let marker = $root | path join opened.json
        wait-condition 'fixture application opening the exact path' {
            ($marker | path exists) and (open $marker) == [$open_path]
        }
        evidence $out file-actions-opened
        ^osascript -e 'tell application id "org.dupin.e2e.viewer" to quit'
        wait-condition 'fixture viewer quitting' { not (viewer-running) }

        file-search $out trash-me $found
        let confirm = log-count $log 'dupin-trace: action-screen confirm'
        open-trash-confirmation $out file-actions-trash-review
        wait-for-log --after $confirm $log 'dupin-trace: action-screen confirm'
        (poll
            $out
            file-actions-trash-question
            $found
            find
            --app
            $DUPIN
            --name
            'Move “trash-me.dupine2e” to the Trash?'
            --exact
            --first
        ) | ignore
        (poll
            $out
            file-actions-trash-path
            $found
            find
            --app
            $DUPIN
            --name
            $trash_path
            --exact
            --first
        ) | ignore
        evidence $out file-actions-trash-confirm
        let list = log-count $log 'dupin-trace: action-screen list'
        press $out file-actions-trash-cancel return | ignore
        wait-for-log --after $list $log 'dupin-trace: action-screen list'
        let confirm = log-count $log 'dupin-trace: action-screen confirm'
        open-trash-confirmation $out file-actions-trash-review-again
        wait-for-log --after $confirm $log 'dupin-trace: action-screen confirm'
        if not ($trash_path | path exists) { error make {msg: 'Enter on Cancel removed the fixture'} }
        evidence $out file-actions-trash-cancelled
        press $out file-actions-trash-select down | ignore
        press $out file-actions-trash-confirm return | ignore
        wait-condition 'fixture moving to the Trash' {
            not ($trash_path | path exists) and (trashed $out | length) == 1
        }
        let moved = trashed $out | first
        if (open --raw $moved | hash sha256) != (open --raw ($root | path join trash.sha256)) {
            error make {msg: 'The Trash item is not the owned fixture'}
        }
        cp $moved ($root | path join moved-trash-me.dupine2e)
        let row_name = file-row-name $out trash-me
        (poll
            $out
            file-actions-row-removed
            {|r| $r.ok and not (mentions $r $row_name) }
            snapshot
            --app
            $DUPIN
        ) | ignore
        (poll
            $out
            file-actions-trash-notice
            $found
            find
            --app
            $DUPIN
            --name
            'Moved “trash-me.dupine2e” to the Trash'
            --exact
            --first
        ) | ignore
        evidence $out file-actions-trash-finished
        press $out file-actions-close escape | ignore
    } catch {|failure|
        try { evidence $out file-actions-failure }
        try { cp $log ($out | path join file-actions-failure.log) }
        error make $failure
    }
}

def select-files [out: path, found: closure] {
    let log = $out | path join dupin.log
    let files = [trash-me open-me] | each {|name| documents $out | path join $'($name).dupine2e' }
    file-search $out trash-me $found
    press $out file-selection-first escape cmd+b | ignore
    poll $out file-selection-one $found find --app $DUPIN --name '1 selected' --exact --first | ignore
    press $out file-selection-next-query cmd+a | ignore
    type-text $out file-selection-next-type open-me.dupine2e | ignore
    (poll
        $out
        file-selection-next-row
        $found
        find
        --app
        $DUPIN
        --name
        (file-row-name $out open-me)
        --exact
        --first
    ) | ignore
    press $out file-selection-second cmd+b | ignore
    poll $out file-selection-two $found find --app $DUPIN --name '2 selected' --exact --first | ignore
    poll $out file-selection-order $found find --app $DUPIN --name '✓ 2 of 2' --first | ignore
    evidence $out file-selection
    press $out file-selection-actions cmd+k | ignore
    type-text $out file-selection-filter 'Copy selected paths' | ignore
    (poll
        $out
        file-selection-paths
        $found
        find
        --app
        $DUPIN
        --name
        'Copy selected paths (2)'
        --first
    ) | ignore
    evidence $out file-selection-actions
    let closed = log-count $log 'dupin-trace: panel closed '
    'Dupin E2E clipboard baseline' | ^pbcopy
    press $out file-selection-copy return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    wait-condition 'the copied paths' { (^pbpaste) != 'Dupin E2E clipboard baseline' }
    let copied = ^pbpaste | lines
    if $copied != $files {
        error make {
            msg: $'Expected the paths ($files | to json --raw), but the clipboard holds ($copied | to json --raw)'
        }
    }
}

def refuse-line-break-path [out: path, found: closure] {
    let log = $out | path join dupin.log
    let folder = mktemp --directory
    'plain' | save ($folder | path join a-plain.txt)
    'broken' | save ($folder | path join "b-broken\nname.txt")
    summon $out line-break-summon | ignore
    poll $out line-break-panel {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    type-text $out line-break-folder $'($folder)/' | ignore
    poll $out line-break-listed $found find --app $DUPIN --name a-plain.txt --first | ignore
    press $out line-break-first cmd+b | ignore
    poll $out line-break-one $found find --app $DUPIN --name '1 selected' --exact --first | ignore
    press $out line-break-second down cmd+b | ignore
    poll $out line-break-two $found find --app $DUPIN --name '2 selected' --exact --first | ignore
    let baseline = 'Dupin E2E clipboard baseline'
    $baseline | ^pbcopy
    press $out line-break-actions cmd+k | ignore
    type-text $out line-break-filter 'selected paths' | ignore
    poll $out line-break-paths $found find --app $DUPIN --name 'Copy selected paths (2)' --first | ignore
    press $out line-break-copy-paths return | ignore
    poll $out line-break-refused $found find --app $DUPIN --name 'A file name has a line break' --first | ignore
    poll $out line-break-kept $found find --app $DUPIN --name '2 selected' --exact --first | ignore
    if (^pbpaste) != $baseline { error make {msg: 'A refused path copy changed the clipboard'} }
    evidence $out line-break-refused
    press $out line-break-files-actions cmd+k | ignore
    type-text $out line-break-files-filter 'selected files' | ignore
    poll $out line-break-files $found find --app $DUPIN --name 'Copy selected files (2)' --first | ignore
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out line-break-copy-files return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    rm --recursive $folder
}

def open-trash-confirmation [out: path, name: string] {
    mut selected = ''
    for step in 0..<20 {
        let previous = $selected
        let row = (poll
            $out
            $'($name)-selection-($step)'
            {|r| (has-match $r) and $r.data.match.name != $previous }
            find --app $DUPIN --role button --name '↩' --first
        )
        $selected = $row.data.match.name
        if $selected == 'Move to Trash ↩' {
            press $out $name return | ignore
            return
        }
        press $out $'($name)-down-($step)' down | ignore
    }
    error make {msg: 'Could not select Move to Trash'}
}

def click-file-action [out: path, name: string, title: string] {
    let action = find-file-action $out $'($name)-button' $title
    let clicked = ad $out $name click $action.data.match.ref_id
    if not $clicked.ok { error make {msg: $'Could not activate ($title)'} }
}

def find-file-action [out: path, name: string, title: string]: nothing -> record {
    (poll
        $out
        $name
        {|r|
            let label = $r.data?.match?.name? | default '' | str replace --regex '\s*↩$' '' | str trim
            $r.ok and $r.data?.match?.ref_id? != null and $label == $title
        }
        find --app $DUPIN --role button --name $title --first
    )
}

def file-row-name [out: path, name: string]: nothing -> string {
    $'($name).dupine2e (file-parent $out)'
}

def file-parent [out: path]: nothing -> string {
    let parent = documents $out
    let parent = if ($parent | str starts-with $env.HOME) {
        $parent | str replace $env.HOME '~'
    } else {
        $parent
    }
    $parent
}

def file-find [out: path, query: string, found: closure] {
    let file = $'($query).dupine2e'
    let log = $out | path join dupin.log
    (poll
        $out
        $'file-actions-($query)-apps'
        {|r| $r.ok and not (mentions $r 'System Settings') }
        list-apps
    ) | ignore
    summon $out $'file-actions-($query)-summon' | ignore
    (poll
        $out
        $'file-actions-($query)-panel'
        {|r| is-focused-query $r '' }
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ) | ignore
    press $out $'file-actions-($query)-space' space | ignore
    (poll
        $out
        $'file-actions-($query)-mode'
        {|r| is-focused-query $r '' }
        find
        --app
        $DUPIN
        --role
        textfield
        --name
        'Search files'
        --exact
        --first
    ) | ignore
    type-text $out $'file-actions-($query)-type' $file | ignore
    (poll
        $out
        $'file-actions-($query)-query'
        {|r| is-focused-query $r $file }
        find
        --app
        $DUPIN
        --role
        textfield
        --name
        'Search files'
        --exact
        --first
    ) | ignore
    (poll
        $out
        $'file-actions-($query)-row'
        $found
        find
        --app
        $DUPIN
        --name
        (file-row-name $out $query)
        --exact
        --first
    ) | ignore
}

def file-search [out: path, query: string, found: closure] {
    file-find $out $query $found
    let file = $'($query).dupine2e'
    let log = $out | path join dupin.log
    let right = log-count $log 'dupin-trace: key Right '
    press $out $'file-actions-($query)-actions' right | ignore
    wait-for-log --after $right $log 'dupin-trace: key Right '
    (poll
        $out
        $'file-actions-($query)-context-title'
        $found
        find
        --app
        $DUPIN
        --name
        $file
        --exact
        --first
    ) | ignore
    (poll
        $out
        $'file-actions-($query)-filter'
        $found
        find
        --app
        $DUPIN
        --name
        'Filter actions'
        --exact
        --first
    ) | ignore
}
