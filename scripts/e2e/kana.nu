use driver.nu [
    DUPIN
    poll
    press
    evidence
    log-count
    type-text
    wait-for-log
]
use ../e2e-file-fixtures.nu documents
use ../e2e-state.nu [has-match is-focused-match is-focused-query]

export def kana-stage [out: path] {
    let log = $out | path join dupin.log
    let config = $out | path join config dupin config.jsonc
    let original = open --raw $config
    let field = [
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ]
    let folder = documents $out | path join "カ\u{3099}メラ"
    mkdir $folder

    let applied = log-count $log 'dupin-trace: config applied '
    $original
    | str replace '{' "{\n  \"advanced\": { \"sources\": { \"folder\": { \"matcher\": \"builtin.kana\" } } },"
    | save --force $config
    wait-for-log --after $applied $log 'dupin-trace: config applied '

    poll $out kana-focused {|r| is-focused-match $r } ...$field | ignore
    press $out kana-clear cmd+a backspace | ignore
    poll $out kana-empty {|r| is-focused-query $r '' } ...$field | ignore
    type-text $out kana-type $'($folder | path dirname)/gamera' | ignore
    poll $out kana-row {|r| has-match $r } find --app $DUPIN --name "カ\u{3099}メラ" --first | ignore
    evidence $out kana-folder
    press $out kana-leave cmd+a backspace | ignore
    press $out kana-close escape | ignore

    let restored = log-count $log 'dupin-trace: config applied '
    $original | save --force $config
    wait-for-log --after $restored $log 'dupin-trace: config applied '
}
