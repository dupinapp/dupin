use driver.nu [
    DUPIN
    ad
    evidence
    log-count
    poll
    press
    summon
    type-text
    wait-for-log
]
use ../e2e-state.nu [has-match is-focused-query]

const DOCK_DOMAIN = 'com.apple.dock'

export def screen-change-stage [out: path] {
    let log = $out | path join dupin.log
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out screen-change-close escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    summon $out screen-change-summon | ignore
    poll $out screen-change-field {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
    type-text $out screen-change-query 'sectiontest windowed' | ignore
    wait-long-list $out
    sleep 500ms
    let before = panel-bounds $out screen-change-before
    evidence $out screen-change-before
    if not (dock-running) { return }
    let original = dock-autohide
    if $original not-in ['absent' '0' '1'] { return }
    let areas = screen-areas
    if $areas == null { return }
    let screen = panel-screen $areas $before
    if $screen == null { return }
    let enabled = $original == '1'
    let written = ^defaults write $DOCK_DOMAIN autohide -bool (not $enabled) | complete
    if $written.exit_code != 0 { return }
    let killed = ^killall Dock | complete
    if $killed.exit_code != 0 {
        restore-dock $original
        return
    }
    let outcome = try {
        if (check-refit $out $before $screen) { 'skip' } else { 'done' }
    } catch {|error| $error }
    let restore_failure = try {
        restore-dock $original
        null
    } catch {|error| $error }
    if $restore_failure != null { error make $restore_failure }
    if $outcome == 'skip' { return }
    if $outcome != 'done' { error make $outcome }
}

def wait-long-list [out: path] {
    for _ in 1..20 {
        let rows = ad $out screen-change-rows find --app $DUPIN --name 'Windowed row 1' --exact --first
        if (has-match $rows) { return }
        let enable = ad $out screen-change-enable find --app $DUPIN --name 'Turn on E2E Sectioned List' --first
        if (has-match $enable) {
            press $out screen-change-turn-on return | ignore
        }
        sleep 500ms
    }
    error make {msg: 'The sectioned list did not appear'}
}

def panel-bounds [out: path, name: string]: nothing -> record {
    let snapshot = ad $out $name snapshot --app $DUPIN --include-bounds
    let windows = $snapshot.data?.tree?.children? | default [] | where role == dialog
    if ($windows | is-empty) {
        error make {msg: $'No panel window in ($name)'}
    }
    let panel = $windows | first
    if $panel.bounds? == null {
        error make {msg: $'No panel bounds in ($name)'}
    }
    $panel.bounds
}

def check-refit [out: path, panel: record, screen: record]: nothing -> bool {
    let after = wait-work-area $screen
    if $after == null { return true }
    let before = $screen.visible
    let width = $panel.width
    let left = {|visible| $visible.x + (($visible.width - $width) / 2.0 | math max 0.0) }
    let expected_x = (do $left $after) - (do $left $before)
    let expected_y = ($before.y - $after.y) - ($after.height - $before.height) / 2.0
    mut moved: any = null
    for _ in 1..20 {
        let current = panel-bounds $out screen-change-after
        let dx = $current.x - $panel.x
        let dy = $current.y - $panel.y
        if (($dx - $expected_x) | math abs) <= 2.0 and (($dy - $expected_y) | math abs) <= 2.0 {
            $moved = $current
            break
        }
        sleep 500ms
    }
    if $moved == null {
        error make {
            msg: $'The panel did not follow the work area: expected a move of ($expected_x), ($expected_y) from ($panel | to nuon)'
        }
    }
    if $after.height > $before.height and $moved.height < $panel.height {
        error make {
            msg: $'The panel shrank when its work area grew: ($panel.height) then ($moved.height)'
        }
    }
    if $after.height < $before.height and $moved.height > $panel.height {
        error make {
            msg: $'The panel grew when its work area shrank: ($panel.height) then ($moved.height)'
        }
    }
    evidence $out screen-change-after
    false
}

def wait-work-area [screen: record]: nothing -> any {
    let frame = $screen.frame
    let before = $screen.visible
    for _ in 1..30 {
        let areas = screen-areas
        if $areas != null {
            let now = $areas.screens
            | where {|candidate|
                ((($candidate.frame.x - $frame.x) | math abs) < 1.0
                and (($candidate.frame.y - $frame.y) | math abs) < 1.0
                and (($candidate.frame.width - $frame.width) | math abs) < 1.0
                and (($candidate.frame.height - $frame.height) | math abs) < 1.0)
            }
            | get 0?
            if $now != null {
                let visible = $now.visible
                if (
                    (($visible.x - $before.x) | math abs) >= 0.5
                    or (($visible.y - $before.y) | math abs) >= 0.5
                    or (($visible.width - $before.width) | math abs) >= 0.5
                    or (($visible.height - $before.height) | math abs) >= 0.5
                ) { return $visible }
            }
        }
        sleep 500ms
    }
    null
}

def panel-screen [areas: record, panel: record]: nothing -> any {
    let center_x = $panel.x + $panel.width / 2.0
    let center_y = $panel.y + $panel.height / 2.0
    $areas.screens
    | each {|screen|
        let top = $areas.primary - ($screen.frame.y + $screen.frame.height)
        $screen | insert top $top
    }
    | where {|screen|
        ($center_x >= $screen.frame.x
        and $center_x <= ($screen.frame.x + $screen.frame.width)
        and $center_y >= $screen.top
        and $center_y <= ($screen.top + $screen.frame.height))
    }
    | get 0?
}

def screen-areas []: nothing -> any {
    let script = 'ObjC.import("AppKit");
var screens = $.NSScreen.screens;
var primary = 0;
var list = [];
for (var i = 0; i < screens.count; i++) {
  var screen = screens.objectAtIndex(i);
  var frame = screen.frame;
  var visible = screen.visibleFrame;
  if (frame.origin.x == 0 && frame.origin.y == 0) { primary = frame.size.height; }
  list.push({
    frame: {x: frame.origin.x, y: frame.origin.y, width: frame.size.width, height: frame.size.height},
    visible: {x: visible.origin.x, y: visible.origin.y, width: visible.size.width, height: visible.size.height}
  });
}
JSON.stringify({primary: primary, screens: list});'
    let reply = ^osascript -l JavaScript -e $script | complete
    if $reply.exit_code != 0 { return null }
    try {
        $reply.stdout | from json
    } catch {
        null
    }
}

def dock-running []: nothing -> bool {
    (^pgrep -x Dock | complete).exit_code == 0
}

def dock-autohide []: nothing -> string {
    let reply = ^defaults read $DOCK_DOMAIN autohide | complete
    if $reply.exit_code != 0 { return 'absent' }
    $reply.stdout | str trim
}

def restore-dock [original: string] {
    let written = if $original == 'absent' {
        ^defaults delete $DOCK_DOMAIN autohide | complete
    } else {
        ^defaults write $DOCK_DOMAIN autohide -bool ($original == '1') | complete
    }
    if $written.exit_code != 0 {
        error make {msg: $'Could not restore Dock autohide: ($written.stderr)'}
    }
    let killed = ^killall Dock | complete
    if $killed.exit_code != 0 {
        error make {msg: $'Could not restart Dock: ($killed.stderr)'}
    }
}
