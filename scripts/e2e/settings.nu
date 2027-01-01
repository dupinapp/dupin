use driver.nu [
    activate-app
    click-menu-item
    summon
    DUPIN
    ad
    log-count
    mentions
    poll
    press
    evidence
    type-text
    wait-condition
    wait-focused-window
    wait-for-log
    wait-full-screen
    wait-frontmost
]
use ../e2e-state.nu [has-match is-focused-match is-focused-query]

export def settings-stage [out: path, cli: record] {
    let focused = {|r| is-focused-match $r }
    let found = {|r| has-match $r }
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
    let hint = 'If nothing happens, macOS or another app may use these keys. Check System Settings → Keyboard → Keyboard Shortcuts or try other keys.'
    poll $out shortcut-recording-hint $found find --app $DUPIN --name $hint --exact --first
    evidence $out shortcut-recording-hint
    press $out record-clipboard-shortcut cmd+shift+h | ignore
    let recorded = {|r| $r.ok and $r.data?.match?.value? == '⇧⌘H' }
    poll $out clipboard-shortcut-recorded $recorded find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    evidence $out clipboard-shortcut-recorded
    let config = $out | path join config dupin config.jsonc
    let keywords = poll $out keywords $page find --app $DUPIN --name Keywords --exact --first
    ad $out open-keywords click $keywords.data.match.ref_id | ignore
    let shared = poll $out clipboard-shortcut-shared $recorded find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    ad $out clear-clipboard-shortcut click $shared.data.match.ref_id | ignore
    poll $out clipboard-shortcut-clear-focused $focused find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    press $out remove-clipboard-shortcut backspace | ignore
    let unset = {|r| $r.ok and $r.data?.match?.value? == 'Not set' }
    poll $out clipboard-shortcut-cleared $unset find --app $DUPIN --role button --name 'Open Clipboard History' --exact --first
    let dictionary = (poll
        $out
        dictionary-keywords-field
        $found
        find
        --app
        $DUPIN
        --role
        textfield
        --value
        'define d'
        --exact
        --first
    )
    ad $out dictionary-keywords-set set-value $dictionary.data.match.ref_id 'lookup　define、d' | ignore
    let dictionary_typed = {|r| $r.ok and $r.data?.match?.value? == 'lookup　define、d' }
    poll $out dictionary-keywords-typed $dictionary_typed find --app $DUPIN --role textfield --value 'lookup　define、d' --exact --first
    let snippets = (poll
        $out
        snippet-keywords-field
        $found
        find
        --app
        $DUPIN
        --role
        textfield
        --value
        'snip'
        --exact
        --first
    )
    ad $out snippet-keywords-set set-value $snippets.data.match.ref_id 'snip，template　t' | ignore
    let snippet_typed = {|r| $r.ok and $r.data?.match?.value? == 'snip，template　t' }
    poll $out snippet-keywords-typed $snippet_typed find --app $DUPIN --role textfield --value 'snip，template　t' --exact --first
    let save_keywords = poll $out save-keywords $found find --app $DUPIN --role button --name 'Save Keywords' --exact --first
    ad $out save-keywords-click click $save_keywords.data.match.ref_id | ignore
    wait-condition 'the keyword lists save' {
        let saved = open --raw $config | from json
        $saved.dictionary_keywords == ['lookup', 'define', 'd'] and $saved.snippet_keywords == ['snip', 'template', 't']
    }
    evidence $out keywords-saved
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
    if ($out | path join config dupin config.toml | path exists) {
        error make {msg: 'The migrated config.toml was not removed'}
    }
    let migrated = open --raw $config | from json
    if $migrated.hotkey != 'alt+space' or $migrated.extensions != true or $migrated."$schema" != 'https://dupin.app/config.schema.json' {
        error make {msg: 'The migrated config.jsonc did not pass the migration check'}
    }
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
    let original_opacity = $slider.data.match.value
    let original_percent = $original_opacity | str replace '%' '' | into int
    if $original_percent == 100 {
        error make {msg: 'The opacity undo check needs a starting value below 100%'}
    }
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

    let stored_opacity = {||
        open --raw $config | parse --regex '"background_opacity": (?<percent>[0-9]+)' | get percent.0 | into int
    }
    press $out appearance-undo cmd+z | ignore
    (poll
        $out
        appearance-opacity-undone
        {|r| $r.ok and $r.data?.match?.value? == $original_opacity }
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
    wait-condition 'the undone background opacity save' { (do $stored_opacity) == $original_percent }
    (poll
        $out
        appearance-redo-button
        $found
        find
        --app
        $DUPIN
        --name
        'Redo Appearance ⇧⌘Z'
        --exact
        --first
    )
    evidence $out appearance-opacity-undone
    press $out appearance-redo cmd+shift+z | ignore
    (poll
        $out
        appearance-opacity-redone
        {|r| $r.ok and $r.data?.match?.value? == '100%' }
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
    wait-condition 'the redone background opacity save' { (do $stored_opacity) == 100 }
    evidence $out appearance-opacity-redone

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
    type-text $out settings-find-draft zz | ignore
    (poll
        $out
        settings-find-draft-typed
        {|r| $r.ok and $r.data?.match?.value? == 'zz' }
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
    press $out settings-find-text-undo cmd+z | ignore
    (poll
        $out
        settings-find-text-undone
        {|r| $r.ok and $r.data?.match?.ref_id? != null and $r.data.match.value? != 'zz' }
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
    (poll
        $out
        settings-undo-kept-in-text-field
        $found
        find
        --app
        $DUPIN
        --name
        'Undo Appearance ⌘Z'
        --exact
        --first
    )
    if (do $stored_opacity) != 100 {
        error make {msg: '⌘Z in the search field undid a setting instead of the typing'}
    }
    evidence $out settings-find-text-undone
    press $out settings-find-select-all cmd+a | ignore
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

    let appearance = poll $out appearance-after-find $page find --app $DUPIN --name Appearance --exact --first
    ad $out open-appearance-after-find click $appearance.data.match.ref_id | ignore
    let undo_offered = (poll
        $out
        backdrop-undo-offered-before
        $found
        find
        --app
        $DUPIN
        --name
        'Undo Appearance ⌘Z'
        --exact
        --first
    )
    let pick_backdrop = {|choice: string|
        let backdrop = (poll
            $out
            $'backdrop-select-($choice)'
            $page
            find
            --app
            $DUPIN
            --role
            combobox
            --name
            Backdrop
            --exact
            --first
        )
        ad $out $'backdrop-focus-($choice)' focus $backdrop.data.match.ref_id | ignore
        press $out $'backdrop-open-($choice)' space | ignore
        sleep 1sec
        type-text $out $'backdrop-type-($choice)' $choice | ignore
        press $out $'backdrop-choose-($choice)' return | ignore
        wait-condition $'the ($choice) backdrop save' {
            open --raw $config | str contains $'"backdrop": "($choice)"'
        }
    }
    do $pick_backdrop off
    let absent = {|r| $r.ok and $r.data?.match? == null }
    poll $out backdrop-leaves-no-undo $absent find --app $DUPIN --name 'Undo Appearance ⌘Z' --exact --first
    poll $out backdrop-leaves-no-redo $absent find --app $DUPIN --name 'Redo Appearance ⇧⌘Z' --exact --first
    press $out backdrop-undo cmd+z | ignore
    press $out backdrop-undo-then-find cmd+f | ignore
    (poll
        $out
        backdrop-undo-handled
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
    (poll
        $out
        backdrop-undo-kept-opacity
        $found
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
    (poll
        $out
        backdrop-undo-kept-backdrop
        $found
        find
        --app
        $DUPIN
        --role
        combobox
        --name
        Backdrop
        --exact
        --value
        Off
        --first
    )
    if (do $stored_opacity) != 100 or not (open --raw $config | str contains '"backdrop": "off"') {
        error make {msg: '⌘Z after changing the backdrop moved a setting'}
    }
    evidence $out settings-backdrop-ends-undo
    do $pick_backdrop flow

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
    press $out navigation-custom-previous-at-first ctrl+p | ignore
    let moved_before = log-count $log 'dupin-trace: navigation down moved selection 0->1'
    press $out navigation-custom-next ctrl+n | ignore
    wait-for-log --after $moved_before $log 'dupin-trace: navigation down moved selection 0->1'
    let moved_before = log-count $log 'dupin-trace: navigation up moved selection 1->0'
    press $out navigation-custom-previous ctrl+p | ignore
    wait-for-log --after $moved_before $log 'dupin-trace: navigation up moved selection 1->0'
    evidence $out navigation-custom-keys
    press $out navigation-close-panel escape | ignore
}

export def settings-fullscreen-stage [out: path] {
    let focused = {|r| is-focused-match $r }
    let settings = {|r| $r.ok and (
        $r.data | any {|window| $window.title == 'Dupin Settings' and $window.is_focused }
    ) }
    let preview = $out | path join launched.png
    let preview_before = poll $out fullscreen-preview-before-apps {|r| $r.ok } list-apps
    if (mentions $preview_before 'Preview') {
        error make {msg: 'Preview was already running; fullscreen state could be stale'}
    }
    let preview_failure = try {
        let opened = (^open -a Preview $preview | complete)
        if $opened.exit_code != 0 {
            error make {
                msg: $'Could not open the E2E screenshot in Preview: ($opened.stderr)'
            }
        }
        wait-frontmost Preview
        wait-focused-window $out fullscreen-preview-focused Preview
        click-menu-item $out fullscreen-reset Preview View 'Exit Full Screen' --if-enabled | ignore
        wait-full-screen Preview false
        click-menu-item $out fullscreen-enter Preview View 'Enter Full Screen' | ignore
        wait-full-screen Preview true
        summon $out fullscreen-open-launcher | ignore
        poll $out fullscreen-launcher-field $focused find --app $DUPIN --role textfield --name 'Search apps' --exact --first | ignore
        press $out fullscreen-open-settings cmd+, | ignore
        poll $out settings-opens-in-fullscreen $settings list-windows --app $DUPIN
        evidence $out settings-opens-in-fullscreen
        activate-app Preview
        let settings_dismissed = {|r| $r.ok and not (
            $r.data | any {|window| $window.title == 'Dupin Settings' }
        ) }
        poll $out settings-dismissed-in-fullscreen $settings_dismissed list-windows --app $DUPIN
        evidence $out settings-dismissed-in-fullscreen
        summon $out fullscreen-reopen-launcher | ignore
        poll $out fullscreen-reopen-launcher-field $focused find --app $DUPIN --role textfield --name 'Search apps' --exact --first | ignore
        press $out fullscreen-reopen-settings cmd+, | ignore
        poll $out settings-reopens-in-fullscreen $settings list-windows --app $DUPIN
        evidence $out settings-reopens-in-fullscreen
        press $out fullscreen-close-settings cmd+w | ignore
        poll $out settings-closed-in-fullscreen {|r| $r.ok and not ($r.data | any {|window| $window.title == 'Dupin Settings' }) } list-windows --app $DUPIN
        activate-app Preview
        wait-focused-window $out fullscreen-preview-focused-before-exit Preview
        click-menu-item $out fullscreen-exit Preview View 'Exit Full Screen' | ignore
        wait-full-screen Preview false
        null
    } catch {|failure| $failure }
    let preview_cleanup_failure = try {
        let running = poll $out fullscreen-preview-before-quit {|r| $r.ok } list-apps
        if (mentions $running 'Preview') {
            ^osascript -e 'tell application "Preview" to quit'
            wait-condition 'Preview quitting' {
                let remaining = ad $out fullscreen-preview-quit-check list-apps
                $remaining.ok and not (mentions $remaining 'Preview')
            }
        }
        null
    } catch {|failure| $failure }
    if $preview_failure != null { error make $preview_failure }
    if $preview_cleanup_failure != null { error make $preview_cleanup_failure }
}

export def settings-focus-loss-stage [out: path] {
    let focused = {|r| is-focused-match $r }
    let settings = {|r| $r.ok and (
        $r.data
        | any {|window| $window.title == 'Dupin Settings' and $window.is_focused }
    ) }
    let settings_unfocused = {|r| $r.ok and (
        $r.data
        | any {|window| $window.title == 'Dupin Settings' and not $window.is_focused }
    ) }

    activate-app Calculator
    summon $out settings-regular-space-open-launcher | ignore
    poll $out settings-regular-space-launcher-field $focused find --app $DUPIN --role textfield --name 'Search apps' --exact --first | ignore
    press $out settings-regular-space-open cmd+, | ignore
    poll $out settings-regular-space-opened $settings list-windows --app $DUPIN
    evidence $out settings-regular-space-focused

    activate-app Calculator
    poll $out settings-stays-open-in-regular-space $settings_unfocused list-windows --app $DUPIN
    evidence $out settings-regular-space-unfocused
}
