# Keywords

Typing a keyword at the start of the main search, followed by Space, enters that command's search.

## Open it

Type a keyword followed by <kbd>Space</kbd>, or type `?` alone to list all keywords.

| Keyword                                | Enters                                                         |
| -------------------------------------- | -------------------------------------------------------------- |
| `cal`                                  | [Calendar](./calendar.md)                                      |
| `define`, `d`                          | [Dictionary](./dictionary.md)                                  |
| `in`                                   | [File contents](./files.md)                                    |
| `clip`                                 | [Clipboard history](./clipboard.md)                            |
| `snip`                                 | [Snippets](./snippets.md)                                      |
| `emoji`                                | [Emoji & Symbols](./emoji.md)                                  |
| `snap`                                 | [Snapshots](./snapshots.md)                                    |
| `help`                                 | Dupin's links                                                  |
| An extension's keyword                 | That [extension](./extensions.md)                              |
| `g`, `gh` and other web search aliases | A [web search](./web-searches.md) using the query that follows |
| <kbd>Space</kbd> on an empty query     | [Files](./files.md)                                            |

## What you see

- As you type a keyword (or the start of one), the matching command appears as a row with the keyword and `␣` (Space) tagged at the end, such as **Calendar** `cal ␣`.
- A command with a [shortcut](#shortcuts) shows it as a tag after its keywords, such as **Clipboard** `clip ␣` `⇧⌘V`.
- Rows reached directly by a keyword or typed alias, such as web searches, also display it as a tag.
- Typing `?` lists every command, web search and the files search along with their keywords, aliases and icons (the same icon appears in the chip once entered).

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/keywords/typing-dark.png" />
<img alt="The panel with “ca” typed: the Calendar app first, then the Calendar search command tagged “cal ␣”, then Calculator, Contacts and other apps." src="../images/keywords/typing-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/keywords/list-dark.png" />
<img alt="The panel with “?” typed, listing commands with their keywords as tags: Calendar (cal), Clipboard History (clip, and its shortcut ⇧⌘V), Dictionary (d, define), Dupin (help), Emoji &amp; Symbols (emoji), File Contents (in), Files (Space) and web searches." src="../images/keywords/list-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/keywords/clip-dark.webp" />
<img alt="Typing ca shows the Calendar search command tagged cal; ↓ selects it and Tab enters Calendar search." src="../images/keywords/clip-light.webp" width="680" />
</picture>

## What you can do

| Key / action                                  | What it does                                                                                                             |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| Keyword, then <kbd>Space</kbd>                | Enter the command                                                                                                        |
| <kbd>↩</kbd> or <kbd>⇥</kbd> on a keyword row | Enter the command, just like typing the keyword and Space; for a web search, insert the alias and a space into the query |
| `?`, then choose a row                        | Enter that command                                                                                                       |

Other keys: [Keys](../usage.md#keys).

## Notes

- Keywords are case-sensitive when typed with Space. Keyword rows match case-insensitively, and pressing <kbd>↩</kbd> or <kbd>⇥</kbd> inserts them as configured.
- An empty query shows the usual default view.
- When you have no snippets, Snippets is neither suggested nor listed, though `snip` still opens it so you can add your first one ([Snippets](./snippets.md#adding-and-editing)).

<details>
<summary>Ranking of keyword rows</summary>

Keyword rows never push the best match down for short queries:

- An exact keyword of three or more characters, such as `cal` or `define`, leads the results.
- A shorter exact keyword, such as `d` or `in`, leads only when no other command's keyword starts with it (`g` does not, since `gh` also starts with `g`).
- A partial keyword, such as `ca` or `e`, appears after the first result, showing up to three commands (exact and shortest keywords first).
- A web search's alias already puts that search first, so no duplicate row is added.

A row's icon comes from a bundled extension or a package's [`dupin.icon`](./extension-manifest.md#icons).

</details>

## Configuration

### Aliases

`aliases` in `config.jsonc` maps a shorthand you type in the main search to its target:

```jsonc
{
	"aliases": {
		"c": "calendar", // c, then Space, enters Calendar search, as cal does
		"lookup": "dictionary",
		"wc": "word-count", // an extension, by its package name
		"ff": "app:org.mozilla.firefox", // typing ff shows Firefox first
		"goo": "web:g", // goo rust searches Google, as g rust does
		"dl": "file:~/Downloads", // typing dl shows the Downloads folder first
	},
}
```

| Target            | Reaches                                                                                                                                                                                           |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A command's name  | `files`, `contents`, `calendar`, `clipboard`, `dictionary`, `snippets`, `snapshots` or an extension's package name. Typing the alias followed by Space enters the command, just like its keyword. |
| `app:<bundle id>` | An installed app, such as `app:com.apple.Safari`. Typing the alias shows the app as the first result; ↩ opens it.                                                                                 |
| `web:<keyword>`   | A [web search](./web-searches.md) by its keyword. The alias accepts a query just like that keyword and is listed beside it.                                                                       |
| `file:<path>`     | A file or folder by an absolute or `~/` path. Typing the alias shows it as the first result; ↩ opens it.                                                                                          |

`dictionary_keywords` and `snippet_keywords` continue to work alongside any alias for the same command. With Home Manager, set aliases in `programs.dupin.settings.aliases`.

<details>
<summary>Alias rules</summary>

An alias must be 1 to 32 ASCII letters, digits, underscores or hyphens, and `config.jsonc` accepts up to 64 aliases. A malformed alias or target makes `config.jsonc` invalid (reporting the entry and what is wrong), and a reload keeps the previous configuration.

A well-formed alias that resolves to nothing is skipped with a notice, and Settings → Keywords explains why beside it: its keyword is already taken, its command's feature is off, its extension isn't installed or on, no web search answers to its keyword, or its app or file doesn't exist.

</details>

### Shortcuts

A global shortcut can reach anything a keyword reaches from any app. For a command or web search, it opens the panel directly in it (pressing it again hides the panel); for an app or file, it opens it directly. Record a shortcut in [Settings → Keywords](#settings) or with **Record Global Shortcut** in a row's actions (<kbd>⌘K</kbd>), or add a `"target": "dupin"` binding using the same target syntax as an alias (see [Hotkeys](./hotkeys.md#configuration)):

```jsonc
{
	"bindings": {
		"cmd+shift+v": { "target": "dupin", "command": "clipboard" },
		"alt+cmd+y": { "target": "dupin", "command": "web:yt" },
	},
}
```

**Record Global Shortcut** is offered for a command, web search, app, file, system command or a row an extension lists. Rows under recent items and recent folders don't offer it; find the same app or file by searching for it. It shows the row's current shortcut; press a new chord to replace it, <kbd>⌫</kbd> to clear it or <kbd>Esc</kbd> to cancel. A chord already in use is refused with a message naming what holds it. An app or file already bound as `app:<bundle id>` or `file:~/…` shows that shortcut, and changing it keeps the address as written. One with an [alias](#aliases) is bound by the alias's target, so Settings shows the same shortcut; any other is stored as `file:<absolute path>`. When `bindings` is set in a read-only `config.jsonc`, the row shows the shortcut and where it is set, and can't record.

The same `command` key can also target a single row, such as `system/sleep` or `running-apps/com.apple.Safari`, which the shortcut runs without showing the panel ([Hotkeys › Rows](./hotkeys.md#rows)).

### Who gets a keyword

Every keyword maps to a single command, web search, app or file. Dupin registers them in the following order, skipping any keyword that is already taken and showing a notice that names the setting to fix:

1. Built-in commands: `in`, as well as `cal` and `clip` while Calendar search and clipboard history are on.
2. `dictionary_keywords` and `snippet_keywords` in `config.jsonc`.
3. `snap` for snapshots.
4. Web search aliases, from `web_searches` or the defaults `g`, `gh`, `maps` and `yt`.
5. [Aliases](#aliases) in `aliases`.
6. Extension keywords, bundled extensions first, then the extensions folder in order.

As a result, an alias never overrides a keyword already claimed by a built-in command, `dictionary_keywords`, `snippet_keywords` or a web search, and an extension's keyword never overrides an alias. `dupin ext install` rejects packages whose keyword is already taken.

## Settings

Settings → Keywords lists every command, web search, app and file that a keyword reaches, with its keywords (aliases among them drawn more subtly), each extension with its keyword, and the system commands.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/keywords-dark.png" />
<img alt="Settings → Keywords, listing each command and web search with its keywords and each command's shortcut recorder, Clipboard's set to ⇧⌘V, the aliases section and the Dictionary and snippet keyword fields." src="../images/settings/keywords-light.png" width="760" />
</picture>

| Key / action                                             | What it does                                                           |
| -------------------------------------------------------- | ---------------------------------------------------------------------- |
| Click a row's shortcut or **Record**, then press a chord | Save it to `bindings`                                                  |
| <kbd>⌫</kbd> while recording, or **×** beside it         | Remove the shortcut                                                    |
| <kbd>Esc</kbd> while recording                           | Cancel                                                                 |
| **Remove** beside an alias                               | Delete the alias                                                       |
| The fields below the aliases                             | Add an alias                                                           |
| The last card                                            | Edit `dictionary_keywords` and `snippet_keywords`, separated by spaces |

<details>
<summary>Locked and refused shortcuts</summary>

- Each command, web search and aliased app or file has a shortcut recorder below its keywords, and each system command has one in the card below them.
- A chord already used by the panel, the selection hotkey, another binding or macOS is refused with a message naming what holds it.
- When `bindings` is set in a read-only `config.jsonc` (such as one Home Manager writes), the recorders are locked and say so. Otherwise, other keys in a read-only `config.jsonc` stay locked while shortcuts are saved with Dupin's own settings, as described in [Configuration](../configuration.md).
- Each alias shows its target and, if it is left out, the reason why.
- Any key set in a read-only `config.jsonc`, such as one Home Manager writes, is shown as locked.

</details>
