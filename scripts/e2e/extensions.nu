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

export def extensions-stage [out: path] {
    let log = $out | path join dupin.log
    let ready = {|r| $r.ok and $r.data?.match?.ref_id? != null }
    let present = {|r| $r.ok and $r.data?.match? != null }
    let absent = {|r| $r.ok and $r.data?.match? == null }
    summon $out extensions-summon | ignore
    (poll
        $out
        extensions-field
        {|r| is-focused-query $r '' }
        find --app $DUPIN --role textfield --first
    ) | ignore
    type-text $out extensions-keyword 'ext ' | ignore
    poll $out extensions-enable $ready find --app $DUPIN --name 'Turn on Extensions' --first | ignore
    evidence $out extensions-turn-on
    press $out extensions-turn-on return | ignore
    poll $out extensions-read-consent $ready find --app $DUPIN --name 'Allow Extensions to' --first | ignore
    sleep 500ms
    evidence $out extensions-read-consent
    press $out extensions-allow-read return | ignore
    (poll
        $out
        extensions-listed
        $present
        find --app $DUPIN --role statictext --name 'word-count' --exact --first
    ) | ignore
    sleep 500ms
    evidence $out extensions-listed

    press $out extensions-update return | ignore
    let install_consent = (poll
        $out
        extensions-update-consent
        $ready
        find --app $DUPIN --name 'Allow Extensions to install' --first
    )
    sleep 500ms
    evidence $out extensions-update-consent
    ad $out extensions-allow-install click $install_consent.data.match.ref_id | ignore
    (poll
        $out
        extensions-after-install-consent
        $present
        find --app $DUPIN --role statictext --name 'colour' --exact --first
    ) | ignore
    press $out extensions-update-again return | ignore
    poll $out extensions-updated $present find --app $DUPIN --name 'colour is already up to date' --exact --first | ignore
    sleep 500ms
    evidence $out extensions-updated

    press $out extensions-open-actions cmd+k | ignore
    type-text $out extensions-filter 'remove' | ignore
    poll $out extensions-remove-action $present find --app $DUPIN --role statictext --name 'Remove' --exact --first | ignore
    press $out extensions-choose-remove return | ignore
    poll $out extensions-remove-confirm $present find --app $DUPIN --name 'Remove colour, with everything it was allowed and stored?' --exact --first | ignore
    sleep 500ms
    evidence $out extensions-remove-confirm
    press $out extensions-confirm-remove down | ignore
    press $out extensions-run-remove return | ignore
    let remove_consent = (poll
        $out
        extensions-remove-consent
        $ready
        find --app $DUPIN --name 'Allow Extensions to remove' --first
    )
    sleep 500ms
    evidence $out extensions-remove-consent
    ad $out extensions-allow-remove click $remove_consent.data.match.ref_id | ignore
    (poll
        $out
        extensions-after-remove-consent
        $present
        find --app $DUPIN --role statictext --name 'colour' --exact --first
    ) | ignore
    press $out extensions-open-actions-again cmd+k | ignore
    type-text $out extensions-filter-again 'remove' | ignore
    poll $out extensions-remove-action-again $present find --app $DUPIN --role statictext --name 'Remove' --exact --first | ignore
    press $out extensions-choose-remove-again return | ignore
    poll $out extensions-remove-confirm-again $present find --app $DUPIN --name 'Remove colour, with everything it was allowed and stored?' --exact --first | ignore
    press $out extensions-confirm-remove-again down | ignore
    press $out extensions-run-remove-again return | ignore
    poll $out extensions-removed $present find --app $DUPIN --name 'Removed colour, with everything it was allowed and stored' --exact --first | ignore
    sleep 500ms
    evidence $out extensions-removed
    (
        poll $out extensions-colour-gone $absent find --app $DUPIN --role statictext --name 'colour' --exact --first
    ) | ignore
    poll $out extensions-word-count-kept $present find --app $DUPIN --role statictext --name 'word-count' --exact --first | ignore

    rm --recursive ($out | path join config dupin extensions word-count)
    type-text $out extensions-narrow 'w' | ignore
    poll $out extensions-folder-gone $present find --app $DUPIN --name 'its folder is gone' --first | ignore
    poll $out extensions-search-offer $present find --app $DUPIN --role statictext --name 'Search GitHub for w' --exact --first | ignore
    sleep 500ms
    evidence $out extensions-folder-gone
    press $out extensions-choose-restore return | ignore
    poll $out extensions-restore-confirm $present find --app $DUPIN --name 'Restore word-count from the commit each was installed from?' --exact --first | ignore
    sleep 500ms
    evidence $out extensions-restore-confirm
    press $out extensions-confirm-restore down | ignore
    press $out extensions-run-restore return | ignore
    poll $out extensions-restored $present find --app $DUPIN --name 'Restored word-count' --exact --first | ignore
    sleep 500ms
    evidence $out extensions-restored
    poll $out extensions-folder-back $absent find --app $DUPIN --name 'its folder is gone' --first | ignore
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out extensions-close escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
}
