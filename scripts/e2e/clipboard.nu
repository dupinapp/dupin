use driver.nu [DUPIN evidence poll press type-text]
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

    press $out clipboard-clear-query cmd+a backspace backspace | ignore
    poll $out clipboard-reset {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
}
