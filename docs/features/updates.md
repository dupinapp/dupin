# Updates

Release builds (from the Homebrew cask or a zip from GitHub Releases) check their channel every six hours and install newer builds automatically.

## Open it

Open **Settings → Updates** (<kbd>⌘,</kbd> in the panel). A build from Nix or `cargo run` has no Updates page.

## What you see

- The running version.
- What the updater is doing: **Checking…**, **Downloading…**, **Update ready**, or **Update available**.
- The **Install updates automatically** switch.

## What you can do

| Key / action                         | What it does                                                                                                                          |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------- |
| **Install updates automatically**    | Sets [`auto_update`](#configuration); turning it off stops the automatic six-hourly checks                                            |
| **Check for Updates**                | Checks immediately, even with `"auto_update": false`                                                                                  |
| **Restart to Update**                | Installs a downloaded update now                                                                                                      |
| **Download**                         | In "Download only" mode, opens the download for the newer build instead of installing it                                              |
| <kbd>⌘Q</kbd> in the panel           | Quits Dupin; any downloaded update is installed for the next launch                                                                   |
| **Update Dupin** in the main search  | Restarts into a downloaded update, or checks now and reports the outcome in the launcher; see [System commands](./system-commands.md) |
| **Restart Dupin** in the main search | Relaunches Dupin                                                                                                                      |

## Notes

- Stable follows tagged releases; nightly follows the `nightly` prerelease.
- Even without **Restart to Update**, Dupin automatically restarts into a downloaded update when the panel hides with Settings closed and nothing it opened is still starting.
- If Settings shows "Download only", move Dupin to `/Applications` or `~/Applications` so it can update itself.
- `~/Library/Logs/Dupin/dupin.log` records each update and each failed check.
- Builds from Nix or `cargo run` never update themselves; update them through Nix. Set `DUPIN_DISABLE_UPDATES=1` in Dupin's environment to disable the updater for a single launch.

## Configuration

```jsonc
{
	"auto_update": true, // whether a release build checks for and installs its channel's updates by itself
}
```

| Key           | Default | Meaning                                                                              |
| ------------- | ------- | ------------------------------------------------------------------------------------ |
| `auto_update` | `true`  | Whether a release build checks for and installs updates on its channel automatically |

<details>
<summary>How it installs</summary>

Dupin downloads the update into a hidden `.Dupin-update-` folder beside the app and keeps it only if it is signed with the same Developer ID as the running app and passes Gatekeeper. The installed app remains untouched until Dupin restarts into the update (when the panel hides with Settings closed and nothing it opened is still starting) or until you quit with ⌘Q, which installs it for the next launch. Either way, the two app bundles swap places atomically so the app is never missing, and the next launch removes the old bundle.

</details>

<details>
<summary>Download only</summary>

When Dupin cannot replace its own app bundle (its folder is not writable by you, or macOS runs it from a translocated copy because it was not moved out of Downloads), it only checks for updates: Settings shows "Download only" and offers a **Download** link to the newer build instead of installing it.

</details>
