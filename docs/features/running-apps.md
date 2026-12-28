# Running apps

Dupin lists currently running apps and lets you hide, quit or force-quit them without switching to them, either from the Running Apps list or from any app's actions.

## Open it

Turn on **Running Apps** in Settings → Extensions, then type `quit` <kbd>Space</kbd> followed by part of an app's name or bundle ID (such as `quit sa` or `quit com.apple`). You can also find an app in the main search as usual and press <kbd>⌘K</kbd>.

## What you see

- Under `quit`, one row per Dock app showing its name, bundle ID and an **Active** tag for the frontmost app or **Hidden** for hidden apps. Background apps and Dupin itself aren't listed.
- The list as macOS reported it within the last 2 seconds; while the panel shows it, Dupin asks again and updates the rows.
- In the main search, **Hide**, **Quit** and **Force Quit…** appear after the app's own actions whenever that app is running.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/running-apps/list-dark.png" />
<img alt="quit and Space lists the running apps: Safari tagged Active, Notes, Music tagged Hidden, Preview and Finder, each with its bundle ID." src="../images/running-apps/list-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/running-apps/actions-dark.png" />
<img alt="⌘K on Notes in the main search lists Open, Reveal in Finder, Quick Look, Hide, Quit, Force Quit… and Send to…." src="../images/running-apps/actions-light.png" width="680" />
</picture>

## What you can do

<kbd>↩</kbd> quits the app; <kbd>→</kbd> or <kbd>⌘K</kbd> lists the rest:

| Key / action         | What it does                                                                                            |
| -------------------- | ------------------------------------------------------------------------------------------------------- |
| **Quit**             | Asks the app to quit (just like Quit in the Dock) and reports whether it exited                         |
| **Hide**             | Hides the app, just like pressing <kbd>⌘H</kbd> inside it                                               |
| **Force Quit…**      | Immediately terminates the app after confirmation, like macOS's Force Quit window; unsaved work is lost |
| **Reveal in Finder** | Shows the app selected in Finder                                                                        |

On an app row in the main search, **Hide**, **Quit** and **Force Quit…** work the same way.

Other keys: [Keys](../usage.md#keys).

## Notes

- Off by default.
- Requires no macOS permissions: Dupin asks apps to quit or hide the same way the Dock does, without needing Automation access.
- If an app prompts to save or refuses to quit, Dupin waits up to 2 seconds and reports that it didn't exit rather than blocking. Respond to the app, or use **Force Quit…**.
- Actions on an app row appear only while the app is running. Dupin checks this when you open the actions menu, so typing is never delayed.
- You can bind a [hotkey](./hotkeys.md#rows) to quit an app without opening the panel: set the command to `running-apps/` followed by the app's bundle ID, such as `running-apps/com.apple.Safari`.

## Configuration

Running Apps has no setting in `config.jsonc`. Turn it on or off in Settings → Extensions, or ahead of time in `extension-grants.toml` beside `config.jsonc` ([Declaring them with Nix](./extensions.md#declaring-them-with-nix)):

```toml
version = 1

[packages."bundled:running-apps"]
enabled = true
```

To hide an action from app rows, list it in `hide`; to reorder it, list it in `order`, just like any other app action ([Hide and order](./advanced.md#hide-and-order)):

```jsonc
{
	"advanced": {
		"kinds": {
			"app": {
				"hide": ["running-apps/quit_forcibly"],
				"order": ["open", "running-apps/quit"],
			},
		},
	},
}
```

| Action          | Name                         |
| --------------- | ---------------------------- |
| **Hide**        | `running-apps/hide`          |
| **Quit**        | `running-apps/quit`          |
| **Force Quit…** | `running-apps/quit_forcibly` |

```jsonc
{
	"bindings": {
		"ctrl+alt+q": { "target": "dupin", "command": "running-apps/com.apple.Safari" },
	},
}
```

<details>
<summary>Extension scopes</summary>

Running Apps holds three scopes, which Settings → Extensions lists with the extension:

| Scope          | Lets it                                                                       |
| -------------- | ----------------------------------------------------------------------------- |
| `apps:read`    | See which apps are running                                                    |
| `apps:control` | Hide, quit and force-quit running apps (restricted to user-triggered actions) |
| `rows:app`     | Receive the path of an app row when you choose Hide, Quit or Force Quit…      |

As a bundled extension, it holds all three scopes by default while unmodified; revoking any scope disables the corresponding behavior.

</details>

<details>
<summary>How it works and changing it</summary>

The list and actions are implemented in TypeScript in [`extensions/running-apps`](../../extensions/running-apps) using the [`apps` capability](./extension-permissions.md#apps). The actions on app rows are declared as [kind actions](./advanced.md#extensions) that Dupin composes by default.

To change it, eject it and edit the copy:

```sh
dupin ext eject running-apps
```

A modified copy is treated as a third-party extension without the bundled package's default grants, as described in [Overriding a built-in](./extensions.md#overriding-a-built-in).

</details>
