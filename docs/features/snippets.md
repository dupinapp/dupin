# Snippets

Snippets are saved pieces of text that Dupin can copy or paste, with optional placeholders for the date, time, or clipboard.

## Open it

`snip` <kbd>Space</kbd>, then type to narrow by name or keyword.

## What you see

- A "Snippets" chip.
- **Add Snippet** as the first row.
- Each snippet's name, keyword, and opening text; snippets defined in `config.jsonc` are tagged **config.jsonc**.
- Frequently used snippets ranked higher, just like apps.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/snippets/list-dark.png" />
<img alt="The snippets list: Add Snippet, then Home address, Quote the clipboard, Email signature, and Checked stamp, each with its keyword, the start of its text, and a config.jsonc tag." src="../images/snippets/list-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/snippets/clip-dark.webp" />
<img alt="Typing snip and Space lists the snippets; ↓ moves through them and typing sig leaves Email signature." src="../images/snippets/clip-light.webp" width="680" />
</picture>

## What you can do

| Key / action                                  | What it does                                                                                                                      |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| <kbd>↩</kbd>                                  | Copy the text (with placeholders filled in) and close the panel; with **Paste snippets** on, paste it into the app you were using |
| <kbd>⌘↩</kbd>                                 | With **Paste snippets** on, only copy it                                                                                          |
| <kbd>→</kbd>, <kbd>⌘K</kbd>, or <kbd>⌃K</kbd> | Show actions for the snippet                                                                                                      |
| **Paste into Front App**                      | Paste it, when **Paste snippets** is on                                                                                           |
| **Copy to Clipboard**                         | Copy it                                                                                                                           |
| **Edit Snippet**, **Delete Snippet**          | For a stored snippet: edit it, or delete it after confirmation                                                                    |
| **Add Snippet**                               | Open the form for a new snippet; every row offers it                                                                              |
| <kbd>⌫</kbd> on an empty query                | Return to app search                                                                                                              |

