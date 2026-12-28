# Clipboard history

Dupin stores the text, images and files you copy in encrypted storage so you can search them and copy or paste them again.

## Open it

Turn on **Clipboard history** in Settings → Search, then type `clip` <kbd>Space</kbd> (or an [alias](./keywords.md#aliases) for `clipboard`), or press a [shortcut](./hotkeys.md#configuration) bound to `clipboard`, such as <kbd>⇧⌘V</kbd>. You can record one with **Clipboard history shortcut** just below the switch; it is the same shortcut shown for Clipboard History in Settings → Keywords.

## What you see

- A "Clipboard" chip, with your most recent copies listed first and a timestamp showing how long ago each was copied.
- **Text**: the beginning of the text (up to 200 characters), along with its line or character count.
- **Images**: a thumbnail as the icon and "Image · 1280×720 PNG" with its file size and source app. When selected, a larger preview appears with its dimensions, size and source app.
- **Files**: file names with the first file's Finder icon, folder and size. If the first file is an image (PNG, JPEG, HEIC, HEIF or TIFF), a thumbnail is shown instead; a single copied image file also shows a larger preview when selected, along with its folder and size.
- **Unavailable** (with no icon) for a file that has been moved or deleted.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/clipboard/history-dark.png" />
<img alt="Clipboard history with a copied 1280×720 PNG selected, showing a preview of the image, its dimensions, size and the app it was copied from." src="../images/clipboard/history-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/clipboard/clip-dark.webp" />
<img alt="Typing clip and Space lists the clipboard history with a copied image's preview; ↓ moves to the copied text entries." src="../images/clipboard/clip-light.webp" width="680" />
</picture>

## What you can do

| Key / action                                 | What it does                                                                                                                                |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Type                                         | Filter to entries containing every word (case-insensitive), keeping the newest first                                                        |
| <kbd>↑</kbd> <kbd>↓</kbd>                    | Move through the list, even with an empty query                                                                                             |
| <kbd>↩</kbd> (**Copy**)                      | Copy the entry back to the clipboard as it was copied — the text, the image, or the files as Finder's Copy offers them — and hide the panel |
| <kbd>⌘↩</kbd> (**Paste**)                    | Paste it into the frontmost app instead                                                                                                     |
| <kbd>→</kbd>, <kbd>⌘K</kbd> or <kbd>⌃K</kbd> | Show actions for the selected entry                                                                                                         |
| **Reveal in Finder**                         | For files, show them in Finder                                                                                                              |
| **Delete from History**                      | Remove that entry only; the clipboard itself keeps whatever it holds                                                                        |
| **Clear History**                            | Ask for confirmation (with Cancel selected by default), then delete every entry                                                             |

Other keys: [Keys](../usage.md#keys).

## Notes

- Off by default, because it records what you copy.
- Pasting requires Accessibility access; without it, the entry is copied instead and a notice explains how to grant access.
- Copies that password managers and other apps mark as concealed, transient or auto-generated are never read, nor are copies from [excluded apps](#configuration).
- On macOS versions that report the pasteboard access policy, background recording requires **Always Allow** (see [Pasteboard access](#pasteboard-access)).
- Clipboard results can't be saved as snapshots and are not recorded in usage-ranking history. Clipboard search terms are not kept for query recall.
- An Unavailable file can only be deleted from the history.

## Configuration

Turn it on with the switch in Settings → Search, or in `config.jsonc`. Below the switch, you can configure how long copies are kept, what separates merged copies and whether images and files are recorded; when `clipboard` is defined in a read-only config layer, these settings are locked.

In **Clipboard exclusions** on the same page, Apple Passwords, Keychain Access, 1Password (including 1Password 7) and Bitwarden are excluded by default: Dupin never reads copies from them, either for clipboard history or for extensions that read or watch the clipboard. You can toggle any of them off, or use **Add App…** to exclude another installed app. Changes apply only to future copies and do not remove entries already in your history. You can configure exclusions before turning history on. For browsers, exclusions apply to the entire app, not just private windows. When `clipboard` is defined in a read-only config layer, these settings are locked.

```jsonc
{
	"clipboard": {
		"enabled": false, // keep what you copy, searchable with `clip`
		"retention": "7d", // 1d, 7d, 30d, 90d or forever
		"merge_separator": "newline", // newline, space or comma, between copies you merge
		"include_images": true, // images and screenshots, converted to PNG
		"include_files": true, // files copied in Finder, kept by their location
		"max_entries": 200, // 1 to 10000; the oldest entry goes first
		"max_entry_bytes": 65536, // 1024 to 1048576; larger text is skipped, never truncated
		"max_image_bytes": 4194304, // 65536 to 33554432; the largest image kept, after converting it to PNG
		"add_ignored_apps": [], // bundle identifiers excluded besides the defaults
		"remove_ignored_apps": [], // default exclusions turned off
	},
}
```

The default exclusions are `com.apple.keychainaccess`, `com.apple.Passwords`, `com.1password.1password`, `com.agilebits.onepassword7` and `com.bitwarden.desktop`. Dupin excludes those defaults minus `remove_ignored_apps` plus `add_ignored_apps`, so any app added to the defaults in a future release is automatically excluded as well. Settings writes only these two keys.

If a config sets `ignored_apps`, that full list replaces the defaults, and `remove_ignored_apps` and `add_ignored_apps` modify that list instead (new defaults added in later releases won't apply). The first change you make in **Clipboard exclusions** migrates the list to the two keys above and removes `ignored_apps`, preserving the exact same set of excluded apps.

| Key                   | Default     | Meaning                                                                                           |
| --------------------- | ----------- | ------------------------------------------------------------------------------------------------- |
| `enabled`             | `false`     | Keep what you copy, searchable with `clip`                                                        |
| `retention`           | `"7d"`      | How long copies are kept: `1d`, `7d`, `30d`, `90d` or `forever`                                   |
| `merge_separator`     | `"newline"` | What separates [merged copies](../usage.md#select-several-results): `newline`, `space` or `comma` |
| `include_images`      | `true`      | Record images and screenshots, converted to PNG                                                   |
| `include_files`       | `true`      | Record files copied in Finder, kept by their location                                             |
| `max_entries`         | `200`       | 1 to 10000; once reached, the oldest entry is removed first                                       |
| `max_entry_bytes`     | `65536`     | 1024 to 1048576; larger text is skipped, never truncated                                          |
| `max_image_bytes`     | `4194304`   | 65536 to 33554432; the largest image kept, after converting it to PNG                             |
| `add_ignored_apps`    | `[]`        | Additional bundle identifiers whose copies are never read                                         |
| `remove_ignored_apps` | `[]`        | Default exclusions whose copies are read after all                                                |
| `ignored_apps`        | unset       | A full list of bundle identifiers that replaces the defaults                                      |

Find an app's identifier with `osascript -e 'id of app "Name"'`.

<details>
<summary>What is recorded</summary>

While enabled, Dupin checks the clipboard's change count twice a second on a background thread and records each new copy as a single type, in order of precedence: files copied in Finder, a link, plain text, or an image. Rich text is stored as plain text, and links are stored as their text. Anything already on the clipboard when history is turned on is not recorded. Copying an item that is already in your history moves it to the top.

- **Images** are read from PNG, TIFF, HEIC, HEIF or JPEG clipboard data and stored as PNG; data whose bytes don't match its claimed image format is skipped. Images larger than 4096 pixels on their longest side are scaled down to fit, and any image whose PNG still exceeds `max_image_bytes` is skipped. A PNG that already fits is kept byte for byte. Image data never passes through the extension: Dupin stores it alongside the entry. Images share the history's 64 MB and 10,000-record storage limit with text and files. When a new copy doesn't fit, the oldest images are evicted first; if an image still doesn't fit, it is skipped (text and files are never dropped to make room for images), whereas text or files will evict the oldest entries of any kind.
- **Files** (including videos) are never copied or read. Dupin records only each file's path, name, folder, size and type, so a file larger than the history is never duplicated. Clipboard history can only restore files that Dupin originally recorded.
- **Text** larger than `max_entry_bytes` is skipped. When you raise this limit above 64 KiB, Clipboard History stores the full text of larger copies as encrypted blobs. The default limit stays at 64 KiB.

Turning off `include_images` or `include_files` removes existing entries of that type the next time the history is loaded. Entries older than `retention` are pruned when the history is loaded (immediately when you search after changing the setting, and within the hour otherwise). Once `max_entries` is reached, the oldest entry is removed each time a new copy is recorded.

</details>

<details>
<summary>Searching</summary>

Search matches up to the first 64 KiB of each text entry. Copy and Paste use the entire original. Images match `image`, `png`, their dimensions (`1280x720` or `1280×720`), their size (`1.2 mb`) and the name of the source app. Files match their names and full paths.

Dupin keeps at most 8 MB of history text in memory for searching. Beyond that limit, Dupin shortens the search index for older entries first.

Thumbnails are loaded from encrypted storage (or from the file itself, for copied files) only for entries on screen and one screenful on either side, so a history of thousands of images keeps only a screenful of them in memory. Image data never passes through the extension; it references each image by the handle Dupin provides, as described in [images](./extension-api.md#images).

</details>

<details>
<summary>Security details</summary>

Copies marked concealed, transient or auto-generated ([nspasteboard.org](http://nspasteboard.org) types) are never read. Dupin also skips copies that report an excluded app as their source or arrive while an excluded app is frontmost. Because Dupin checks which app is frontmost only at the polls from just before a copy starts until its content is written, switching apps several times within half a second can slip past that check; for secrets, rely on the concealed marker set by password managers.

`retention`, `merge_separator`, `include_images`, `include_files` and `max_entries` are passed to the extension as preferences; `max_entry_bytes`, `max_image_bytes` and app exclusions are enforced by the clipboard service itself and apply to every extension that reads or watches the clipboard. An extension also needs [`clipboard:fulltext`](./extension-permissions.md#clipboard) to receive watched text beyond 64 KiB. With that scope denied, Clipboard History skips these larger copies.

</details>

### Pasteboard access

On macOS versions that report the pasteboard access policy, background recording requires **Always Allow**. Under the default policy, `clip` offers a one-time clipboard read so macOS can prompt and list Dupin in System Settings. If macOS is set to ask or deny, the row opens Privacy & Security, where you can always allow Dupin to paste from other apps.

## Storage

The history persists across restarts in the extension's [encrypted storage](./storage.md) namespace, sealed with the data key in your Keychain. It is never written to disk unencrypted, included in snapshots or logged. Dupin keeps the displayed list in memory only and reloads it from storage after a restart.

<details>
<summary>Deleting</summary>

Deleting an entry, clearing the history, or turning it off removes the data from encrypted storage as well as from memory. Turning history off deletes the entire namespace for both the bundled extension and any ejected copy in the extensions folder. Dupin repeats this cleanup on startup whenever history is off, so disabling it in `config.jsonc` while Dupin isn't running, or quitting before a deletion finishes, leaves nothing behind.

</details>

<details>
<summary>How it works</summary>

Clipboard history is the bundled extension [`extensions/clipboard-history`](../../extensions/clipboard-history), written in TypeScript on the same [extension platform](./extensions.md) as any other extension. It runs under the `clip` keyword only while **Clipboard history** is on. Settings → Extensions lists it as a built-in command, showing its source, package switch and grants. `clip` responds only while both switches are on; if the package is off, it reports that clipboard history isn't available.

Dupin delivers each copy through its clipboard watch. The extension saves the history in its own encrypted storage and returns the list to Dupin, which filters it as you type without running extension code.

Run `dupin ext eject clipboard-history` to copy it to the extensions folder. Your copy then handles `clip` in place of the bundled package (still gated by **Clipboard history**), as described in [Overriding a built-in](./extensions.md#overriding-a-built-in). Once modified, it is treated as third-party code with separate grants.

</details>
