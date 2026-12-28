use driver.nu [
    DUPIN
    evidence
    mentions
    poll
    press
    type-text
]
use ../e2e-state.nu [has-match is-focused-query]

export def clipboard-stage [out: path] {
    type-text $out clipboard-keyword 'clip ' | ignore
    let found = {|r| has-match $r }
    poll $out clipboard-long $found find --app $DUPIN --name '1000000 characters' --first | ignore
    poll $out clipboard-short $found find --app $DUPIN --name 'Keep this copy' --first | ignore
    evidence $out clipboard-history

    press $out clipboard-actions cmd+k | ignore
    type-text $out clipboard-filter 'delete' | ignore
    poll $out clipboard-action $found find --app $DUPIN --name 'Delete from History' --first | ignore
    evidence $out clipboard-delete
    press $out clipboard-remove return | ignore
    let removed = {|r|
        let tree = $r.data? | to json --raw
        $r.ok and ($tree | str contains 'Keep this copy') and not ($tree | str contains 'Long single line')
    }
    poll $out clipboard-remaining $removed snapshot --app $DUPIN | ignore
    evidence $out clipboard-after-delete

    type-text $out clipboard-select-keep keep | ignore
    poll $out clipboard-only-keep (only 'Keep this copy' 'Then this one') snapshot --app $DUPIN | ignore
    press $out clipboard-select-first cmd+b | ignore
    poll $out clipboard-one-selected $found find --app $DUPIN --name '1 selected' --exact --first | ignore
    press $out clipboard-select-clear cmd+a | ignore
    type-text $out clipboard-select-then then | ignore
    poll $out clipboard-only-then (only 'Then this one' 'Keep this copy') snapshot --app $DUPIN | ignore
    press $out clipboard-select-second cmd+b | ignore
    poll $out clipboard-two-selected $found find --app $DUPIN --name '2 selected' --exact --first | ignore
    press $out clipboard-merge-actions cmd+k | ignore
    type-text $out clipboard-merge-filter merge | ignore
    poll $out clipboard-merge $found find --app $DUPIN --name 'Merge selected clipboard text (2)' --first | ignore
    evidence $out clipboard-merge
    press $out clipboard-merge-back escape | ignore

    press $out clipboard-clear-query cmd+a backspace backspace | ignore
    poll $out clipboard-reset {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    poll $out clipboard-selection-cleared {|r| $r.ok and not (mentions $r '2 selected') } snapshot --app $DUPIN | ignore
}

def only [shown: string, hidden: string]: nothing -> closure {
    {|r|
        let tree = $r.data? | to json --raw
        $r.ok and ($tree | str contains $shown) and not ($tree | str contains $hidden)
    }
}
