# Tutorial

Five minutes with Dupin, from your first search to your own shortcuts.

## Open an app

Press ⌘Space, type a few letters of an app's name and press ↩.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/tutorial/apps-dark.webp" />
<img alt="Typing “maps” narrows the apps to Maps; ⌘K then shows its actions: Open, Reveal in Finder, Quick Look and Send to." src="images/tutorial/apps-light.webp" width="680" />
</picture>

⌘K shows what else you can do with the selected row. Esc, or ⌘Space again, hides the panel. Dupin learns what you pick, so the same letters find it first next time.

## Find a file

With nothing typed, the panel starts empty. Turn on Settings → Search → **Show recent items** to list recently opened items instead ([Recent items](./features/recent-items.md)). Pressing Tab on a folder opens it, and typing filters its contents.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/tutorial/files-dark.webp" />
<img alt="Recent items with the Reports folder first; Tab lists the folder, and typing “ann” leaves Annual report 2026.pdf." src="images/tutorial/files-light.webp" width="680" />
</picture>

Press Space on an empty query to search all files by name with Spotlight, or type `in` followed by Space to search inside files. Press ↩ to open a file and ⌘↩ to reveal it in Finder.

To preview without opening, press ⌘Y on a file or app: Quick Look opens it, and Esc returns you to the list with your search and selection intact ([File actions](./features/file-actions.md)).

## Use a keyword

Type a keyword followed by Space to enter a command:

| Type            | What you get                                                                                                    |
| --------------- | --------------------------------------------------------------------------------------------------------------- |
| `d serendipity` | The word's entry in the macOS dictionaries                                                                      |
| `cal`, Space    | Your upcoming events, once Calendar search is enabled in Settings → Search ([Calendar](./features/calendar.md)) |
| `clip`, Space   | Your clipboard history, once enabled in Settings → Search ([Clipboard](./features/clipboard.md))                |
| `g rust`        | A Google search for “rust” ([Web searches](./features/web-searches.md))                                         |

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/tutorial/dictionary-dark.webp" />
<img alt="Typing “d” and Space enters the Define mode; typing “serendipity” shows its pronunciation, meaning and origin." src="images/tutorial/dictionary-light.webp" width="680" />
</picture>

Press ⌫ on an empty query to leave the command.

## See every keyword

Type `?`, then pick any command to enter it.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/tutorial/keywords-dark.webp" />
<img alt="Typing “?” lists every command with its keywords as tags: Dictionary (d, define), Dupin (help), Emoji &amp; Symbols (emoji), File Contents (in), Files (Space) and web searches; ↓ moves through them." src="images/tutorial/keywords-light.webp" width="680" />
</picture>

## Make it yours

Press ⌘, to open Settings, or launch Dupin again while it's already running (from Dupin's own app row, Finder or Spotlight). Every setting also lives in `~/.config/dupin/config.jsonc` ([Configuration](./configuration.md)). Add your own shorthands with `aliases`:

```jsonc
{
	"aliases": {
		"c": "calendar", // c, then Space, enters Calendar search
		"ff": "app:org.mozilla.firefox", // ff shows Firefox first
	},
}
```

You can also assign a global shortcut to any command with `bindings` (here, ⇧⌘V for clipboard history), or record one in Settings → Keywords:

```jsonc
{
	"bindings": {
		"cmd+shift+v": { "target": "dupin", "command": "clipboard" },
	},
}
```

## Next

- [Using Dupin](./usage.md): every key in the panel
- [Keywords](./features/keywords.md) and [Hotkeys](./features/hotkeys.md)
- [Extensions](./features/extensions.md): write your own in TypeScript
- [Philosophy](./philosophy.md): why Dupin works the way it does
