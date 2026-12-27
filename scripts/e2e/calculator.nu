use driver.nu [
    DUPIN
    ad
    log-count
    mentions
    poll
    press
    evidence
    summon
    type-text
    wait-focused-window
    wait-for-log
    wait-frontmost
]
use ../e2e-state.nu [has-match is-focused-query]

export def calculator-stage [out: path] {
    let log = $out | path join dupin.log
    type-text $out type-calculator calculator | ignore
    evidence $out typed
    let fully_typed = {|r| $r.ok and $r.data?.match?.value? == 'calculator' }
    poll --tries 5 $out typed-value $fully_typed find --app $DUPIN --role textfield --first
    let title_and_subtitle = 'Calculator /System/Applications'
    let found = {|r| has-match $r }
    poll $out result $found find --app $DUPIN --name $title_and_subtitle --exact --first
    evidence $out results

    press $out preview-shortcut cmd+y | ignore
    wait-for-log $log 'dupin-trace: quick-look shown visible=true key=true'
    evidence $out quick-look
    let left_before = log-count $log 'dupin-trace: key Left '
    let closed_before = log-count $log 'dupin-trace: quick-look picker input visible=false key=false'
    press $out close-preview escape | ignore
    let restored = {|r| is-focused-query $r calculator }
    (poll
        $out
        quick-look-restored
        $restored
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    )
    press $out quick-look-left left | ignore
    wait-for-log --after $left_before $log 'dupin-trace: key Left '
    wait-for-log --after $closed_before $log 'dupin-trace: quick-look picker input visible=false key=false'
    press $out quick-look-right right | ignore
    evidence $out quick-look-restored

    let before = poll $out before-return {|r| $r.ok } list-apps
    if (mentions $before Calculator) {
        error make {
            msg: 'Calculator was running before ↩, so its launch would prove nothing'
        }
    }
    press $out press-return return | ignore
    poll --tries 15 $out opened {|r| $r.ok and (mentions $r Calculator) } list-apps
    wait-frontmost Calculator
    wait-focused-window $out calculator-focused Calculator
    evidence $out opened

    currency-answer $out calculator-euro '€100 / €5' '20' '20'
    (currency-answer
        $out
        calculator-euro-literals
        '€0x10 / €0.1(6)'
        '96'
        '96'
    )
    currency-answer $out calculator-cent '1.11 USD' '≈ €1.01' '1.01'
    (currency-answer
        $out
        calculator-half-cent
        '-0.005 EUR'
        '≈ €-0.01'
        '-0.01'
    )
    (currency-answer
        $out
        calculator-long-fraction
        '1000 USD * 1.01^73 to EUR'
        '≈ €1,879.61'
        '1879.61'
    )
    (currency-answer
        $out
        calculator-negative-fraction
        '-0.003 USD * 1.01^73 to EUR'
        '≈ €-0.01'
        '-0.01'
    )
}

def currency-answer [
    out: path
    name: string
    query: string
    answer: string
    number: string
] {
    let log = $out | path join dupin.log
    summon $out $'($name)-summon' | ignore
    let field = (poll
        $out $'($name)-field' {|r| is-focused-query $r '' }
        find --app $DUPIN --role textfield --first
    )
    ad $out $'($name)-enter' set-value $field.data.match.ref_id $query | ignore
    poll $out $'($name)-query' {|r| is-focused-query $r $query } find --app $DUPIN --role textfield --first | ignore
    let result = $"($answer)\nECB rate 2026-11-20"
    (poll
        $out $'($name)-answer' {|r| has-match $r }
        find --app $DUPIN --role statictext --text $result --exact --first
    ) | ignore
    evidence $out $name
    let closed = log-count $log 'dupin-trace: panel closed '
    'Dupin E2E clipboard baseline' | ^pbcopy
    press $out $'($name)-copy' return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    let copied = ^pbpaste
    if $copied != $number {
        error make {msg: $'For ($query), expected to copy ($number) but got ($copied)'}
    }
}
