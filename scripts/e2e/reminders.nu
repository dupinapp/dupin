use driver.nu [
    DUPIN
    ad
    log-count
    poll
    press
    evidence
    type-text
    wait-for-log
]
use ../e2e-state.nu [has-match is-focused-query]

# The Reminders example, turned on with its keyword, asks to read reminders. The stage stops at
# that request and never allows it: on a runner whose Dupin macOS already lets read reminders,
# allowing would list real ones into the recording and snapshots. What a read returns is shown by
# the example's fixtures instead.
export def reminders-stage [out: path] {
    let log = $out | path join dupin.log
    let found = {|r| $r.ok and $r.data?.match?.ref_id? != null }
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out reminders-close-previous escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
    press $out reminders-summon alt+space | ignore
    (poll
		$out
		reminders-field
		{|r| is-focused-query $r '' }
		find --app $DUPIN --role textfield --first
	) | ignore
    type-text $out reminders-keyword 'rem ' | ignore
    (poll
		$out
		reminders-enable
		$found
		find --app $DUPIN --name 'Turn on Reminders' --first
	) | ignore
    press $out reminders-turn-on return | ignore
    (poll
		$out
		reminders-read-consent
		{|r| has-match $r }
		find --app $DUPIN --name "Allow Reminders to read your reminders that aren't completed?" --exact --first
	) | ignore
    sleep 500ms
    evidence $out reminders-read-consent
    let closed = log-count $log 'dupin-trace: panel closed '
    press $out reminders-close escape | ignore
    wait-for-log --after $closed $log 'dupin-trace: panel closed '
}
