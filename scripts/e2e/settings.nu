use driver.nu [
    summon
    DUPIN
    ad
    log-count
    poll
    press
    evidence
    type-text
    wait-condition
    wait-for-log
    wait-frontmost
]
use ../e2e-state.nu [has-match is-focused-match is-focused-query]

export def settings-stage [out: path, cli: record] {
    let focused = {|r| is-focused-match $r }
    let found = {|r| has-match $r }
    wait-frontmost Calculator
    summon $out press-hotkey-again | ignore
    poll $out field-again $focused find --app $DUPIN --role textfield --first
    press $out open-settings 'cmd+,' | ignore
    let page = {|r| $r.ok and $r.data?.match?.ref_id? != null }
    let appearance = (poll
        $out
        settings
        $page
        find
        --app
        $DUPIN
        --name
        Appearance
        --exact
        --first
    )
    let settings = {|r| $r.ok and (
        $r.data
        | any {|window| $window.title == 'Dupin Settings' and $window.is_focused }
    ) }
    poll $out settings-window $settings list-windows --app $DUPIN
    evidence $out settings-created
    press $out permissions-search cmd+f | ignore
    type-text $out permissions-search-query Calendars | ignore
    let calendar_permission = (poll
        $out
        permissions-search-result
        $page
        find
        --app
        $DUPIN
        --name
        'Calendars, Permissions'
        --exact
        --first
    )
    ad $out permissions-open-page click $calendar_permission.data.match.ref_id | ignore
    let calendar_row = (poll
        $out
        permissions-calendar-row
        $found
        find
        --app
        $DUPIN
        --role
        group
        --name
        Calendars
        --exact
        --first
    )
    let request = (ad
        $out
        permissions-request
        find
        --app
        $DUPIN
        --role
        button
        --name
        'Request Access for Calendars'
        --exact
        --first
    )
    if $request.ok and $request.data?.match?.ref_id? != null and $env.GITHUB_ACTIONS? == 'true' {
        ad $out permissions-request-calendar click $request.data.match.ref_id | ignore
        let surfaces = (ad $out permissions-calendar-surfaces list-surfaces --app $DUPIN)
        let permission_surface = if (($surfaces.data?.surfaces? | default []) | any {|surface| $surface.type == 'sheet' }) {
            'sheet'
        } else {
            'alert'
        }
        let prompt = try {
            (poll
            $out
            permissions-calendar-prompt
            {|r| $r.ok and $r.data?.match?.ref_id? != null }
            --tries
            3
            find
            --app
            $DUPIN
            --surface
            $permission_surface
            --text
            Calendars
            --first
            )
        } catch {|_| null }
        if $prompt != null {
            let allow = (poll
                $out
                permissions-allow-prompt
                {|r| $r.ok and $r.data?.match?.ref_id? != null }
                find
                --app
                $DUPIN
                --surface
                $permission_surface
                --role
                button
                --name
                Allow
                --exact
                --first
            )
            ad $out permissions-allow click $allow.data.match.ref_id | ignore
            (poll
                $out
                permissions-window-after-request
                $settings
                list-windows
                --app
                $DUPIN
            )
            let calendar_row_after = (poll
                $out
                permissions-calendar-row-after-request
                $found
                find
                --app
                $DUPIN
                --role
                group
                --name
                Calendars
                --exact
                --first
            )
            (poll
                $out
                permissions-calendar-allowed
                {|r| $r.ok and $r.data?.match?.ref_id? != null }
                find
                --app
                $DUPIN
                --role
                statictext
                --name
                'Calendars: Allowed'
                --exact
                --first
            )
            evidence $out permissions-after-request
        } else {
            let windows = (ad $out permissions-window-after-request list-windows)
            let settings_remains_open = $windows.data
            | any {|window| $window.title == 'Dupin Settings' and $window.visible }
            if not $settings_remains_open {
                error make {
                    msg: 'Settings closed after the Calendar request without a visible system prompt'
                }
            }
            print 'e2e: the Calendar request reached macOS but its permission prompt was not exposed; Settings remained open'
            evidence $out permissions-prompt-unavailable
            ad $out permissions-restore-focus --headed focus-window --app $DUPIN --title 'Dupin Settings' | ignore
            (poll
                $out
                permissions-window-focused
                $settings
                list-windows
                --app
                $DUPIN
            )
        }
    } else {
        print 'e2e: skipped the Calendar permission prompt because it is settled or this is not an isolated CI run'
        evidence $out permissions-already-settled
    }
    (poll
        $out
        acknowledgements
        $page
        find
        --app
        $DUPIN
        --name
        Acknowledgements
        --exact
        --first
    )
    let before_key = (ad
        $out
        settings-before-key
        find
        --app
        $DUPIN
        --role
        group
        --name
        Permissions
        --exact
        --first
    )
    if not $before_key.ok or $before_key.data?.match? == null or 'focused' in ($before_key.data?.match?.states? | default []) {
        error make {
            msg: 'Permissions must exist without keyboard focus before the Tab test'
        }
    }
    press $out settings-tab-search tab | ignore
    (poll
        $out
        settings-search-keyboard-focused
        $focused
        find
        --app
        $DUPIN
        --role
        textfield
        --name
        'Search settings'
        --exact
        --first
    )
    press $out settings-tab-sidebar tab | ignore
    (poll
        $out
        settings-keyboard-focused
        $focused
        find
        --app
        $DUPIN
        --role
        group
        --name
        Permissions
        --exact
        --first
    )
    evidence $out settings-general
    let search = poll $out search $page find --app $DUPIN --name Search --exact --first
    ad $out open-search click $search.data.match.ref_id | ignore
    (poll
        $out
        search-page
        $found
        find
        --app
        $DUPIN
        --name
        'Files shown'
        --exact
        --first
    )
    evidence $out settings-search
    let history = poll $out clipboard-history-switch $found find --app $DUPIN --role switch --name 'Clipboard history' --exact --first
    ad $out enable-clipboard-history click $history.data.match.ref_id | ignore
    let recorder = (poll
        $out
        clipboard-shortcut-recorder
        $found
        find
        --app
        $DUPIN
        --role
        button
        --name
        'Open Clipboard History'
        --exact
        --first
    )
    ad $out start-clipboard-shortcut click $recorder.data.match.ref_id | ignore
    poll $out clipboard-shortcut-capture-focused $focused find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    press $out record-clipboard-shortcut cmd+shift+h | ignore
    let recorded = {|r| $r.ok and $r.data?.match?.value? == '⇧⌘H' }
    poll $out clipboard-shortcut-recorded $recorded find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    evidence $out clipboard-shortcut-recorded
    let keywords = poll $out keywords $page find --app $DUPIN --name Keywords --exact --first
    ad $out open-keywords click $keywords.data.match.ref_id | ignore
    let shared = poll $out clipboard-shortcut-shared $recorded find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    ad $out clear-clipboard-shortcut click $shared.data.match.ref_id | ignore
    poll $out clipboard-shortcut-clear-focused $focused find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    press $out remove-clipboard-shortcut backspace | ignore
    let unset = {|r| $r.ok and $r.data?.match?.value? == 'Not set' }
    poll $out clipboard-shortcut-cleared $unset find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    let search = poll $out return-search $page find --app $DUPIN --name Search --exact --first
    ad $out reopen-search click $search.data.match.ref_id | ignore
    poll $out clipboard-shortcut-cleared-in-search $unset find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    let history = poll $out clipboard-history-switch-again $found find --app $DUPIN --role switch --name 'Clipboard history' --exact --first
    ad $out disable-clipboard-history click $history.data.match.ref_id | ignore
    let appearance = (poll
        $out
        appearance
        $page
        find
        --app
        $DUPIN
        --name
        Appearance
        --exact
        --first
    )
    ad $out open-appearance click $appearance.data.match.ref_id | ignore
    (poll
        $out
        appearance-page
        $found
        find
        --app
        $DUPIN
        --name
        Backdrop
        --exact
        --first
    )
    poll $out settings-window-again $settings list-windows --app $DUPIN
    evidence $out settings-appearance
    let config = $out | path join config dupin config.jsonc
    open --raw $config
    | from json
    | upsert theme {future_background: true}
    | to json --indent 2
    | str replace '{' "{\n  // Kept across saves from Settings."
    | save --force $config
    let slider = (poll
        $out
        appearance-opacity-slider
        {|r| $r.ok and $r.data?.match?.ref_id? != null }
        find
        --app
        $DUPIN
        --role
        slider
        --name
        'Background opacity'
        --exact
        --first
    )
    ad $out appearance-opacity-focus focus $slider.data.match.ref_id | ignore
    press $out appearance-opacity-max end | ignore
    (poll
        $out
        appearance-opacity-100
        {|r| $r.ok and $r.data?.match?.value? == '100%' }
        find
        --app
        $DUPIN
        --role
        slider
        --name
        'Background opacity'
        --exact
        --value
        '100%'
        --first
    )
    evidence $out appearance-opacity-100
    wait-condition 'the background opacity save' {
        open --raw $config | str contains '"background_opacity": 100'
    }
    if not (open --raw $config | str contains '"future_background": true') {
        error make {
            msg: 'Saving a supported appearance setting removed the unknown theme key'
        }
    }
    wait-condition 'Dupin to apply the saved background opacity' {
        let applied = with-env {XDG_RUNTIME_DIR: $cli.runtime, XDG_DATA_HOME: $cli.data} {
            ^$cli.binary config get --json | complete
        }
        $applied.exit_code == 0 and ($applied.stdout | from json | get theme.background_opacity) == 100
    }
    (poll
        $out
        appearance-opacity-kept
        {|r| $r.ok and $r.data?.match?.value? == '100%' }
        find
        --app
        $DUPIN
        --role
        slider
        --name
        'Background opacity'
        --exact
        --value
        '100%'
        --first
    )

    press $out settings-find cmd+f | ignore
    (poll
        $out
        settings-find-focused
        $focused
        find
        --app
        $DUPIN
        --role
        textfield
        --name
        'Search settings'
        --exact
        --first
    )
    type-text $out settings-find-query 'launch at login' | ignore
    (poll
        $out
        settings-find-result
        $found
        find
        --app
        $DUPIN
        --name
        'Launch at login, General'
        --exact
        --first
    )
    evidence $out settings-find-results
    press $out settings-find-open return | ignore
    (poll
        $out
        settings-find-general
        $found
        find
        --app
        $DUPIN
        --name
        Hotkey
        --exact
        --first
    )
    evidence $out settings-find-revealed

    press $out close-settings cmd+w | ignore
    summon $out settings-search-hotkey | ignore
    (poll
        $out
        settings-search-field
        $focused
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    )
    type-text $out type-dupin-settings 'dupin settings' | ignore
    (poll
        $out
        settings-search-query
        {|r| $r.ok and $r.data?.match?.value? == 'dupin settings' }
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    )
    (poll
        $out
        settings-search-result
        $found
        find
        --app
        $DUPIN
        --name
        'Dupin Settings Preferences'
        --exact
        --first
    )
    let log = $out | path join dupin.log
    let requests_before = log-count $log 'dupin-trace: settings requested '
    let closed_before = log-count $log 'dupin-trace: settings panel closed '
    press $out open-settings-result return | ignore
    wait-for-log --after $requests_before $log 'dupin-trace: settings requested '
    wait-for-log --after $closed_before $log 'dupin-trace: settings panel closed '
    poll $out settings-from-result $settings list-windows --app $DUPIN
    evidence $out settings-from-result

    press $out navigation-close-settings cmd+w | ignore
    summon $out navigation-summon-panel | ignore
    (poll
        $out
        navigation-query-field
        $focused
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ) | ignore
    let log = $out | path join dupin.log
    let results_before = log-count $log 'dupin-trace: results done query="a"'
    type-text $out navigation-type-query a | ignore
    (poll
        $out
        navigation-query
        {|r| is-focused-query $r a }
        find
        --app
        $DUPIN
        --role
        textfield
        --first
    ) | ignore
    wait-for-log --after $results_before $log 'dupin-trace: results done query="a"'
    let result_line = open --raw $log
    | lines
    | where {|line| $line | str contains 'dupin-trace: results done query="a"' }
    | last
    let count = $result_line | parse --regex 'items=(?<items>[0-9]+)' | get items.0 | into int
    if $count < 2 { error make {msg: 'The E2E navigation query needs at least two results'} }
    let moved_before = log-count $log 'dupin-trace: navigation down moved selection 0->1'
    press $out navigation-custom-next ctrl+n | ignore
    wait-for-log --after $moved_before $log 'dupin-trace: navigation down moved selection 0->1'
    let moved_before = log-count $log 'dupin-trace: navigation up moved selection 1->0'
    press $out navigation-custom-previous ctrl+p | ignore
    wait-for-log --after $moved_before $log 'dupin-trace: navigation up moved selection 1->0'
    evidence $out navigation-custom-keys
    press $out navigation-close-panel escape | ignore
}