Other keys: [Keys](../usage.md#keys).

### Adding and editing

**Add Snippet** opens a form with fields for a name, keyword, and text. Settings → Snippets also lists all snippets and lets you add, edit, and delete the ones stored in Dupin.

| Key / action                | What it does                       |
| --------------------------- | ---------------------------------- |
| <kbd>⇥</kbd>, <kbd>⇧⇥</kbd> | Move to the next or previous field |
| <kbd>↩</kbd> in the text    | Start a new line                   |
| <kbd>⌘↩</kbd>               | Save                               |
| <kbd>Esc</kbd>              | Leave without saving               |

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/snippets-dark.png" />
<img alt="Settings → Snippets: an Add Snippet button above Home address, Quote the clipboard, Email signature, and Checked stamp, each with its keyword and text and marked From config.jsonc." src="../images/settings/snippets-light.png" width="760" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/snippets/add-dark.webp" />
<img alt="Add Snippet opens a form; typing a name, Tab, a keyword, Tab, and the text, then ⌘Return saves the new snippet." src="../images/snippets/add-light.webp" width="680" />
</picture>

## Notes

- Snippets don't expand as you type in other apps.
- Pasting requires Accessibility access. Turning on **Paste snippets** in Settings → Search requests it when needed; if `snippet_paste` is set in `config.jsonc`, Dupin requests it on the first paste that needs it. While access is unavailable, Dupin falls back to copying the text.
- Dupin stores the snippets you add in its [encrypted storage](./storage.md), never in `config.jsonc`. They sync to your other Macs while [sync](./sync.md) is on.
- Duplicate keywords (whether in storage or in `config.jsonc`) are rejected with a message under the field.
- The launcher's form supports up to 16 KiB of text; longer snippets must be edited in Settings, and their rows do not offer **Edit Snippet**.

## Configuration

You can also declare read-only snippets in `config.jsonc`. Dupin lists them alongside your stored snippets, and neither Settings nor the launcher can modify them. Each entry under `snippets` is keyed by a short keyword and holds the text to copy, along with an optional display name.

```jsonc
{
	"snippet_keywords": ["snip"], // type any keyword, then Space, to search snippets
	"snippet_paste": false, // whether Enter on a snippet also pastes it into the front app
	"snippets": {
		"sig": {
			"name": "Email signature",
			"text": "Best wishes,\nSherlock",
		},
		"stamp": {
			"text": "Checked on {datetime}",
		},
		"quote": {
			"name": "Quote the clipboard",
			"text": "> {clipboard}",
		},
	},
}
```

| Key                       | Default    | Meaning                                                                                                                                                              |
| ------------------------- | ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `snippet_keywords`        | `["snip"]` | Aliases for Snippets search, following the same rules as [`dictionary_keywords`](./dictionary.md#configuration), alongside any in [`aliases`](./keywords.md#aliases) |
| `snippet_paste`           | `false`    | <kbd>↩</kbd> also pastes the snippet into the app you were using by pressing <kbd>⌘V</kbd>. Settings → Search → **Paste snippets**                                   |
| `snippets.<keyword>.name` |            | Optional display name, up to 80 characters                                                                                                                           |
| `snippets.<keyword>.text` |            | Required text, up to 64 KiB                                                                                                                                          |

| Placeholder   | Becomes                                                               |
| ------------- | --------------------------------------------------------------------- |
| `{date}`      | The local date, as `2026-01-31`                                       |
| `{time}`      | The local time on a 24-hour clock, as `09:05`                         |
| `{datetime}`  | Both, as `2026-01-31 09:05`                                           |
| `{clipboard}` | The clipboard's text, or an empty string if the clipboard has no text |

Placeholders are filled in when the snippet is used, not when it is listed. Any other braces are ordinary text, so code snippets need no escaping. Dupin reads the clipboard only when the snippet uses `{clipboard}`.

<details>
<summary>Limits</summary>

Keywords are case-sensitive, up to 32 bytes, and cannot contain spaces. Names can be up to 80 characters; text is required and can be up to 64 KiB. Dupin lists up to 10,000 snippets across stored and `config.jsonc` sources combined, with a total size limit of 1 MiB for all keywords, names, and text. Invalid snippets, and any beyond either limit (in keyword order), are skipped with a notice in the panel while the rest continue to work. Stored snippets follow the same rules. Edits take effect immediately, including in an open snippet search.

</details>

<details>
<summary>Edge cases</summary>

- When you have no snippets, the Snippets command isn't suggested as you type a keyword and `?` doesn't list it, keeping an unused feature out of the way. Its keywords still work: typing `snip` <kbd>Space</kbd> shows **Add Snippet** so you can create your first one.
- While access for pasting is unavailable, later attempts also explain how to grant access. Settings → Search shows an Open button for System Settings → Privacy & Security → Accessibility.

</details>

<details>
<summary>config.jsonc and stored snippets</summary>

When both `config.jsonc` and encrypted storage define a snippet with the same keyword, the `config.jsonc` entry takes precedence and a notice names the keyword: the config file is the declared base and is never silently overridden by a stored snippet. Rename the stored snippet in Settings → Snippets to resolve the conflict. [Sync](./sync.md) follows the same rule: `config.jsonc` entries win on their own Mac and are never synced.

Dupin never modifies snippets in `config.jsonc`, whether the file is writable or made read-only by Home Manager. Settings → Snippets lists them as they are; to move one into Dupin's storage instead, add it there and delete it from `config.jsonc`.

</details>

<details>
<summary>How it works</summary>

Snippets is the [bundled extension](./extensions.md#bundled-extensions) `snippets`, a TypeScript package in [`extensions/snippets`](../../extensions/snippets) that ships inside Dupin.app. It handles the `snip` keyword and your configured `snippet_keywords`. Settings → Extensions lists it as a built-in command, showing its source, package switch, and grants, as described in [Overriding a built-in](./extensions.md#overriding-a-built-in).

The package reads neither `config.jsonc` nor storage directly. Dupin validates the snippets as described above and passes the valid ones—each tagged with its source (`"source": "config"` or `"stored"`)—along with `snippet_paste` to the shipped package as read-only [`ctx.preferences`](./extension-api.md#itemsctx). The package returns the list once via [`items()`](./extension-api.md#itemsctx) and only refreshes it when snippets change; Dupin matches your input against names and keywords directly, so typing runs no extension code.

Each row's copy and paste actions use [templates](./extension-api.md#templates): Dupin fills in the placeholders when you trigger an action, so the extension never sees the current time or your clipboard. Pasting uses the extension's `clipboard:paste` scope and editing uses its `snippets` scope, both granted to the shipped package by default. Accessibility access is still requested by Dupin, as described above.

</details>

<details>
<summary>Storage</summary>

Stored snippets live in the `snippets` namespace of Dupin's [encrypted storage](./storage.md) (as defined in the [sync design](../design/sync.md#snippets)), with one record per snippet keyed by its keyword. When [sync](./sync.md) is enabled, these records sync across devices, with the most recent edit for a given keyword winning.

Dupin loads stored snippets on a worker thread at startup, and only if data has been stored there, so a Mac with no stored snippets never reads the storage key. Saving the form or choosing Delete invokes the [`snippets`](./extension-permissions.md#snippets) capability, which is restricted to user-triggered actions. Dupin validates and saves the change, passes the updated list to the package before the action completes, and updates the UI immediately.

</details>

<details>
<summary>Changing it</summary>

To change how snippets are listed, copy the package into the extensions folder and edit it:

```sh
dupin ext eject snippets
```

While the extensions folder is enabled, your copy handles the snippet keywords in place of the bundled package, as described in [Overriding a built-in](./extensions.md#overriding-a-built-in). Once modified, it is treated as a third-party extension: Dupin no longer passes it your snippets or fills its templates, and you must grant it permission to paste and modify stored snippets before Dupin requests Accessibility access or saves data for it. Delete the copy to revert to the bundled version. Run `dupin ext test` to replay the package's [fixtures](./extension-testing.md#fixtures) in `extensions/snippets/fixtures`, where `snippets` calls update the snippets passed to the package just as Dupin does.

</details>
