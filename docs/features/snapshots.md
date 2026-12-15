# Snapshots

Snapshots save a finished calculation, search or extension view so you can read it again later.

## Open it

- <kbd>⇧⌘S</kbd> in the launcher: save the current view.
- <kbd>⇧⌘O</kbd> in the launcher, **Snapshots** in the Settings sidebar, or type `Snapshots` and choose its row: open Settings on the Snapshots page.
- `snap` <kbd>Space</kbd>: list saved snapshots in the launcher.

## What you see

- In the launcher, saved snapshots are listed newest first by title, along with when each was saved, its mode and its query.
- On the Snapshots page in Settings, the left side shows a search field and your saved snapshots, each with its title, kind (calculation, search or extension view) and how long ago it was saved. The right side displays the selected snapshot's saved content, including its visible result list, and available actions. The page title shows how many snapshots are saved out of the 100-snapshot limit.
- When no snapshots are saved, the page notes this and explains how to save one.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/snapshots/settings-dark.png" />
<img alt="Settings → Snapshots: a search field and four saved snapshots, each with its kind and when it was saved, beside the selected dictionary lookup's saved content and its Open in Panel, Copy and Delete buttons." src="../images/snapshots/settings-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/snapshots/list-dark.png" />
<img alt="Saved snapshots listed under a Snapshots chip, each with when it was saved, its mode and its query." src="../images/snapshots/list-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/snapshots/clip-dark.webp" />
<img alt="Typing snap and Space lists saved snapshots; ↓ selects one and → shows its actions." src="../images/snapshots/clip-light.webp" width="680" />
</picture>

## What you can do

In the `snap` list:

| Key / action  | What it does                                                                  |
| ------------- | ----------------------------------------------------------------------------- |
| Type          | Filter by title                                                               |
| <kbd>↩</kbd>  | Open the selected snapshot on the Snapshots page                              |
| <kbd>⌘↩</kbd> | Resume its search, as <kbd>⌘R</kbd> does, when its command is still available |

On the Snapshots page:

| Key / action                                      | What it does                                                                               |
| ------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Type in the search field                          | Filter by title, query and saved content                                                   |
| Click a title, or press <kbd>↑</kbd> <kbd>↓</kbd> | View the snapshot                                                                          |
| <kbd>⌘F</kbd>                                     | Focus the search field                                                                     |
| **Open in Panel**, <kbd>⌘R</kbd>                  | Run the original mode and query again in the launcher, when its command is still available |
| **Copy**                                          | Copy the saved content as plain text, one paragraph per result                             |
| **Delete…**                                       | Open a confirmation before removing the selected snapshot                                  |
| <kbd>Esc</kbd>                                    | Cancel a pending delete, or clear the search                                               |
| <kbd>⌘W</kbd>                                     | Close Settings                                                                             |

Other keys: [Keys](../usage.md#keys).

## Notes

- Nothing is captured automatically, and there is no telemetry.
- Snapshots hold what you typed and the results shown, so they are kept only in [encrypted storage](./storage.md) and stay on this Mac: they never sync.
- Storage accepts up to 100 entries, 512 KiB per entry and 8 MiB in total; a save that exceeds a limit reports an error and removes nothing.
- Viewing a snapshot never runs its saved actions. Editing the search field never deletes saved content.
- <kbd>⌘,</kbd> opens Settings on the last settings page you used, not on Snapshots; <kbd>⇧⌘O</kbd> opens Snapshots.
- Settings opens at 960 × 640 points the first time (or smaller if the screen requires it), and remembers its position and size thereafter. If a window was left on a disconnected display or is larger than the current screen, it is moved and resized to fit.

## Configuration

Snapshots have no dedicated settings. `snap` is the built-in keyword; you can also create an [alias](./keywords.md#aliases) for the `snapshots` command, or add a [binding](./hotkeys.md) to open the `snap` list directly.

<details>
<summary>Command line</summary>

```sh
dupin snapshots list --json    # saved snapshot metadata
dupin snapshots open [--id ID] # show Settings on the Snapshots page
dupin snapshots close          # close Settings if it shows the Snapshots page
```

The list returns the ID, saved time, mode, title and query, and flags storage problems or truncation. These commands leave the saved snapshots and usage-ranking history intact. Opening dismisses the launcher and may retain the completed query for in-memory recall. An active picker blocks opening.

The [MCP server](./mcp.md) exposes read-only `list_snapshots`, `read_snapshot` and `open_snapshot` tools over the same control socket, allowing a connected agent to read your saved snapshots.

</details>

<details>
<summary>How the list and resuming work</summary>

The `snap` list shares metadata with the Snapshots page and loads saved snapshots only if you enter the keyword before opening the page; the main search never reads them. See [Keywords](./keywords.md) for `snap` and other keywords.

A snapshot's kind reflects what it captured: a calculation comes from the calculator, an extension view comes from an extension command, and anything else is a search. Snapshots from removed extensions remain readable. Extension-specific JSON state is reserved in the format; current commands resume using their saved query.

</details>

<details>
<summary>Storage details</summary>

Snapshots are stored in the `snapshots` namespace, with one sealed record per snapshot. If the storage key can't be read or the snapshots were sealed with a different key, they remain untouched on disk, new saves are refused, and every Settings page explains why; nothing is ever written in plaintext instead. Any tampered record is dropped.

</details>
