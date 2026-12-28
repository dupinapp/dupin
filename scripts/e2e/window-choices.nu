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

export def window-choices-stage [out: path] {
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
        act: 'bring a listed window to the front'
    }
    viewer-focused $out windows-switched 'E2E Alpha'
    evidence $out windows-switched --app $VIEWER

    choose $out menu {
        keyword: menu
        title: 'Menu Search'
        query: 'mark done'
        row: 'Mark Done'
        list: 'see menu commands in the frontmost app'
        act: 'run a listed menu command in the frontmost app'
    }
    wait-condition 'the fixture menu command' { $marked | path exists }
    viewer-focused $out menu-ran-title 'E2E Marked'
    evidence $out menu-ran --app $VIEWER
    if (open $marked) != 1 { error make {msg: $'The menu command ran (open $marked) times, not once'} }

    ^osascript -e 'tell application id "org.dupin.e2e.viewer" to quit'
    wait-condition 'fixture viewer quitting' { not (viewer-running) }
}
