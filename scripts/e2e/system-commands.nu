use driver.nu [
    DUPIN
    poll
    press
    evidence
    type-text
]
use ../e2e-state.nu [has-match is-focused-match is-focused-query]

# `lock` starts Lock Screen's name and only sits inside Clock's, so the system command leads
# the app though apps are searched first.
export def system-commands-stage [out: path] {
    press $out lock-hotkey alt+space | ignore
    let focused = {|r| is-focused-match $r }
    poll $out lock-field $focused find --app $DUPIN --role textfield --first | ignore
    type-text $out lock-type lock | ignore
    let typed = {|r| is-focused-query $r lock }
    poll $out lock-query $typed find --app $DUPIN --role textfield --first | ignore
    let found = {|r| has-match $r }
    poll $out lock-clock $found find --app $DUPIN --name 'Clock /System/Applications' --exact --first | ignore
    poll $out lock-result $found find --app $DUPIN --name 'Lock Screen Lock this session' --exact --first | ignore
    evidence $out lock-results
    # Rows don't say which one is selected; the actions of the selected row do. Opening them runs
    # nothing, which keeps the session unlocked.
    press $out lock-actions cmd+k | ignore
    let primary = (poll
        $out
        lock-selected-action
        {|r| has-match $r }
        find --app $DUPIN --role button --name '↩' --first
    )
    if $primary.data.match.name != 'Lock Screen ↩' {
        error make {msg: $'`lock` selected ($primary.data.match.name), not Lock Screen'}
    }
    evidence $out lock-selected
    press $out lock-actions-close escape | ignore
    poll $out lock-back $typed find --app $DUPIN --role textfield --first | ignore
    press $out lock-close escape | ignore
}
