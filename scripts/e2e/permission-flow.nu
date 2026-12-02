use driver.nu [
    DUPIN
    ad
    evidence
    poll
    press
    type-text
]
use ../e2e-state.nu [is-focused-query]

export def permission-flow-stage [out: path] {
    let ready = {|r| $r.ok and $r.data?.match?.ref_id? != null }
    let found = {|r| $r.ok and $r.data?.match? != null }

    press $out permission-flow-open alt+space | ignore
    (poll
		$out
		permission-flow-query-field
		{|r| is-focused-query $r '' }
		find --app $DUPIN --role textfield --first
	) | ignore
    type-text $out permission-flow-query 'e2epermissions probe' | ignore
    (poll
		$out
		permission-flow-turn-on
		$found
		find --app $DUPIN --name 'Turn on E2E Permission Flow' --first
	) | ignore
    evidence $out permission-flow-turn-on

    press $out permission-flow-enable return | ignore
    (poll
		$out
		permission-flow-storage-consent
		$ready
		find --app $DUPIN --name 'keep up to 4096 bytes of encrypted data' --first
	) | ignore
    evidence $out permission-flow-storage-consent

    # The same query must continue automatically after the first grant and show the next scope.
    press $out permission-flow-allow-storage return | ignore
    (poll
		$out
		permission-flow-context-consent
		$ready
		find --app $DUPIN --name 'see which app you were using when Dupin opened' --first
	) | ignore
    evidence $out permission-flow-context-consent

    press $out permission-flow-allow-context return | ignore
    (poll
		$out
		permission-flow-result
		$found
		find --app $DUPIN --role statictext --name 'Permissions Ready' --exact --first
	) | ignore
    evidence $out permission-flow-ready
}
