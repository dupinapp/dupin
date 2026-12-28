# ccusage Daily

Install with `dupin ext install ./examples/extensions/ccusage`. Choose a trusted local `ccusage` executable when Dupin asks. It must support `claude daily --offline --json`, as ccusage 20.1.4 does, to report Claude Code usage only. Dupin runs it with a fixed `PATH` of `/usr/bin:/bin:/usr/sbin:/sbin`, without your shell PATH.

Type `ccusage ` to find a date and press Return to copy its token total and estimated USD cost.

The CLI processes local usage data with offline pricing. Dupin grants this package no log file access. Dates and totals come from the daily JSON report (up to 1 MiB) in the CLI’s reporting time zone. A missingPricing flag on any model marks that day’s cost as incomplete. Missing costs, empty reports and refusals are never shown as zero. The catalogue keeps up to 500 days for five minutes. A large history may exceed the host timeout.
