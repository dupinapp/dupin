# Configuration

Dupin reads `~/.config/dupin/config.jsonc` (or `$XDG_CONFIG_HOME/dupin/config.jsonc` when `XDG_CONFIG_HOME` is set). The file is JSON that also allows `//` and `/* */` comments and trailing commas. Every key is optional. Settings (⌘, in the panel) and `dupin config set` write changes back to this file, and Dupin reloads it automatically while running. Use Settings → General → Advanced → Configuration to open the file or its folder.

> [!IMPORTANT]
> Dupin no longer reads `config.toml`. See [Moving from config.toml](#moving-from-configtoml).

```jsonc
{
	"$schema": "https://dupin.app/config.schema.json",
	"display": "mouse", // "mouse", "main", or "active"
	"position": "center", // "center", "top", or "bottom"
	"rows": "auto", // "auto", or a count from 3 to 16
	"input_source": "ascii", // "ascii", "keep", or an input source identifier
	"up_key": "", // a chord the lists take as ↑, such as "ctrl+p"; empty for none
	"down_key": "", // a chord the lists take as ↓, such as "ctrl+n"; empty for none
	"list_keys_stop_at_ends": false, // true stops up_key and down_key at the ends of the main results list
}
```

Dupin ignores the `$schema` key. Editors such as VS Code and Zed read it to complete keys, show what each one does on hover, and mark values Dupin won't accept. The schema is published at <https://dupin.app/config.schema.json>. When Settings creates the file, it writes `$schema` first.

| Key                      | Default    | Values                                                                                                                                                                 |
| ------------------------ | ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `display`                | `"mouse"`  | `"mouse"` (Mouse pointer), `"main"` (Main display), `"active"` (Focused window). Settings → General → Display                                                          |
| `position`               | `"center"` | `"center"` places the field in the middle of the display; `"top"` near the top; `"bottom"` near the bottom, with results above it. Settings → General → Position       |
| `rows`                   | `"auto"`   | `"auto"` fills the available space on the display; a count from `3` to `16` shows that many rows before the list scrolls. See [Rows](#rows). Settings → General → Rows |
| `input_source`           | `"ascii"`  | `"ascii"`, `"keep"`, or an input source identifier such as `"com.apple.keylayout.ABC"`; see [Input source](#input-source)                                              |
| `up_key`                 | `""`       | A shortcut that acts as <kbd>↑</kbd> in lists, written in the same format as `hotkey`. See [Up and down keys](#up-and-down-keys). Settings → General → Up key          |
| `down_key`               | `""`       | A shortcut that acts as <kbd>↓</kbd> in lists. Settings → General → Down key                                                                                           |
| `list_keys_stop_at_ends` | `false`    | `true` makes `up_key` and `down_key` stop at the ends of the main results list; see [Up and down keys](#up-and-down-keys)                                              |

Changing `position` while the panel is open takes effect the next time you open it.

With `"position": "bottom"`, the panel uses a bottom-up layout like fzf and Telescope: the input field sits as far above the bottom of the display as `"top"` puts it below the top, and results grow upwards from it with the best match closest to the field. The panel's bottom edge stays anchored as results change. <kbd>↑</kbd> moves up to the next match and <kbd>↓</kbd> moves back towards the field; ⌘K actions and pickers follow the same order. Hints and notices sit next to the field, while footers, such as the folder picker's <kbd>↩</kbd> Choose folder line, appear at the top. Forms and cards still read top to bottom above the field. Because the panel grows and shrinks from its bottom edge, the input field never shifts.

### Up and down keys

For keyboards without arrow keys, `up_key` and `down_key` let you bind shortcuts that act like <kbd>↑</kbd> and <kbd>↓</kbd> in result lists, ⌘K actions, and pickers, following `"position": "bottom"` just as the arrow keys do. The arrow keys keep working. By default they also wrap around the ends of a list and bring back a previous query from the first result, as the arrow keys do. Set `list_keys_stop_at_ends` to `true` and, on the main results list only, they stop at either end instead; the arrow keys, action menus, pickers, file destinations, and extension pages are unchanged. Settings records the physical key position, just as it does for `hotkey`, so <kbd>⌃N</kbd> stays on the same key across keyboard layouts.

A list key must include <kbd>⌃</kbd> or <kbd>⌥</kbd> (unless it is a function key) and cannot be one the panel or its search field already uses: the arrow keys, <kbd>Home</kbd>, <kbd>End</kbd>, <kbd>Page Up</kbd>, <kbd>Page Down</kbd>, <kbd>↩</kbd>, <kbd>⎋</kbd>, <kbd>⇥</kbd>, <kbd>Space</kbd>, <kbd>⌫</kbd>, and <kbd>⌦</kbd> with any modifier; any <kbd>⌘</kbd> shortcut; <kbd>⌃K</kbd> (which shows a result's actions); or <kbd>⌃A</kbd>, <kbd>⌃E</kbd>, <kbd>⌃B</kbd>, <kbd>⌃F</kbd>, <kbd>⌃D</kbd>, and <kbd>⌃H</kbd> (which edit the field). It also cannot be a shortcut that a hotkey, a binding, or the other list key already uses. Settings rejects such a shortcut and tells you what uses it; in `config.jsonc`, it makes the file invalid. <kbd>⌃P</kbd> and <kbd>⌃N</kbd> work well on most keyboards.

Forms and script argument prompts keep these shortcuts for themselves.

Each feature's configuration keys are documented on its own page; see [Feature configuration](#feature-configuration).

> [!TIP]
> If the file has an error, Dupin keeps working with the settings it can read (at launch) or the previous configuration (on reload), and shows the error in Settings and the next time the panel opens.

<details>
<summary>Errors and reloads</summary>

Any unrecognized key at any depth, such as one from a newer version of Dupin, is reported as an error and otherwise ignored. The rest of the file still applies at launch and on reload, and Settings keeps that key and the rest of the file when saving changes. At launch, any other parse error causes Dupin to report the problem and fall back to the defaults for what it can't read: each invalid top-level key or object falls back on its own, and the rest of the file still applies; in `preferred_apps`, only the invalid entry is dropped. The file stays invalid until it's fixed, and Settings will not save to it in the meantime. On reload, such an error or an unavailable new hotkey keeps the previous configuration active. Errors appear in Settings and the next time the panel is shown (a reload never opens the panel on its own), and clear as soon as you fix the file.

Dupin reloads changes automatically while running, including atomic replacements and symlink retargets.

</details>

<details>
<summary>How Settings saves</summary>

Settings and `dupin config set` edit a writable `config.jsonc` in place: saving updates only the keys whose values changed, adds a new key to the object that holds it (or appends a new object at the end), and removes cleared bindings or aliases along with their lines. Unrecognized keys stay where they are. Keys whose values a save doesn't change stay exactly as you wrote them, including settings written at their default values, so an object whose settings return to their defaults keeps those keys and any unrecognized key, and is removed only when nothing would remain inside it. The only case where an unrecognized key is removed is when you remove the entry that holds it (such as a web search). Arrays of objects, such as kind actions, have no names to tell their entries apart, so a save leaves them untouched unless they change, and rewrites the whole array when they do. If any entry in a changed array holds an unrecognized key, the save fails with an error naming the array and the key and writes nothing; make that change in `config.jsonc` directly instead. Any save that would lose such a key in some other way also fails without writing. Your comments, key order, blank lines, and layout stay as you wrote them, except inside a rewritten array. If `config.jsonc` is a symlink, Dupin writes to its target and keeps the link intact.

Saves merge your edits into the latest configuration on disk, so unrelated external edits are preserved. If the same key was changed differently on disk, or if the file has a parse error other than an unknown field, Dupin reports the problem and leaves both files untouched. An external editor that writes between the final source check and the atomic replacement can still have its edit overwritten.

</details>

<details>
<summary>Read-only config.jsonc</summary>

When `config.jsonc` is read-only, Dupin saves edits in its [encrypted storage](./features/storage.md) with one record per top-level key: keys shared across Macs go in the `settings` namespace, and the rest (such as hotkeys and display choices) go in `settings-local`, under `~/Library/Application Support/Dupin/storage` (or `$XDG_DATA_HOME/dupin/storage` when set).

- Explicit keys in `config.jsonc` are locked and take precedence. For every other top-level key, Dupin uses the saved value if one exists, and otherwise falls back to the default.
- An object such as `theme` counts as a single top-level key.
- If the saved settings cannot be read (for example, because the storage key in the Keychain is unavailable), Dupin uses the defaults, explains why in Settings, and saves nothing until they can be read again. `config.jsonc` itself always stays plain JSONC.
- If the base later defines a key that already exists in the overlay, Dupin removes the shadowed overlay entry on the next successful save and shows a notice.
- A writable base uses only `config.jsonc`.

</details>

<details>
<summary>Display and permissions</summary>

Focused window (`"display": "active"`) uses any existing Accessibility grant. If Accessibility access or the focused window is unavailable, the panel opens on the main display with a notice. When access is missing, choose **Set Up Accessibility** in the notice to request access or open Accessibility Settings.

Enabling Calendar search or Paste snippets, setting a Selection hotkey for the first time, or turning on an extension such as Contacts in Settings requests the required macOS access when needed. Launching Dupin, opening Settings, and editing `config.jsonc` only check existing access status. You can also request access ahead of time in Settings → Permissions. See [Permissions](./features/permissions.md).

</details>

## Moving from config.toml

Earlier versions read `config.toml`. When Dupin finds it and `config.jsonc` is absent, it converts the settings to JSONC, checks that the converted settings can be read, then removes `config.toml`. If the conversion or check fails, it leaves the TOML file in place and reports the problem in Settings.

The keys, values and nesting are the same; only the syntax changes. A TOML table such as `[theme]` becomes the object `"theme": { ... }`, and an array of tables such as `[[advanced.kinds.url.actions]]` becomes an array of objects. Dupin adds the `$schema` key to the migrated file. TOML comments don't carry over. You can also convert the file by hand or with a TOML-to-JSON converter such as remarshal:

```sh
uvx remarshal --from toml --to json --indent 2 ~/.config/dupin/config.toml ~/.config/dupin/config.jsonc
```

Comments don't carry over; add them back as `//` comments. If you convert it yourself, add the `$schema` key shown above for completion in your editor.

## Rows

With `"rows": "auto"`, the result list fills the space the display leaves on its side of the input field, so taller displays show more rows before scrolling: at least enough rows to fill 416 points (eight rows at the default `row_height`), and at most enough to fill 832 points. A smaller `row_height` fits more rows into the same space.

A numeric count, such as `"rows": 10`, shows that many rows on any display tall enough to fit them. On shorter displays, the panel shows as many rows as fit, never fewer than three (except at the top and bottom, below), so the list never runs off the screen, and your configured count comes back on taller displays. Each display is measured when the panel opens on it.

With `"position": "top"` or `"bottom"`, the input field stays anchored where the panel opened, so the panel never grows beyond the visible area on the list's side. On a display too short for the minimum above (416 points for `"auto"`, or three rows for a count), the list shows only the whole rows that fit, with a minimum of one. If notices leave even less space, the list scrolls in the remaining area, and forms or cards that don't fit are clipped away from the field. A centred panel keeps its row count and may move to stay on the display.

Settings → General → Rows recommends a row count for the display the panel opens on: three quarters of the space on the list's side of the field, in whole rows at the current `row_height`, clamped between 3 and 16. This keeps the rest of the display visible around the panel. The recommendation follows `position` and `row_height`, and changes when the panel next opens on another display. **Use N** sets `rows` to N, the recommended count. Choose **Auto** from the menu to return to automatic sizing.

## Input source

Like Alfred's "Force Keyboard", Dupin switches the keyboard input source while the panel is open and restores it when the panel closes, so a Japanese or other input method doesn't hold the query in composition.

| Value         | Effect                                                                                                                                      |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `"ascii"`     | Leaves a source that already types ASCII alone; otherwise picks the most recently used one that does (ABC, or an input method's Roman mode) |
| an identifier | Picks that source                                                                                                                           |
| `"keep"`      | Leaves the input source alone                                                                                                               |

## Importing from Alfred or Raycast

`scripts/launcher-import.nu`, run from a clone of this repository, adds [web searches](./features/web-searches.md) and [snippets](./features/snippets.md) from a file you exported. It previews by default; `--apply` adds the entries through [`dupin config set`](./features/cli.md#configuration), with Dupin running.

```sh
./scripts/launcher-import.nu Snippets.alfredsnippets
./scripts/launcher-import.nu quicklinks.json --keywords keywords.json
./scripts/launcher-import.nu quicklinks.json --keywords keywords.json --apply
```

| File                                                              | Becomes      |
| ----------------------------------------------------------------- | ------------ |
| An Alfred `.alfredsnippets` collection                            | Snippets     |
| Alfred web search links (`alfred://customsearch/…`), one per line | Web searches |
| Raycast's **Export Snippets** JSON                                | Snippets     |
| Raycast's **Export Quicklinks** JSON                              | Web searches |

Raycast quicklinks carry no keyword, so name one for each in a JSON object: `{ "Rust documentation": "docs" }`. The same file can give a snippet a keyword or change one.

- A keyword already set in `config.jsonc` is never replaced. A snippet you saved in Dupin under the same keyword stays stored but is hidden by the imported one, and the import can't see extensions you put in the extensions folder by hand.
- `dupin config set` takes a configuration of up to 64 KiB in all, so a large snippet collection doesn't fit.
- Entries Dupin can't express are skipped with the reason: placeholders such as `{cursor}` or `{date format="…"}`, links that aren't HTTP or HTTPS, and URLs that look as if they carry a key or token. `{date}`, `{time}`, `{datetime}` and `{clipboard}` follow [Dupin's formats](./features/snippets.md#configuration).
- Snippets are written to `config.jsonc` as plain text, so keep secrets out of the export. Collection-wide keyword prefixes and suffixes are ignored.
- If `config.jsonc` has no `web_searches` key, the import creates it with the built-in searches kept.
- With a [Nix-managed](#nix) `config.jsonc`, a key set in Nix can't be changed by an import.
- Other exports, such as Raycast's `.rayconfig` and Alfred workflows, aren't read.

## Nix

The flake's home-manager module installs Dupin and writes `config.jsonc` from `settings`, with the `$schema` key:

```nix
{
  imports = [ inputs.dupin.homeManagerModules.default ];

  programs.dupin = {
    enable = true;
    settings = {
      hotkey = "alt+space";
      position = "top";
    };
    launchd.enable = true; # start at login
  };
}
```

Keys set in `settings` show as **Managed by Nix** in Settings; edits to the other keys are saved locally. `extensions` and `bundledExtensions` declare extensions; see [Extensions › Declaring them with Nix](./features/extensions.md#declaring-them-with-nix).

<details>
<summary>Changing a Nix-managed key</summary>

With `settings` set, `config.jsonc` links into the Nix store. To change a locked key, edit its Nix value and activate the new generation. To manage it from Settings, remove the key from Nix and activate the new generation.

`extensions` declares extension packages and their grants, and `bundledExtensions` switches the extensions that ship with Dupin on or off and denies their scopes.

</details>

### Binary cache

CI pushes the app built from this flake's own lock to [ryoppippi.cachix.org](https://ryoppippi.cachix.org), so Nix can download it instead of compiling Dupin from source. `nix profile install` offers the cache from the flake; to trust it once for every flake, add it to your Nix configuration (for example, in nix-darwin):

```nix
nix.settings = {
  extra-substituters = [ "https://ryoppippi.cachix.org" ];
  extra-trusted-public-keys = [
    "ryoppippi.cachix.org-1:b2LbtWNvJeL/qb1B6TYOMK+apaCps4SCbzlPRfSQIms="
  ];
};
```

The module installs this flake's `packages.<system>.dupin` by default. Because the cache only holds that build, setting `inputs.dupin.inputs.nixpkgs.follows` misses the cache and builds Dupin against your nixpkgs instead.

## Feature configuration

- [Advanced composition](./features/advanced.md): `advanced`, recomposing sources, filters, and kinds
- [Appearance](./features/appearance.md)
- [Calculator](./features/calculator.md#configuration)
- [Calendar](./features/calendar.md#configuration)
- [Clipboard history](./features/clipboard.md#configuration)
- [Dictionary](./features/dictionary.md#configuration)
- [Extensions](./features/extensions.md#turning-them-on)
- [File ranking](./features/files.md#file-ranking)
- [Preferred applications](./features/files.md#preferred-applications): `preferred_apps`, the app each file type opens with
- [Hotkeys](./features/hotkeys.md#configuration)
- [Keywords and aliases](./features/keywords.md#aliases)
- [Launch at login](./features/settings.md#launch-at-login)
- [Recent items](./features/recent-items.md#configuration)
- [Script commands](./features/scripts.md#configuration)
- [Search selected text](./features/selected-text.md#configuration)
- [Snippets](./features/snippets.md#configuration)
- [Sync](./features/sync.md#configuration): `sync`, the folder this Mac syncs through
- [System commands](./features/system-commands.md#configuration)
- [Telemetry](./features/telemetry.md#configuration): `telemetry`, the anonymous daily usage ping
- [Updates](./features/updates.md#configuration)
- [Web searches](./features/web-searches.md#configuration)
