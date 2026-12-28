# Sync

Sync keeps your Macs in step, end-to-end encrypted, through a folder another tool already syncs, such as iCloud Drive, Dropbox, Syncthing or any other synced folder, with no Dupin server or account.

## Open it

Open **Settings → Sync** (<kbd>⌘,</kbd> in the panel), or use `dupin sync` in a terminal.

## What you see

- Before sync is on: the sync folder with **Choose Folder…**, **Turn On Sync**, **Turn On With Passphrase…** and **Join…**.
- Once sync is on: the folder, how the key is shared, when this Mac last synced, each other Mac and its last sync time, and any errors.
- Right after turning it on: the recovery passphrase, shown once, until you press **I've Written It Down**.

**What syncs today:**

- Usage history, the ranking Dupin learns from what you open. Each Mac keeps a separate log, and every Mac ranks results using all of them combined.
- The [snippets](./snippets.md) you add in Dupin, one per keyword: the latest edit to a keyword wins, deleting a snippet removes it on every Mac, and `config.jsonc` snippets stay local to each Mac and take precedence over synced ones with the same keyword.
- Settings saved over a read-only `config.jsonc` (such as one managed by Home Manager): keys shared across Macs (theme, web searches, keyword lists and similar). Device-local settings (hotkeys, display, permissions-related switches, `sync`) never leave the Mac, and a writable `config.jsonc` remains local to each Mac.
- What an extension stores, once you grant it `storage:sync` on each Mac ([Extensions](./extensions.md)).

Support for syncing installed extensions and (optionally) clipboard history will follow.

## What you can do

| Key / action                                                            | What it does                                                                                                                                                                                            |
| ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Turn On Sync**, `dupin sync on`                                       | Starts a vault in iCloud Drive's `Dupin` folder (when iCloud Drive is set up) with a generated passphrase                                                                                               |
| **Choose Folder…**, `dupin sync on --folder ~/Dropbox/Dupin`            | Uses another folder                                                                                                                                                                                     |
| **Turn On With Passphrase…**, `dupin sync on --passphrase-stdin`        | Uses your own passphrase (read from stdin on the command line)                                                                                                                                          |
| **Join…**, `dupin sync join [--folder …]`                               | Joins another Mac's vault in the same folder; prompts for the passphrase without echoing it                                                                                                             |
| **Sync Now**, `dupin sync now`                                          | Syncs immediately. Otherwise, changes are written to the folder about two seconds after you make them, changes from other Macs are read as soon as they appear, and a full pass runs every five minutes |
| `dupin sync status`                                                     | Shows the folder, how the key is shared, this Mac's device ID, other Macs with their last sync times, and any errors                                                                                    |
| **Remove This Mac** on another Mac's row, `dupin sync remove-device ID` | Removes a Mac you no longer use                                                                                                                                                                         |
| **Turn Off**, `dupin sync off`                                          | Stops syncing on this Mac                                                                                                                                                                               |

Add `--json` to `dupin sync` commands for scripts.

## Notes

