use driver.nu [
    summon
    DUPIN
    ad
    log-count
    poll
    press
    evidence
    type-text
    wait-for-log
]
use ../e2e-state.nu is-focused-query

export def action-helpers-stage [out: path] {
    let log = $out | path join dupin.log
    let ready = {|r| $r.ok and $r.data?.match? != null }
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out action-helpers-close-before escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    summon $out action-helpers-summon | ignore
    (poll
        $out
        action-helpers-field
        {|r| is-focused-query $r '' }
        find --app $DUPIN --role textfield --first
    ) | ignore
    type-text $out action-helpers-query 'e2ehelpers copy' | ignore
    poll $out action-helpers-enable $ready find --app $DUPIN --name 'Turn on E2E Action Helpers' --first | ignore
    press $out action-helpers-turn-on return | ignore
    poll $out action-helpers-diagnostic $ready find --app $DUPIN --name 'must be a string, not undefined' --first | ignore
    wait-for-log $log 'dupin: extension e2e-action-helpers: invalid-field'
    let crashed = ad $out action-helpers-not-crashed find --app $DUPIN --name 'the extension host stopped while answering' --first
    if $crashed.data?.match? != null {
        error make {
            msg: 'The extension host stopped on a nullish action helper instead of reporting it'
        }
    }
    sleep 500ms
    evidence $out action-helpers-diagnostic
}
