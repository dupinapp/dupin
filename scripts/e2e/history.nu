use driver.nu [
    DUPIN
    poll
    press
    evidence
    log-count
    mentions
    summon
    type-text
    wait-condition
    wait-for-log
    wait-frontmost
]
use ../e2e-state.nu [has-match is-focused-match is-focused-query]

const PAUSED = 'History paused until hidden. Search providers still receive your queries.'
const CALCULATOR = '/System/Applications/Calculator.app'

export def pause-history-stage [out: path] {
    let log = $out | path join dupin.log
    let field = [
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ]

    poll $out history-focused {|r| is-focused-match $r } ...$field | ignore
    press $out history-clear cmd+a backspace | ignore
    poll $out history-empty {|r| is-focused-query $r '' } ...$field | ignore
    type-text $out history-pause-type 'pause history' | ignore
    poll $out history-pause-row {|r| has-match $r } find --app $DUPIN --name 'Pause Search History' --first | ignore
    press $out history-pause return | ignore
    poll $out history-paused {|r| has-match $r } find --app $DUPIN --name $PAUSED --first | ignore
    poll $out history-paused-field {|r| is-focused-query $r '' } ...$field | ignore
    type-text $out history-private-type textedit | ignore
    poll $out history-private-query {|r| is-focused-query $r textedit } ...$field | ignore
    poll $out history-private-row {|r| has-match $r } find --app $DUPIN --name 'TextEdit /System/Applications' --exact --first | ignore
    press $out history-snapshot cmd+shift+s | ignore
    poll $out history-snapshot-refused {|r| has-match $r } find --app $DUPIN --name 'This search cannot be saved as a snapshot.' --first | ignore
    sleep 1sec
    evidence $out history-paused
    if (log-count $log textedit) != 0 {
        error make {msg: 'The log contains a query typed while history was paused'}
    }
    close-panel $out history-hide

    summon $out history-resummon | ignore
    poll $out history-resumed {|r| is-focused-query $r '' } ...$field | ignore
    poll $out history-notice-gone {|r| $r.ok and not (mentions $r $PAUSED) } snapshot --app $DUPIN | ignore
    press $out history-recall up | ignore
    poll $out history-recalled {|r| is-focused-query $r calculator } ...$field | ignore
    evidence $out history-recalled
    press $out history-reset cmd+a backspace | ignore
    poll $out history-restored {|r| is-focused-query $r '' } ...$field | ignore
}

export def forget-usage-stage [out: path] {
    let log = $out | path join dupin.log
    let config = $out | path join config dupin config.jsonc
    let original = open --raw $config

    close-panel $out usage-hide
    let applied = log-count $log 'dupin-trace: config applied '
    $original
    | str replace --regex '("position": "[^"]*")' $'$1, "history_excluded_apps": ["($CALCULATOR)"]'
    | save --force $config
    if (open --raw $config | from json).history_excluded_apps? != [$CALCULATOR] {
        error make {msg: 'The app was not excluded in the config'}
    }
    wait-for-log --after $applied $log 'dupin-trace: config applied '
    open-calculator $out usage-excluded
    find-forget $out usage-excluded 'No matching actions'
    evidence $out history-excluded
    press $out usage-excluded-back escape | ignore
    poll $out usage-excluded-query {|r| is-focused-query $r calculator } find --app $DUPIN --role textfield --first | ignore
    close-panel $out usage-excluded-hide

    let applied = log-count $log 'dupin-trace: config applied '
    $original | save --force $config
    wait-for-log --after $applied $log 'dupin-trace: config applied '
    open-calculator $out usage-learned
    find-forget $out usage-learned 'Forget Usage on This Mac'
    evidence $out history-forget
    press $out usage-forget return | ignore
    poll $out usage-forgotten {|r| has-match $r } find --app $DUPIN --name 'Cleared local usage for this app' --first | ignore
    evidence $out history-forgotten
    find-forget $out usage-gone 'No matching actions'
    press $out usage-back escape | ignore
    poll $out usage-query {|r| is-focused-query $r calculator } find --app $DUPIN --role textfield --first | ignore
    press $out usage-reset cmd+a backspace | ignore
    poll $out usage-restored {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
}

def close-panel [out: path, name: string] {
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out $name escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
}

def open-calculator [out: path, name: string] {
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    summon $out $'($name)-summon' | ignore
    search-calculator $out $'($name)-open'
    press $out $'($name)-return' return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    wait-frontmost Calculator
    ^pkill -x Calculator
    wait-condition 'Calculator quitting' { (^pgrep -x Calculator | complete).exit_code != 0 }
    summon $out $'($name)-resummon' | ignore
    search-calculator $out $'($name)-again'
}

def search-calculator [out: path, name: string] {
    let field = [
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ]
    poll $out $'($name)-field' {|r| is-focused-query $r '' } ...$field | ignore
    type-text $out $'($name)-type' calculator | ignore
    poll $out $'($name)-query' {|r| is-focused-query $r calculator } ...$field | ignore
    poll $out $'($name)-row' {|r| has-match $r } find --app $DUPIN --name 'Calculator /System/Applications' --exact --first | ignore
}

def find-forget [out: path, name: string, expected: string] {
    press $out $'($name)-actions' cmd+k | ignore
    poll $out $'($name)-filter' {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    type-text $out $'($name)-type-forget' forget | ignore
    poll $out $'($name)-typed' {|r| is-focused-query $r forget } find --app $DUPIN --role textfield --first | ignore
    poll $out $'($name)-found' {|r| has-match $r } find --app $DUPIN --name $expected --first | ignore
}