- The generated passphrase is shown **once**: write it down. You need it to join another Mac unless iCloud Keychain carries the key.
- In **Join…**, leave the passphrase empty to use iCloud Keychain where the build supports it.
- SMB, AFP, WebDAV and FTP shares are not supported; see [Which folders](#which-folders).
- A Mac whose clock is more than five minutes ahead has its changes held until the clocks agree.

<details>
<summary>The passphrase and the key</summary>

If you don't provide a passphrase, Dupin generates a six-word passphrase from the EFF long word list (about 77 bits of entropy) and displays it **once**: write it down. A custom passphrase must be at least 12 characters long and cannot be a commonly used password. The passphrase protects the vault key in the folder using Argon2id (taking about half a second once per Mac); it is never stored on disk and never passed as a command-line argument.

Builds signed with a keychain access group (not Nix or ad hoc builds) also share the key with your other Macs via end-to-end encrypted iCloud Keychain, allowing Macs signed into the same Apple Account to join without entering the passphrase. The passphrase is still written as a backup either way, since Dupin cannot detect whether iCloud Keychain is enabled.

Each Mac stores a local copy of the key in its Keychain (this Mac only, never synchronized), so signing out of iCloud or losing the passphrase never locks data already on a Mac.

Everything Dupin writes to the sync folder is encrypted on your Mac with a key the folder never sees, except for one small plaintext header (`vault.dupin`) that identifies the vault and stores the key wrapped under your passphrase. See the [sync design](../design/sync.md) for how it works and why.

</details>

<details>
<summary>How usage history syncs</summary>

Each Mac keeps a separate log and every Mac ranks results using all logs combined, so a Mac you rarely use still benefits from the others. Paths under your home folder are compared relative to it, so the same file counts as one item even on Macs with different usernames. Paths recorded by another Mac are never checked on disk on this Mac and only affect ranking when a local search finds that item anyway.

</details>

<details>
<summary>Problems status reports</summary>

- Files that failed to open: they are retried and never deleted.
- A Mac whose clock is more than five minutes ahead: its changes wait until the clocks agree.
- A newer version of Dupin having written to the folder.

</details>

<details>
<summary>Removing a Mac and turning sync off</summary>

`dupin sync remove-device ID` is useful, for example, for retiring a Mac that has been away for more than 90 days: the other Macs take over any data only it held, and its files are then removed from the folder. If it comes back later, it rejoins under a new device ID.

`dupin sync off`: usage history is immediately re-sealed under this Mac's local key; its files are removed from the folder once other Macs have taken over any data only it held, or remain there if no other Mac is syncing.

</details>

## Configuration

`sync` is never synced; each Mac has its own configuration.

```jsonc
{
	"sync": {
		"folder": "~/Library/Mobile Documents/com~apple~CloudDocs/Dupin", // wins over the folder chosen with `dupin sync on`
		"allow_nfs": false,
		"usage": true, // usage history
		"snippets": true, // the snippets you add in Dupin
		"settings": true, // shared settings stored over a read-only config.jsonc
	},
}
```

| Key         | Default                                | Meaning                                                       |
| ----------- | -------------------------------------- | ------------------------------------------------------------- |
| `folder`    | The folder chosen with `dupin sync on` | The synced folder; when set here, it overrides the chosen one |
| `allow_nfs` | `false`                                | Allow a folder on an NFS share                                |
| `usage`     | `true`                                 | Sync usage history                                            |
| `snippets`  | `true`                                 | Sync the snippets you add in Dupin                            |
| `settings`  | `true`                                 | Sync shared settings stored over a read-only `config.jsonc`   |

Settings → Sync has the same switches while sync is on.

<details>
<summary>Turning one kind of data off</summary>

Turning a category off stops this Mac from syncing that data: it keeps what it already has locally, stops sending and receiving updates, and removes its files from the folder once other Macs have taken them over. Turning it back on rejoins sync and drops anything that was deleted elsewhere in the meantime.

</details>

With Home Manager, set `programs.dupin.settings.sync.folder`. A folder set this way still needs `dupin sync on` once on the first Mac and `dupin sync join` on the others, because the key cannot come from Nix.

## Which folders

Any folder kept in sync by another tool works, except folders inside or containing Dupin's data folder, and folders on SMB, AFP, WebDAV or FTP shares (which cannot replace files atomically). NFS is refused unless `"allow_nfs": true` is set in `sync`. A folder that already contains a vault is joined, never given a second one.

<details>
<summary>How Dupin uses the folder</summary>

Dupin never follows symbolic links inside the sync folder, so a planted link cannot redirect what Dupin reads or writes. Every Mac writes only its own files, named by random IDs, so sync tools never face file conflicts, and the folder reveals neither what is syncing nor what anything is called.

</details>

## What it protects

Whoever hosts the folder, or can read it or a backup of it, learns no contents, no names of what syncs, and no keys. Any Mac that holds the key can read everything; remove a lost Mac with `dupin sync remove-device`.

<details>
<summary>Security details</summary>

Whoever hosts the folder, and anyone who can read it or a backup of it, learns only how many Macs are syncing and the number, sizes and timing of files. Any file modified, truncated, moved or replayed without the key fails to open and is skipped; an older genuine file restored to the folder never overwrites a newer version a Mac already holds. Someone with write access can still delete files or stop sync. A lost Mac removed with `dupin sync remove-device` retains only what it had already synced.

How records are sealed and re-sealed for the folder is in [Encrypted storage](./storage.md) under Format and internals.

</details>

## Acknowledgements

The passphrase word list is the [EFF long word list](https://www.eff.org/deeplinks/2016/07/new-wordlists-random-passphrases) by the Electronic Frontier Foundation, under CC BY 3.0 US. The list of common passwords comes from [SecLists](https://github.com/danielmiessler/SecLists), under the MIT License. Both are in `crates/dupin-sync/data` and listed with their licences in Dupin's third-party notices (`dupin --licenses`).
