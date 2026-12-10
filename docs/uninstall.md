# Uninstalling

Removing the app leaves your configuration and [encrypted data](./features/storage.md) intact, so reinstalling picks up where you left off. Remove those as well for a clean uninstall.

## Remove the app

1. If [sync](./features/sync.md) is enabled and you plan to remove your data too, run `dupin sync off` first so your other Macs take over anything stored only on this one.
2. Turn off **Launch at login** in Settings → General (<kbd>⌘,</kbd> in the panel), then press <kbd>⌘Q</kbd> in the panel to quit.
3. Remove the app the same way you installed it:

| Installed with          | How to remove                                                                                                          |
| ----------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Homebrew                | `brew uninstall --cask dupin@nightly` (or `dupin`)                                                                     |
| `nix profile install`   | `nix profile remove dupin` (run `nix profile list` to check its name)                                                  |
| The home-manager module | Remove `programs.dupin` and switch; its `launchd` agent is removed with it                                             |
| A zip or disk image     | Move `Dupin.app` from `/Applications` (or `~/Applications`) to the Bin, and delete the `dupin` symlink if you made one |

## Remove your data

> [!WARNING]
> This permanently deletes everything Dupin stores: clipboard history, snippets, snapshots, usage history, extension data and grants, and Settings saved over a read-only `config.jsonc`. It is encrypted under the Keychain item, so deleting either the item or the folder makes it unrecoverable, and a backup of the folder can't be read without the item.

```sh
rm -rf ~/.config/dupin ~/Library/Application\ Support/Dupin ~/Library/Caches/Dupin ~/Library/Logs/Dupin
security delete-generic-password -s app.dupin.Dupin.storage -a data-key
defaults delete app.dupin.Dupin
tccutil reset All app.dupin.Dupin
```

`brew uninstall --zap --cask dupin@nightly` removes the folders and the `defaults` domain, but not the Keychain item or the macOS permissions.

<details>
<summary>What each step removes</summary>

| Where                                 | Holds                                                                                                                  |
| ------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `~/.config/dupin`                     | `config.jsonc`, [scripts](./features/scripts.md), [extensions](./features/extensions.md), and `extension-grants.toml`  |
| `~/Library/Application Support/Dupin` | The encrypted store in `storage/`, sync state, and any unfinished file-action copies                                   |
| `~/Library/Caches/Dupin`              | The calculator's cached exchange rates                                                                                 |
| `~/Library/Logs/Dupin`                | `dupin.log`                                                                                                            |
| Keychain: `app.dupin.Dupin.storage`   | The data key (account `data-key`, named "Dupin storage key")                                                           |
| `defaults` domain `app.dupin.Dupin`   | Whether Dupin has asked for Accessibility, and where you left the Settings and script output windows                   |
| `tccutil reset`                       | The Accessibility, Automation, Bluetooth, Calendars, Contacts, and Paste from Other Apps answers macOS keeps for Dupin |

If `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, or `XDG_CACHE_HOME` is set, the configuration is in `$XDG_CONFIG_HOME/dupin`, the store in `$XDG_DATA_HOME/dupin`, and the cache in `$XDG_CACHE_HOME/dupin`; remove those as well.

</details>

<details>
<summary>The Keychain items</summary>

The `security` command operates on the login keychain, where release and Nix builds store the data key. If it reports that no item was found, open Keychain Access, search for `app.dupin.Dupin`, and delete **Dupin storage key** manually.

A Mac that joined sync also stores **Dupin sync key (this Mac)** items under service `app.dupin.Dupin.sync`; delete them the same way (repeating once per item):

```sh
security delete-generic-password -s app.dupin.Dupin.sync
```

Any **Dupin sync key** item without "(this Mac)" lives in iCloud Keychain and is shared with your other Macs. Leave it, and the synced folder (such as `~/Library/Mobile Documents/com~apple~CloudDocs/Dupin`), alone while another Mac is still syncing.

</details>
