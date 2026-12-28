# Telemetry

Official Dupin releases send one small anonymous usage ping per day so the project can see how many people use Dupin, which macOS versions they run, and how quickly releases are adopted. It is enabled by default after Dupin tells you about it, never sends anything you search, open or configure, and can be disabled with a single switch.

## Fully transparent

Every part of it is public, so you never have to take this page's word for it:

- **Client source**. The [policy](https://github.com/dupinapp/dupin/blob/main/crates/dupin/src/telemetry/policy.rs) decides whether and when to send. The [background worker](https://github.com/dupinapp/dupin/blob/main/crates/dupin/src/telemetry.rs) saves the attempt and sends the ping.
- **Server source**: the collector is a small Cloudflare Worker in [`telemetry/`](https://github.com/dupinapp/dupin/tree/main/telemetry) in the same repository, so you can read exactly what it validates and stores.
- **Public statistics**: the [usage dashboard](https://telemetry.dupin.app/) publishes daily aggregates, as does its [JSON endpoint](https://telemetry.dupin.app/v1/stats). Neither exposes any anonymous IDs.
- **One definition of the payload**: the ping is defined by the Rust [`Ping`](https://github.com/dupinapp/dupin/blob/main/crates/dupin-telemetry/src/lib.rs) type. The collector's validation schema is generated from it, and CI fails if the two disagree, so Dupin cannot quietly start sending an undocumented field.
- **Builds**: releases are built, signed and notarized by the public [package workflow](https://github.com/dupinapp/dupin/blob/main/.github/workflows/package.yml) on GitHub Actions, never on a developer's Mac.

## What is sent

For each stored anonymous ID, Dupin attempts at most one ping per UTC day. It sends this JSON document to `https://telemetry.dupin.app/v1/ping`:

```json
{
	"event": "dupin_daily_active",
	"anonymousId": "4fd4c40cb4140e0e8952ceb2b3502e07",
	"version": "0.4.0",
	"channel": "stable",
	"os": "macos 26",
	"arch": "aarch64"
}
```

| Field         | Meaning                                                                                                                                 |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `event`       | Always `dupin_daily_active`                                                                                                             |
| `anonymousId` | A random 128-bit value generated on your Mac, not derived from its hardware or anything else, kept in [encrypted storage](./storage.md) |
| `version`     | Dupin's version                                                                                                                         |
| `channel`     | `stable` or `nightly`                                                                                                                   |
| `os`          | `macos` and the major macOS version                                                                                                     |
| `arch`        | The CPU architecture                                                                                                                    |

That is the complete list. Dupin never sends what you type or search, the apps, files or results you open, your extensions, snippets, clipboard, settings or hotkeys, or any path or name from your Mac.

The ping is sent from a background thread, never from the panel or a keystroke, with a ten-second timeout. Dupin drops slow or failed requests without retrying. If the Mac's clock moves backwards, Dupin waits for a UTC day later than the last attempt before sending again.

## What is stored

The collector writes only the six fields above to its Cloudflare Analytics Engine dataset. It does not write IP addresses, headers or request metadata, and Workers Logs are disabled. Cloudflare handles the connection and therefore processes the source IP as part of operating its network. The persistent random ID lets the same installation be counted across days, making this pseudonymous measurement rather than untraceable data.

- **Individual pings** expire after Analytics Engine's three-month retention. Maintainers with account access can query them.
- **Daily totals** are computed once a day and retained: the number of distinct installations for that day and over the last 7 and 30 days, along with breakdowns by platform, version and channel. They contain no anonymous IDs.

## Public dashboard

The [dashboard](https://telemetry.dupin.app/) shows up to 90 completed UTC days of daily, weekly and monthly active installations, plus platform, version and channel splits. It reads only the stored daily totals: viewing it neither reads individual pings nor counts you. It loads no third-party scripts and no page analytics.

An active installation is a distinct random ID seen in the window, not a verified person: using multiple Macs, or turning telemetry off and back on, counts more than once, while opt-outs, blocked requests and failed sends reduce the count. Breakdowns keep the 20 largest groups per day. Totals are generated after 00:15 UTC; missing days appear as gaps.

## First-run notice

Nothing is sent before Dupin has told you:

- On a first run, the welcome in Settings has an **Anonymous usage ping** row that says what is sent, with **Details** (this page) and a switch to turn it off.
- If you used Dupin before telemetry existed, the panel shows a one-time notice the next time it opens.

The launch that shows the notice sends nothing, so you can turn it off before the first ping.

## Opting out

Any of the following disables telemetry immediately in the running launcher:

- **Settings → General → Advanced → Anonymous usage ping**: switch it off.
- In `config.jsonc`:

  ```jsonc
  {
  	"telemetry": false,
  }
  ```

  With Home Manager, `programs.dupin.settings.telemetry = false;` sets it, and Settings shows the row as managed by Nix.

- From a terminal, with Dupin running:

  ```sh
  dupin telemetry disable
  dupin telemetry enable
  dupin telemetry status # or just `dupin telemetry`; add --json for JSON
  ```

  These modify the same `telemetry` key as Settings, and `status` reports whether this build sends the ping and, if not, why.

- In Dupin's environment, set `DUPIN_TELEMETRY_DISABLED=1` or `DO_NOT_TRACK=1` (any value other than empty, `0` or `false` disables it). Settings then shows the switch off and names the variable that disabled it.

When the worker sees the setting turned off, it deletes the stored anonymous ID and the day of the last attempt. Turning telemetry back on after that starts a new installation, which can send a ping on the same day. If the stored state can't be read, nothing is sent. `telemetry` is a per-Mac setting: [Sync](./sync.md) never carries it.

## Builds that never send

Only release builds signed with Dupin's Developer ID by the release workflow include the collector's address (compiled in by `nix build .#dupin-release`). The following builds contain no collector address and never send anything:

- The Nix package (`nix build .#dupin`, `nix profile install`, the Home Manager module).
- `cargo run` and `cargo build`.
- A copy you package yourself with `just package` and an ad-hoc signature: it contains the address, but Dupin also requires a Developer ID signature, just like the [updater](./updates.md).

Settings labels these builds with "Never sent from this build".

## Configuration

| Key         | Default | Meaning                                                                                 |
| ----------- | ------- | --------------------------------------------------------------------------------------- |
| `telemetry` | `true`  | Whether an official release sends the anonymous daily usage ping; other builds never do |

| Variable                   | Effect                                              |
| -------------------------- | --------------------------------------------------- |
| `DUPIN_TELEMETRY_DISABLED` | Any value except empty, `0` or `false` turns it off |
| `DO_NOT_TRACK`             | The same, following the `DO_NOT_TRACK` convention   |
