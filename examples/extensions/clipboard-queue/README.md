# Clipboard Queue

Pastes clipboard copies one after another. Clipboard History can merge selected copies into one, but it cannot paste them in sequence into different destinations; this example does that. It declares `storage`, `clipboard:read`, `clipboard:write` and `clipboard:paste`. Reading also needs macOS Paste from Other Apps access for Dupin, and pasting needs Accessibility.

| Keyword   | `queue`                                           |
| --------- | ------------------------------------------------- |
| Installed | No: an example; copy it to your extensions folder |

Install with `dupin ext install ./examples/extensions/clipboard-queue` from the repository root. Copy text or a URL, type `queue` followed by Space and choose **Add Clipboard Text**. Repeat for each item. Choose **Paste Next** once per destination to paste in insertion order. On the **Paste Next** row, ⌘K offers **Discard Next** and **Clear Queue**, both with confirmation.

Paste Next writes the exact stored text to the clipboard and asks Dupin to paste it. The item is kept as **Paste Last Again** until you paste the next item, so a failed paste does not remove it from storage. Choose **Paste Last Again** to retry it. When no item is waiting, **Add Clipboard Text** is listed first and **Paste Last Again** below it. **Clear Queue** discards the waiting items and the last pasted item. Clearing the queue leaves the system clipboard and clipboard history alone. Dupin does not report delivery to the extension.

The queue accepts up to 16 waiting entries, plus the last pasted entry kept for retry. Each entry is non-blank text or a URL of at most 8,192 UTF-16 code units, so an emoji outside the basic plane counts as two. The extension stores each entry once in private encrypted storage with a 1 MiB quota and one-day retention, and no sync. That quota holds the maximum queue and the last pasted entry together. Dupin's clipboard service may withhold text above its own limit (64 KiB by default) before Add sees it.

It reads the clipboard only on **Add**. Dupin withholds copies that apps mark concealed, transient or auto-generated. Unmarked secrets look like ordinary text, so avoid adding them.

Run `dupin ext test examples/extensions/clipboard-queue` for fixture checks.
