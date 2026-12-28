# Settings

Settings is Dupin's preferences window. The panel also finds macOS settings panes alongside apps.

## Open it

Press <kbd>⌘,</kbd> in the panel, or type `dupin settings` and press <kbd>↩</kbd>. See [Keys](../usage.md#keys).

## What you see

- A sidebar of pages: General, Search, Keywords, Snippets, Snapshots, Appearance, Permissions, Sync, Updates and more.
- **Search settings** sits at the top of the sidebar.
- At the bottom of the sidebar: **Show Welcome** and **Acknowledgements**.
- At the bottom of General, **Advanced** groups settings you rarely change: System Command Automation, the anonymous usage ping, Relaunch and Configuration.
- Rows set by a read-only `config.jsonc` are locked and marked **Managed by Nix** or **Set in config.jsonc**.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/general-dark.png" />
<img alt="Settings → General: hotkey, selection hotkey, display, position, rows, input source and launch at login, with Advanced collapsed below them and the pages in the sidebar." src="../images/settings/general-light.png" width="760" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/search-dark.png" />
<img alt="Settings → Search: switches for the calculator, currency conversion, recent items, calendar search, clipboard history and snippet pasting." src="../images/settings/search-light.png" width="760" />
</picture>

## What you can do

| Key / action                                                   | What it does                                                                                                                                                                            |
| -------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| <kbd>⌘,</kbd> in the panel                                     | Opens Settings                                                                                                                                                                          |
| Type a pane's name, such as `bluetooth`, then <kbd>↩</kbd>     | Opens that pane in System Settings                                                                                                                                                      |
| **Search settings** / <kbd>⌘F</kbd>                            | Focuses **Search settings**. On Snapshots and Extensions, <kbd>⌘F</kbd> focuses the page's own search when available; press <kbd>Tab</kbd> or click to reach the sidebar field.         |
| <kbd>↑</kbd> / <kbd>↓</kbd>, <kbd>Return</kbd>, <kbd>Esc</kbd> | In settings search: select a result, jump to it, or clear the query.                                                                                                                    |
| Settings → Keywords                                            | Lists every keyword, lets you record a [shortcut](./keywords.md#shortcuts) for each command, and edits your [aliases](./keywords.md#aliases) and the Dictionary and snippet keywords    |
| Settings → Snippets                                            | Lists every [snippet](./snippets.md#adding-and-editing), lets you add, edit and delete snippets stored in Dupin, and shows read-only snippets from `config.jsonc`                       |
| **Rows**                                                       | Sets how many result rows the panel shows before scrolling, or **Auto**; **Use N** picks the recommended count for the display the panel opens on. See [Rows](../configuration.md#rows) |
| General → **Up key / Down key**                                | Records a chord that acts as <kbd>↑</kbd> or <kbd>↓</kbd> in lists; see [Up and down keys](../configuration.md#up-and-down-keys)                                                        |
| **Launch at login**                                            | Starts Dupin at login; see [Launch at login](#launch-at-login)                                                                                                                          |
| **Anonymous usage ping**                                       | Turns off the daily anonymous ping sent by official releases; **Details** opens [Telemetry](./telemetry.md)                                                                             |
| **Relaunch**                                                   | Restarts Dupin, installing a staged update first                                                                                                                                        |
| General → Advanced → Configuration → **Open file**             | Opens `config.jsonc` in its default editor                                                                                                                                              |
| General → Advanced → Configuration → **Open folder**           | Reveals the configuration folder (containing `extensions/` and `shaders/`) in Finder, creating it first if needed                                                                       |
| <kbd>⌘Z</kbd> / <kbd>⇧⌘Z</kbd>, or **Undo …** / **Redo …**     | Undoes or redoes a change to one of the [settings that can be undone](#undo)                                                                                                            |
| **Show Welcome**                                               | Reopens the [first-run](#first-run) welcome                                                                                                                                             |
| **Acknowledgements**                                           | Opens the licences and copyright notices for the open-source code and data Dupin includes                                                                                               |

## Notes

- Settings saves changes to `config.jsonc` when it is writable. With a read-only file, other edits are saved in Dupin's [encrypted storage](./storage.md); see [Configuration](../configuration.md) for paths and precedence.
- Search settings matches names and related terms across pages without changing their values. Personal snippet text and Sync passphrases are not searchable.
- Searching for a macOS settings pane in the launcher does not open it until you choose it.

## Undo

<kbd>⌘Z</kbd> in Settings puts back the last setting you changed there, and <kbd>⇧⌘Z</kbd> applies it again. The **Undo …** and **Redo …** buttons at the bottom of the sidebar name what they will change, and are reached with <kbd>Tab</kbd>. Repeat <kbd>⌘Z</kbd> to step back through up to 20 changes. Dragging a slider counts as one change, as do arrow-key steps on it less than a second apart.

It covers appearance settings (except the backdrop), position, rows, display, input source, calculator results, recent items and the file result limit.

- Nothing else can be undone: hotkeys and shortcuts, keywords, aliases, snippets, the backdrop, currency conversion, calendar search, clipboard history, extensions and their permissions, sync, updates, the usage ping, System Command Automation and launch at login all stay as they are. Changing any of these in Settings empties the history, so <kbd>⌘Z</kbd> never skips past it to an older setting.
- While a text field has focus, <kbd>⌘Z</kbd> and <kbd>⇧⌘Z</kbd> undo and redo typing instead.
- Changing one of these settings again discards what could be redone.
- A setting's earlier changes are forgotten once something outside Settings changes it (an edit to `config.jsonc`, `dupin config`, sync), once it becomes locked, or when a save fails.
- The history lasts until you close the Settings window. It restores a value, not the earlier text of `config.jsonc`.

<details>
<summary>macOS settings panes</summary>

Dupin discovers panes that your macOS version declares as settings extensions and explicitly allows opening through its settings URL scheme, so available panes and names vary by macOS version. Searching does not open or change settings.

`dupin settings` uses the same window handoff as <kbd>⌘,</kbd>.

</details>

<details>
<summary>Locked rows</summary>

Settings saves changes to `config.jsonc` when it is writable. With a read-only file, the keys it sets are locked: rows show **Managed by Nix** when the file links into the Nix store, and **Set in config.jsonc** otherwise. Other edits are saved in Dupin's [encrypted storage](./storage.md).

</details>

<details>
<summary>Acknowledgements</summary>

Dupin.app includes these notices at `Contents/Resources/ThirdPartyNotices.txt`; `dupin --licenses` prints the same text.

</details>

## First run

The first launch opens Settings with a brief welcome where you can choose a hotkey, enable launch at login, review or disable the [anonymous usage ping](./telemetry.md), and see which keys switch modes.

> [!TIP]
> <kbd>⌘Space</kbd> is also Spotlight's shortcut. To assign it to Dupin, disable **Show Spotlight search** in System Settings → Keyboard → Keyboard Shortcuts → Spotlight, or choose a different hotkey. If another app already uses the shortcut you press, Dupin names it.

<details>
<summary>When the welcome appears</summary>

The welcome appears only once. It is skipped if you have used Dupin before, that is, if usage history already exists in [encrypted storage](./storage.md#built-in-namespaces) or an older `history.json` is present in `~/Library/Application Support/Dupin` waiting to be migrated. The last step mentions [Settings → Sync](./sync.md) without prompting you to set it up. You can reopen the welcome at any time with **Show Welcome** in the Settings sidebar.

</details>

## Launch at login

In Settings → General, turn **Launch at login** on or off. If macOS requires approval, choose **Open Login Items** and allow Dupin in System Settings; Dupin refreshes the status when you return.

Choose **Relaunch** in Settings → General → Advanced to restart Dupin. If an update is already staged, relaunching installs it first.

> [!NOTE]
> This setting is managed by macOS and is available in the signed app bundle outside the Nix store. With Nix, use `launchd.enable`; see [Configuration › Nix](../configuration.md#nix).
