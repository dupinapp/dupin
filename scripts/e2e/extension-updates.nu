use driver.nu [
    DUPIN
    ad
    evidence
    mentions
    poll
    press
    summon
    type-text
]
use ../e2e-state.nu has-match

export def extension-updates-stage [out: path] {
    let focused = {|r| $r.ok and $r.data?.match?.ref_id? != null }
    summon $out extension-updates-summon-panel | ignore
    poll $out extension-updates-panel-field $focused find --app $DUPIN --role textfield --first
    press $out extension-updates-open-settings 'cmd+,' | ignore
    let settings = {|r| $r.ok and (
        $r.data
        | any {|window| $window.title == 'Dupin Settings' and $window.is_focused }
    ) }
    poll $out extension-updates-settings $settings list-windows --app $DUPIN
    let extensions = poll $out extension-updates-page $focused find --app $DUPIN --name Extensions --exact --first
    ad $out extension-updates-open-page click $extensions.data.match.ref_id | ignore
    let installed = {|r| has-match $r }
    poll $out extension-updates-loaded $installed find --app $DUPIN --name 'Installed packages' --exact --first
    let search = poll $out extension-updates-search $focused find --app $DUPIN --role textfield --name 'Search extensions' --exact --first
    ad $out extension-updates-focus-search click $search.data.match.ref_id | ignore
    type-text $out extension-updates-filter 'E2E Settings Updates' | ignore
    poll $out extension-updates-match $installed find --app $DUPIN --name 'E2E Settings Updates' --exact --first
    poll $out extension-updates-check-button $focused find --app $DUPIN --role button --name 'Check for Updates' --exact --first
    poll $out extension-updates-all-button $focused find --app $DUPIN --role button --name 'Update All' --exact --first
    poll $out extension-updates-one-button $focused find --app $DUPIN --role button --name Update --exact --first
    evidence $out extension-update-buttons
    let check = poll $out extension-updates-check-again $focused find --app $DUPIN --role button --name 'Check for Updates' --exact --first
    ad $out extension-updates-run-check click $check.data.match.ref_id | ignore
    let available = {|r| mentions $r 'Update available' }
    poll $out extension-updates-available-status $available snapshot --app $DUPIN
    let update = poll $out extension-updates-update-again $focused find --app $DUPIN --role button --name Update --exact --first
    ad $out extension-updates-scroll-update scroll-to $update.data.match.ref_id | ignore
    let update = poll $out extension-updates-visible-update $focused find --app $DUPIN --role button --name Update --exact --first
    ad $out extension-updates-update-one click $update.data.match.ref_id | ignore
    let updated = {|r| mentions $r 'Updated · 0.2.0' }
    poll $out extension-updates-updated-status $updated snapshot --app $DUPIN
    evidence $out extension-updated
    press $out extension-updates-close-settings 'cmd+w' | ignore
    press $out extension-updates-close-panel escape | ignore
}
