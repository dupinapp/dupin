use driver.nu [
    DUPIN
    evidence
    poll
    press
    summon
    type-text
]
use ../e2e-state.nu [has-match is-focused-query]

export def extension-consent-stage [out: path] {
    let found = {|r| has-match $r }
    summon $out ports-summon | ignore
    poll $out ports-field {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    type-text $out ports-keyword 'port ' | ignore
    poll $out ports-enable $found find --app $DUPIN --name 'Turn on Ports' --first | ignore
    press $out ports-turn-on return | ignore
    poll $out ports-review $found find --app $DUPIN --name 'Review background execution for Ports' --first | ignore
    sleep 500ms
    evidence $out ports-review
    press $out ports-open-settings return | ignore
    poll $out ports-warning $found find --app $DUPIN --name 'your full user access' --first | ignore
    poll $out ports-program $found find --app $DUPIN --name '/usr/sbin/lsof' --first | ignore
    poll $out ports-allow $found find --app $DUPIN --role button --name 'Allow Background Runs' --exact --first | ignore
    poll $out ports-deny $found find --app $DUPIN --role button --name Deny --exact --first | ignore
    sleep 500ms
    evidence $out ports-settings
    press $out ports-close-settings cmd+w | ignore
    poll $out ports-closed {|r| $r.ok and not ($r.data | any {|w| $w.title == 'Dupin Settings' }) } list-windows --app $DUPIN | ignore
}
