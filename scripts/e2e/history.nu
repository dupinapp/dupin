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
    let typed_before = log-count $log textedit

    poll $out history-focused {|r| is-focused-match $r } find --app $DUPIN --role textfield --first | ignore
    clear-query $out history-start
    pause-search $out history
    type-text $out history-private-type textedit | ignore
    wait-query $out history-private-query textedit
    poll $out history-private-row {|r| has-match $r } find --app $DUPIN --name 'TextEdit /System/Applications' --exact --first | ignore
    press $out history-snapshot cmd+shift+s | ignore
    poll $out history-snapshot-refused {|r| has-match $r } find --app $DUPIN --name 'This search cannot be saved as a snapshot.' --first | ignore
    sleep 1sec
    evidence $out history-paused
    if (log-count $log textedit) != $typed_before {
        error make {msg: 'The log contains a query typed while history was paused'}
    }
    close-panel $out history-hide

    summon $out history-resummon | ignore
    wait-query $out history-resumed ''
    poll $out history-notice-gone {|r| $r.ok and not (mentions $r $PAUSED) } snapshot --app $DUPIN | ignore
    recall $out history calculator
    evidence $out history-recalled
    clear-query $out history-end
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

    summon $out usage-default-summon | ignore
    wait-query $out usage-default-field ''
    type-text $out usage-default-type c | ignore
    wait-query $out usage-default-query c
    sleep 1sec
    evidence $out history-default-ranking
    close-panel $out usage-default-hide

    summon $out usage-selected-summon | ignore
    search-calculator $out usage-selected calcula
    close-panel $out usage-selected-hide
    summon $out usage-selected-resummon | ignore
    recall $out usage-selected calcula
    evidence $out history-selected-recalled
    clear-query $out usage-selected-recalled

    search-calculator $out usage-opened calculato
    open-calculator $out usage-opened
    recall $out usage-opened calcula
    evidence $out history-opened-not-recalled
    clear-query $out usage-opened-recalled

    search-calculator $out usage-excluded calculator
    find-forget $out usage-excluded 'No matching actions'
    evidence $out history-excluded
    press $out usage-excluded-back escape | ignore
    wait-query $out usage-excluded-back-query calculator
    close-panel $out usage-excluded-hide

    let applied = log-count $log 'dupin-trace: config applied '
    $original | save --force $config
    wait-for-log --after $applied $log 'dupin-trace: config applied '
    summon $out usage-learned-summon | ignore
    search-calculator $out usage-learned calculator
    open-calculator $out usage-learned

    pause-search $out usage-ranking
    search-calculator $out usage-ranking c
    evidence $out history-paused-ranking
    open-calculator $out usage-ranking

    pause-search $out usage-forget
    search-calculator $out usage-forget calculator
    find-forget $out usage-forget 'Forget Usage on This Mac'
    evidence $out history-forget
    press $out usage-forget return | ignore
    poll $out usage-forgotten {|r| has-match $r } find --app $DUPIN --name 'Cleared local usage for this app' --first | ignore
    evidence $out history-forgotten
    find-forget $out usage-gone 'No matching actions'
    press $out usage-back escape | ignore
    wait-query $out usage-back-query calculator
    close-panel $out usage-done-hide
    summon $out usage-done-summon | ignore
    wait-query $out usage-restored ''
}

def wait-query [out: path, name: string, query: string] {
    poll $out $name {|r| is-focused-query $r $query } find --app $DUPIN --role textfield --first | ignore
}

def clear-query [out: path, name: string] {
    press $out $'($name)-clear' cmd+a backspace | ignore
    wait-query $out $'($name)-cleared' ''
}

def recall [out: path, name: string, expected: string] {
    press $out $'($name)-recall' up | ignore
    wait-query $out $'($name)-recalled' $expected
}

def pause-search [out: path, name: string] {
    wait-query $out $'($name)-unpaused' ''
    type-text $out $'($name)-pause-type' 'pause history' | ignore
    poll $out $'($name)-pause-row' {|r| has-match $r } find --app $DUPIN --name 'Pause Search History' --first | ignore
    press $out $'($name)-pause' return | ignore
    poll $out $'($name)-paused' {|r| has-match $r } find --app $DUPIN --name $PAUSED --first | ignore
    wait-query $out $'($name)-paused-field' ''
}

def close-panel [out: path, name: string] {
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out $name escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
}

def search-calculator [out: path, name: string, query: string] {
    wait-query $out $'($name)-field' ''
    type-text $out $'($name)-type' $query | ignore
    wait-query $out $'($name)-query' $query
    poll $out $'($name)-row' {|r| has-match $r } find --app $DUPIN --name 'Calculator /System/Applications' --exact --first | ignore
}

def open-calculator [out: path, name: string] {
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out $'($name)-return' return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    wait-frontmost Calculator
    ^pkill -x Calculator
    wait-condition 'Calculator quitting' { (^pgrep -x Calculator | complete).exit_code != 0 }
    summon $out $'($name)-resummon' | ignore
}

def find-forget [out: path, name: string, expected: string] {
    press $out $'($name)-actions' cmd+k | ignore
    poll $out $'($name)-filter' {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    type-text $out $'($name)-type-forget' forget | ignore
    poll $out $'($name)-typed' {|r| is-focused-query $r forget } find --app $DUPIN --role textfield --first | ignore
    poll $out $'($name)-found' {|r| has-match $r } find --app $DUPIN --name $expected --first | ignore
}
