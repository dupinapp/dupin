use driver.nu [
    DUPIN
    log-count
    poll
    press
    evidence
    type-text
    wait-for-log
]
use ../e2e-state.nu is-focused-query

export def extension-images-stage [out: path] {
    let log = $out | path join dupin.log
    let result = {|r| $r.ok }
    press $out extension-images-summon alt+space | ignore
    (poll
		$out
		extension-images-field
		{|r| is-focused-query $r '' }
		find --app $DUPIN --role textfield --first
	) | ignore
    type-text $out extension-images-query 'e2eimage svg' | ignore
    (poll
		$out
		extension-images-storage-consent
		$result
		find --app $DUPIN --name 'Allow E2E Image Output to' --first
	) | ignore
    press $out extension-images-allow-storage return | ignore
    (poll
		$out
		extension-images-row
		$result
		find --app $DUPIN --name 'SVG preview' --exact --first
	) | ignore
    sleep 500ms
    evidence $out extension-svg-preview

    press $out extension-images-copy return | ignore
    (poll
		$out
		extension-images-clipboard-consent
		$result
		find --app $DUPIN --name 'Allow E2E Image Output to' --first
	) | ignore
    press $out extension-images-allow-clipboard return | ignore
    (poll
		$out
		extension-images-row-after-consent
		$result
		find --app $DUPIN --name 'SVG preview' --exact --first
	) | ignore
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out extension-images-copy-svg return | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    let svg_on_clipboard = ^swift -e 'import AppKit; let types = NSPasteboard.general.types?.map { $0.rawValue } ?? []; print(types.contains("public.svg"))' | str trim
    if $svg_on_clipboard != 'true' {
        error make {msg: $'Expected public.svg on the pasteboard, got ($svg_on_clipboard)'}
    }
}
