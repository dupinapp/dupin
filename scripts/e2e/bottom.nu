use driver.nu [
    DUPIN
    ad
    poll
    press
    evidence
    type-text
    wait-for-log
    log-count
]
use ../e2e-state.nu [has-match is-focused-match is-focused-query]

# With `position = "bottom"`, the panel grows upwards from its field as results arrive: the field
# and the panel's bottom edge stay where they opened.
export def bottom-stage [out: path] {
    let log = $out | path join dupin.log
    let config = $out | path join config dupin config.toml
    let original = open --raw $config

    let closed = log-count $log 'dupin-trace: panel closed '
    press $out bottom-hide escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    let applied = log-count $log 'dupin-trace: config applied position=Bottom'
    $"($original)position = \"bottom\"\n" | save --force $config
    wait-for-log --after $applied $log 'dupin-trace: config applied position=Bottom'

    press $out bottom-summon alt+space | ignore
    poll $out bottom-field {|r| is-focused-match $r } find --app $DUPIN --role textfield --first | ignore
    sleep 500ms
    let opened = panel-frame $out bottom-opened
    evidence $out bottom-opened

    type-text $out bottom-type calculator | ignore
    poll $out bottom-result {|r| has-match $r } find --app $DUPIN --name 'Calculator /System/Applications' --exact --first | ignore
    # Past the resize spring.
    sleep 1sec
    let grown = panel-frame $out bottom-grown
    evidence $out bottom-grown
    if $grown.panel.height <= $opened.panel.height {
        error make {
            msg: $'The bottom panel did not grow with its results: ($opened.panel.height) then ($grown.panel.height)'
        }
    }
    let bottom = {|frame| $frame.panel.y + $frame.panel.height }
    if ((do $bottom $grown) - (do $bottom $opened) | math abs) > 1 or (($grown.field.y - $opened.field.y) | math abs) > 1 {
        error make {
            msg: $'The bottom panel moved its field or bottom edge: ($opened | to nuon) then ($grown | to nuon)'
        }
    }

    let closed = log-count $log 'dupin-trace: panel closed '
    press $out bottom-close escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    let restored = log-count $log 'dupin-trace: config applied position=Top'
    $original | save --force $config
    wait-for-log --after $restored $log 'dupin-trace: config applied position=Top'
    press $out bottom-resummon alt+space | ignore
    poll $out bottom-refocused {|r| is-focused-match $r } find --app $DUPIN --role textfield --first | ignore
    # The next stage types into the field it left empty.
    press $out bottom-clear cmd+a backspace | ignore
    poll $out bottom-restored {|r| is-focused-query $r '' } find --app $DUPIN --role textfield --first | ignore
}

# The panel window's and the query field's bounds, in screen points.
def panel-frame [out: path, name: string]: nothing -> record {
    let snapshot = ad $out $name snapshot --app $DUPIN --include-bounds
    let windows = $snapshot.data?.tree?.children? | default [] | where role == dialog
    if ($windows | is-empty) {
        error make {msg: $'No panel window in ($name)'}
    }
    let panel = $windows | first
    let field = find-role $panel textfield
    if $field == null {
        error make {msg: $'No query field in ($name)'}
    }
    {panel: $panel.bounds, field: $field.bounds}
}

def find-role [node: record, role: string]: nothing -> any {
    if $node.role? == $role {
        return $node
    }
    for child in ($node.children? | default []) {
        let found = find-role $child $role
        if $found != null {
            return $found
        }
    }
    null
}
