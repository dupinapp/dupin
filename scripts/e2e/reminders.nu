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
use ../e2e-state.nu is-focused-query

# The Reminders example asks to read reminders, and once allowed, for macOS Reminders access,
# which only Request Access asks macOS for. The runner never answers macOS's prompt, so the stage
# stops at the row that offers it; a runner already allowed lists its reminders instead.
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
		$found
		find --app $DUPIN --name "Allow Reminders to read your reminders that aren't completed?" --exact --first
	) | ignore
    evidence $out reminders-read-consent
    press $out reminders-allow-read return | ignore
    let answered = {|r|
        if not $r.ok { return false }
        let macos = ad $out reminders-macos-access find --app $DUPIN --name "macOS hasn't allowed Dupin Reminders yet" --first
        let listed = ad $out reminders-listed find --app $DUPIN --role statictext --name 'No Due Date' --first
        let empty = ad $out reminders-empty find --app $DUPIN --name 'No results' --first
        [$macos $listed $empty] | any {|reply| $reply.data?.match? != null }
    }
    poll $out reminders-after-consent $answered find --app $DUPIN --role textfield --first | ignore
    sleep 500ms
    evidence $out reminders-after-consent
    press $out reminders-close escape | ignore
}
