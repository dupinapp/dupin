# Using Dupin

For why Dupin works this way, see [Philosophy](./philosophy.md).

Dupin runs in the background with no Dock icon or menu bar item. Press its hotkey (⌘Space by default; see [Configuration](./configuration.md)) to show the panel, type, and press ↩. Press the hotkey again, Esc, or click outside the panel to hide it.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/usage/search-dark.png" />
<img alt="The Dupin panel with “ma” typed: Maps first, then the Search Apple Maps web search tagged with its maps keyword, then Mail, Magnifier, App Store and other apps." src="images/usage/search-light.png" width="680" />
</picture>

## Download

<div data-platform-download="">

[Download for macOS](https://dupin.app/download/) · [Linux (Experimental)](./linux.md)

</div>

## Keys

| Key                                     | In the panel                                                                  |
| --------------------------------------- | ----------------------------------------------------------------------------- |
| Hotkey                                  | Show or hide the panel                                                        |
| Type                                    | Fuzzy-search installed apps                                                   |
| Space on an empty query                 | Search files with Spotlight, by file and display name                         |
| `in` then Space                         | Search inside files with Spotlight, like Alfred's `in`                        |
| `define` or `d`, then Space             | Look up a word in macOS dictionaries                                          |
| `clip` then Space                       | Search clipboard history (when enabled)                                       |
| `emoji` then Space                      | Pick an emoji or symbol                                                       |
| `snap` then Space                       | List saved [snapshots](./features/snapshots.md)                               |
| `?`                                     | List every command and its keyword ([Keywords](./features/keywords.md))       |
| ⌫ on an empty query                     | Leave a folder or the current search mode                                     |
| `~/` or `/` in the main search          | Browse the folder at that path; `name/` enters a subfolder                    |
| ↑ ↓                                     | Move the selection                                                            |
| Tab at the end of an unselected input   | Complete the selected keyword, enter the selected command, or browse a folder |
| ↑ on an empty query, then ↑ ↓           | Recall earlier searches                                                       |
| ↩                                       | Open the app or file                                                          |
| ⌘↩                                      | Reveal the file in Finder                                                     |
| ⌘Y                                      | Preview the selected app or file with Quick Look                              |
| ⌘B                                      | Add the focused result to the selection or remove it                          |
| → at the end of the input, ⌘K or Ctrl+K | Show actions for the selected result; type to narrow them                     |
| Esc, or clicking outside                | Hide the panel                                                                |
| ⌘Q                                      | Quit Dupin                                                                    |
| ⌘,                                      | Open Settings                                                                 |

<details>
<summary>How search recall works</summary>

Completed searches are remembered for the current Dupin process whenever you clear the input, hide the panel or activate a result. On an empty input, pressing ↑ recalls the most recent query from the first row; pressing ↑ and ↓ steps through earlier queries and back to an empty input. In the main search, recall spans all modes and restores the mode each query belonged to, so a file search you just closed comes back as a file search. Inside any other mode, recall is limited to that mode's queries. Editing a recalled query returns to normal result selection. This history holds up to 100 queries and is separate from app-ranking history. Removing a mode, or making it private, drops its recall entries. [Pause Search History](./features/apps.md#pause-search-history) suspends recall until the panel closes.

</details>

## Select several results

Press ⌘B on each result you want, in order. A tick shows its position in the selection. Press ⌘K and type “selected” to see what you can copy, or “clear selection” to start again. Return on a search result still acts on that row alone.

- In file search, recent items, recent folders and folder browsing, collect files across queries and folders. Copy the files themselves, their paths or Markdown links to their local paths, one per line. A path with a line break can't be copied this way, so copy the files or their links instead.
- In clipboard history, select two or more text entries and choose **Merge selected clipboard text**. Dupin copies the full entries in order. Choose a new line, a space or a comma in **Settings → Search → Separate merged copies with**. Images and file entries cannot be merged.
- For other results with a direct Copy text action, select rows from one source in the current results and choose **Copy selected text**.

A selection holds up to 64 items. Closing the panel clears it, so a copy or merge that fails leaves it for you to change and try again. Leaving clipboard history clears its selection. A selection of other text results is cleared when the search changes, and also when its results refresh in the background.

## Features

- **Searching**: [Keywords](./features/keywords.md), [Apps](./features/apps.md), [Recent items](./features/recent-items.md), [Files](./features/files.md), [Folder browsing](./features/folder-browsing.md), [File actions](./features/file-actions.md), [Send to](./features/send-to.md), [Dictionary](./features/dictionary.md), [Web searches](./features/web-searches.md), [Maps](./features/maps.md), [Calculator](./features/calculator.md), [Calendar](./features/calendar.md), [Clipboard history](./features/clipboard.md), [Snippets](./features/snippets.md), [Emoji & Symbols](./features/emoji.md), [Snapshots](./features/snapshots.md)
- **Commands**: [Script commands](./features/scripts.md), [Hotkeys](./features/hotkeys.md), [Search selected text](./features/selected-text.md), [System commands](./features/system-commands.md)
- **The app**: [Settings](./features/settings.md), [Appearance](./features/appearance.md), [Permissions](./features/permissions.md), [Storage](./features/storage.md), [Sync](./features/sync.md), [Updates](./features/updates.md)
- **Extending**: [Extensions](./features/extensions.md), [Example extensions](./features/extensions.md#example-extensions), [Advanced composition](./features/advanced.md)
- **Scripts and agents**: [Command line](./features/cli.md), [MCP server](./features/mcp.md)
