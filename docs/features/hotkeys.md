# Hotkeys

Global shortcuts show the panel, open one of Dupin's commands or web searches, run a system command or an extension's command, launch an app, or run a shell command or script from any app.

## Open it

Press the shortcut from any app: <kbd>⌘Space</kbd> for the panel by default, or any shortcut you set in [`bindings`](#configuration) or Settings → Keywords.

## What you see

- A Dupin binding for a command or web search opens the panel directly in it, such as clipboard history for <kbd>⇧⌘V</kbd>, regardless of what it showed before.
- A Dupin binding for a row, such as **Sleep** or Running Apps' **Quit** for a specific app, runs immediately, as choosing it does, without showing the panel. The panel only appears if the row displays a message, asks for confirmation or opens something to choose from.
- In `?` and as you type, a command's row shows its shortcut beside its keywords.
- Settings → General lists the configured bindings.

## What you can do

| Key / action                         | What it does                                                                                                      |
| ------------------------------------ | ----------------------------------------------------------------------------------------------------------------- |
| The panel hotkey (<kbd>⌘Space</kbd>) | Show or hide the panel                                                                                            |
| A `dupin` binding to a command       | Show the panel in that command, optionally with a query typed; press again while it shows that command to hide it |
| A `dupin` binding to a web search    | Show the main search with the web search's keyword and the query typed; press again to hide it                    |
| A `dupin` binding to a row           | Run the row at once, as <kbd>↩</kbd> on it does                                                                   |
| A `dupin` binding to an app or file  | Open it, as <kbd>↩</kbd> on its alias's row does                                                                  |
| An `app` binding                     | Launch the app or bring it to the front; with `"hide_if_frontmost": true`, hide it if it is already frontmost     |
| A `command` binding                  | Run a shell command line silently in the background, such as a CLI                                                |
| A `script` binding                   | Run a [script command](./scripts.md#hotkeys) with optional arguments                                              |

Other keys: [Keys](../usage.md#keys).

## Notes

- macOS delivers a shortcut to only one app, so [free the hotkey](#freeing-the-hotkey) elsewhere first; ⌘Space belongs to Spotlight by default.
- Each shortcut must be distinct from the panel shortcut, the selection shortcut and other bindings. Dupin reports conflicts, unavailable commands and invalid script bindings in Settings and in the panel.
- If a binding's command is unavailable, because its feature is off, no enabled extension has that package name, no web search answers to its keyword, or its system command needs **System Command Automation** or isn't in this build, the binding is skipped with a notice naming it, while the rest of the configuration still applies. Turning on the feature, extension or setting makes the shortcut work without a restart.
- Restart, Shut Down, Log Out and Empty Trash never run directly from a shortcut: instead, the shortcut shows their row in the main search, and pressing <kbd>↩</kbd> asks for confirmation as usual. Similarly, an extension row that asks first or opens a list or view shows its package's command with the row's title typed in.
- Extension rows are looked up when you press the shortcut, so if a package no longer lists that row, Dupin reports it at that time.
- When an extension row needs permissions its package doesn't have yet (such as an unapproved scope or Accessibility access), the shortcut opens the panel in that package's command with the permission request above the results. Allowing it within two minutes of the press runs the row; **Deny** drops it.
- Up to four shell commands can run at a time.
- Edits reload automatically.

## Configuration

```jsonc
{
	"hotkey": "cmd+space", // modifiers cmd, alt, ctrl, shift, joined with + to a key
}
```

`hotkey` and `selection_hotkey` also take a modifier tapped twice, written as the same modifier joined with + to itself: `"ctrl+ctrl"`, `"alt+alt"`, `"shift+shift"` or `"cmd+cmd"`, or one side only, such as `"right_alt+right_alt"` or `"left_shift+left_shift"`. Two different modifiers, such as `"ctrl+right_ctrl"`, are not a double tap. `bindings`, `up_key` and `down_key` take only chords. The second press has to come within 350 ms of releasing the first, with no other key pressed and no other modifier held in between. In another app, Dupin sees the other key only with Accessibility or Input Monitoring access: without either, ⌃A then ⌃E typed quickly counts as <kbd>⌃⌃</kbd>, so Settings → Permissions lists double-tap hotkeys under Accessibility. The two can't share a modifier, so `"ctrl+ctrl"` with `"left_ctrl+left_ctrl"` is refused. Set a double tap in `config.jsonc`: the Settings recorder records only chords. It shows a double tap as <kbd>⌃⌃</kbd>; recording a chord replaces it and Clear removes it.

An empty `hotkey` disables the panel shortcut. Add an entry to `bindings`, keyed by its chord, for each additional shortcut:

| `target`    | Keys                                      | Meaning                                                                                                                                                                                    |
| ----------- | ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `"dupin"`   | `command`, optional `query`               | Any target an [alias](./keywords.md#aliases) can reach (using the same syntax), or a single [row](#rows) written as `<command>/<row>`; `query` pre-fills a command's or web search's input |
| `"app"`     | `bundle_id`, optional `hide_if_frontmost` | An app by its macOS bundle identifier; `hide_if_frontmost` defaults to `false`                                                                                                             |
| `"command"` | `command`                                 | A shell command line                                                                                                                                                                       |
| `"script"`  | `script`, optional `args`                 | A [script](./scripts.md#hotkeys) by its executable's filename, including its extension, with an array of arguments                                                                         |

```jsonc
{
	"bindings": {
		"cmd+shift+v": {
			"target": "dupin",
			"command": "clipboard", // ⇧⌘V opens clipboard history
		},
		"alt+cmd+d": {
			"target": "dupin",
			"command": "dictionary",
			"query": "serendipity", // optional: typed into the command's search
		},
		"alt+cmd+s": {
			"target": "dupin",
			"command": "system/sleep", // ⌥⌘S puts the Mac to sleep
		},
		"ctrl+alt+q": {
			"target": "dupin",
			"command": "running-apps/com.apple.Safari", // an extension's row, by its package and ID
		},
		"alt+cmd+y": {
			"target": "dupin",
			"command": "web:yt", // the YouTube search, ready for a query
		},
		"ctrl+alt+c": {
			"target": "app",
			"bundle_id": "com.apple.calculator",
			"hide_if_frontmost": true, // optional, defaults to false
		},
		"alt+cmd+g": {
			"target": "command",
			"command": "say 'Back to work'",
		},
		"alt+cmd+t": {
			"target": "script",
			"script": "echo-message.sh",
			"args": ["Hello from Dupin"],
		},
	},
}
```

Settings → Keywords records Dupin bindings for its commands, web searches, aliased apps and files, and system commands (see [Keywords › Settings](./keywords.md#settings)).

### Rows

| `command`         | Runs                                                                                                                                                                                        |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `system/<row>`    | A [system command](./system-commands.md): `sleep`, `lock-screen`, `sleep-displays`, `toggle-dark-mode`, `restart`, `shut-down`, `log-out`, `empty-trash`, `restart-dupin` or `update-dupin` |
| `<package>/<row>` | The row an extension's `items()` catalogue lists with that `id`, such as `running-apps/com.apple.Safari`, which quits Safari; see [Running apps](./running-apps.md)                         |

A system command's row is its title in lowercase with hyphens for spaces. An extension's row ID is the `id` its [`items()`](./extension-api.md#itemsctx) gives it; a package with only `search` has no rows to bind. The rows of a built-in command, such as clipboard entries or calendar events, can't be bound.

> [!TIP]
> To open the panel in one of Dupin's commands, use a `dupin` binding rather than a shell command: one such as `dupin open --query 'clip '` starts a shell and the CLI on every press and takes one of the four command slots.

<details>
<summary>Dupin bindings</summary>

The panel opens the command immediately without spawning a process. Pressing the shortcut again while the panel shows that command hides it, just like the panel hotkey.

A command name must contain only lowercase letters, digits and hyphens; a row ID after the slash must be 1 to 256 bytes on a single line; and a query must be at most 1024 bytes on a single line. Anything else makes `config.jsonc` invalid. Setting `query` alongside a row, app or file makes the configuration fail to apply, with a message naming the shortcut.

</details>

<details>
<summary>Shell commands</summary>

Dupin runs commands in the background from your home directory using `$SHELL -lc` (with `/bin/zsh` as the fallback). Standard input is closed. Successful commands run silently. On failure, Dupin shows a notice with the error or exit status and up to four lines from the end of stderr. Up to four commands can run at a time.

Commands run until they exit or Dupin quits or relaunches. Automatic updates can restart Dupin while commands are running. If all four slots are in use, wait for a command to finish or quit and reopen Dupin to clear the slots. A background job can keep running after its shell exits, which frees the command slot. Redirect that job's standard error if it needs to keep writing after Dupin quits.

</details>

<details>
<summary>Home Manager</summary>

Declare bindings in `programs.dupin.settings.bindings`:

```nix
programs.dupin.settings.bindings."cmd+shift+v" = {
  target = "dupin";
  command = "clipboard";
};
```

`bindings` is then set in a read-only `config.jsonc`, so Settings shows the shortcut recorders on the Keywords page as locked (**Managed by Nix**). If a script is missing, unavailable or has invalid arguments, Dupin skips that binding and applies the rest of the configuration. Fixing the script or binding makes the shortcut work automatically.

</details>

## Freeing the hotkey

macOS delivers a shortcut to only one app, so free Dupin's hotkey elsewhere first. For the default ⌘Space:

1. Turn off Spotlight's shortcut: System Settings → Keyboard → Keyboard Shortcuts… → Spotlight → untick "Show Spotlight search".
2. Remove ⌘Space from any other launcher that uses it, such as Raycast (Settings → General → Raycast Hotkey) or Alfred.

⌃Space is macOS's "Select the previous input source" shortcut (System Settings → Keyboard → Keyboard Shortcuts… → Input Sources), so free it there before using it.

<details>
<summary>When the hotkey is taken</summary>

If the hotkey can't be registered, Dupin doesn't fail silently. It:

- writes the reason to stderr and to `~/Library/Logs/Dupin/dupin.log`, where Console.app shows it;
- posts a notification, when it runs as the bundled app;
- opens the panel with the message, since it has no other window.

It also identifies any macOS shortcut that claims the same keys (such as Spotlight's), which registers without an error but would intercept the shortcut first.

One case can't be detected: another app holding the shortcut through a non-exclusive registration, as Raycast and Alfred can. macOS accepts both registrations and delivers the shortcut to only one of them, which is why step 2 above matters.

</details>
