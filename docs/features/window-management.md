# Window management

An [example extension](./extensions.md#example-extensions) that moves and resizes the front app's focused window to a half, a third, the full screen or the next display. It doesn't ship with Dupin; install it from [`examples/extensions/window-management`](../../examples/extensions/window-management). Dupin retains the `windows` capability it relies on, so any extension can arrange windows the same way.

## Install it

```sh
git clone https://github.com/dupinapp/dupin
dupin ext install ./dupin/examples/extensions/window-management
```

Then turn on the extensions folder and **Window Management** in Settings → Extensions, and type a command name such as `Left Half`, `Centre Third` or `Maximise` in the main search, or type `window` <kbd>Space</kbd> to list all commands.

## What it does

- **Left Half**, **Right Half**, **Top Half**, **Bottom Half**, **Left Third**, **Centre Third**, **Right Third**, **Maximise**, **Centre** and **Next Display**, each sized to the display's usable area (excluding the Dock and menu bar). `Center`, `Center Third` and `Maximize` also match the corresponding commands.
- <kbd>↩</kbd> arranges the focused window of the app that was in front when you opened the panel, then hides Dupin. A window spanning multiple displays is arranged on the display it overlaps most.
- It needs macOS Accessibility access along with the `windows:read` and `windows:arrange` scopes. The first command you run prompts for whichever permissions are missing. See the [package's README](../../examples/extensions/window-management/README.md) for how the extension is built.

You can bind a [hotkey](./hotkeys.md#rows) to arrange the front window without opening the panel. Set the command to `window-management/` followed by its ID: `left-half`, `right-half`, `top-half`, `bottom-half`, `left-third`, `centre-third`, `right-third`, `maximise`, `centre` or `next-display`.

```jsonc
{
	"bindings": {
		"ctrl+alt+l": { "target": "dupin", "command": "window-management/left-half" },
	},
}
```

Dupin still accepts the legacy `window_management` key that Settings previously wrote to `config.jsonc`. It ignores the key and omits it the next time it saves.
