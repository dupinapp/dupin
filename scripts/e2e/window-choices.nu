use driver.nu [
    DUPIN
    activate-app
    evidence
    log-count
    poll
    press
    summon
    type-text
    wait-condition
    wait-for-log
    wait-frontmost
]
use ../e2e-file-fixtures.nu viewer-running
use ../e2e-state.nu [has-match is-focused-query]

const VIEWER = 'DupinE2EViewer'

def shows [out: path, name: string, text: string] {
    poll $out $name {|r| has-match $r } find --app $DUPIN --name $text --first | ignore
}

def gone [out: path, name: string, text: string] {
    poll $out $name {|r| $r.ok and $r.data?.match? == null } find --app $DUPIN --name $text --first | ignore
}

def viewer-focused [out: path, name: string, title: string] {
    wait-frontmost viewer
    let focused = {|r| $r.ok and ($r.data | any {|window| $window.title == $title and $window.is_focused }) }
    poll $out $name $focused list-windows --app $VIEWER | ignore
}

def viewer-asking []: nothing -> bool {
    let script = 'tell application "System Events" to tell process "viewer" to get value of every static text of (windows whose subrole is "AXDialog")'
    let reply = ^osascript -e $script | complete
    $reply.exit_code == 0 and ($reply.stdout | str contains 'E2E Question')
}

def choose [out: path, name: string, choice: record<keyword: string, title: string, query: string, row: string, list: string, act: string>] {
    let log = $out | path join dupin.log
    let list = $'Allow ($choice.title) to ($choice.list)'
    let act = $'Allow ($choice.title) to ($choice.act)'
    summon $out $'($name)-summon' | ignore
    poll $out $'($name)-field' {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    type-text $out $'($name)-keyword' $'($choice.keyword) ' | ignore
    shows $out $'($name)-enable' $'Turn on ($choice.title)'
    press $out $'($name)-turn-on' return | ignore
    shows $out $'($name)-list-consent' $list
    evidence $out $'($name)-list-consent'
    press $out $'($name)-allow-list' return | ignore
    gone $out $'($name)-list-allowed' $list
    type-text $out $'($name)-query' $choice.query | ignore
    shows $out $'($name)-row' $choice.row
    sleep 500ms
    evidence $out $'($name)-listed'
    press $out $'($name)-choose' return | ignore
    shows $out $'($name)-act-consent' $act
    evidence $out $'($name)-act-consent'
    press $out $'($name)-allow-act' return | ignore
    gone $out $'($name)-act-allowed' $act
    shows $out $'($name)-row-again' $choice.row
    sleep 500ms
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out $'($name)-act' return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
}

def open-menu [
    out: path
    cli: record
    name: string
    query: string
    row?: string
] {
    let log = $out | path join dupin.log
    let items = if $row == null { 0 } else { 1 }
    let done = $'dupin-trace: results done query="($query)" items=($items)'
    let before = log-count $log $done
    with-env {XDG_RUNTIME_DIR: $cli.runtime, XDG_DATA_HOME: $cli.data} { ^$cli.binary open --query $'menu ($query)' --json | from json | ignore }
    wait-for-log --after $before $log $done
    if $row != null { shows $out $'($name)-row' $row }
    sleep 1sec
}

def run-command [out: path, name: string, count: path] {
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out $'($name)-run' return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    wait-condition $'($name) to run' { $count | path exists }
    if (open $count) != 1 { error make {msg: $'($name) ran (open $count) times, not once'} }
}

export def window-choices-stage [out: path, cli: record] {
    let fixtures = $out | path join fixtures
    let marked = $fixtures | path join marked.json
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out windows-close-launcher escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    ^open -n ($fixtures | path join $'($VIEWER).app') --args --windows
    viewer-focused $out windows-opened 'E2E Beta'
    activate-app Finder

    choose $out windows {
        keyword: win
        title: 'Window Switcher'
        query: 'e2e alpha'
        row: 'E2E Alpha'
        list: 'see open window titles and app names'
        act: 'bring the window you choose to the front'
    }
    viewer-focused $out windows-switched 'E2E Alpha'
    evidence $out windows-switched --app $VIEWER

    choose $out menu {
        keyword: menu
        title: 'Menu Search'
        query: 'mark done'
        row: 'Mark Done'
        list: 'see menu commands in the app you were using when Dupin opened'
        act: 'run the menu command you choose, even to quit or delete data, in the app you were using when Dupin opened'
    }
    wait-condition 'the fixture menu command' { $marked | path exists }
    viewer-focused $out menu-ran-title 'E2E Marked'
    evidence $out menu-ran --app $VIEWER
    if (open $marked) != 1 { error make {msg: $'The menu command ran (open $marked) times, not once'} }

    open-menu $out $cli menu-alternate 'mark alternate' 'Mark Alternate'
    evidence $out menu-opened
    run-command $out menu-alternate ($fixtures | path join alternate.json)

    open-menu $out $cli menu-system 'about this mac'
    evidence $out menu-without-system-commands
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out menu-system-close escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '

    open-menu $out $cli menu-ask 'ask' 'Ask'
    run-command $out menu-ask ($fixtures | path join asked.json)
    wait-condition 'the fixture dialog' { viewer-asking }
    evidence $out menu-asked --app $VIEWER
    press $out menu-ask-dismiss return | ignore
    wait-condition 'the fixture dialog closing' { not (viewer-asking) }
    if (open ($fixtures | path join asked.json)) != 1 { error make {msg: 'The dialog command ran again'} }
    if (open $marked) != 1 { error make {msg: 'Another menu command also ran Mark Done'} }

    ^osascript -e 'tell application id "org.dupin.e2e.viewer" to quit'
    wait-condition 'fixture viewer quitting' { not (viewer-running) }
}
