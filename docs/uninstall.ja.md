# アンインストール

アプリを削除しても設定と[暗号化データ](./features/storage.ja.md)は残ります。再インストールすると、以前の状態から使い続けられます。すべて削除する場合は、データも削除してください。

## アプリを削除する

1. [同期](./features/sync.ja.md)を有効にしていて、データも削除する場合は `dupin sync off` を実行します。この Mac だけが持つデータを、ほかの Mac に引き継げます。
2. Settings → General で **Launch at login** を無効にします（パネルで <kbd>⌘,</kbd>）。パネルで <kbd>⌘Q</kbd> を押して Dupin を終了します。
3. インストール方法に応じてアプリを削除します。

| インストール方法        | 削除方法                                                                                                                       |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| Homebrew                | `brew uninstall --cask dupin@nightly`（または `dupin`）                                                                        |
| `nix profile install`   | `nix profile remove dupin`（名前は `nix profile list` で確認できます）                                                         |
| home-manager モジュール | `programs.dupin` を削除して switch します。`launchd` agent も削除されます                                                      |
| zip または disk image   | `/Applications` または `~/Applications` の `Dupin.app` をゴミ箱に移動します。作成した場合は `dupin` のリンクも削除してください |

## データを削除する

> [!WARNING]
> Dupin が保存したすべてのデータ（クリップボード履歴、スニペット、スナップショット、使用履歴、拡張機能のデータと許可、読み取り専用の `config.toml` に上書き保存した Settings）を削除します。Keychain の項目を使って暗号化しているため、その項目かフォルダーのどちらかを削除すると、データは復元できません。フォルダーだけバックアップしても、Keychain の項目がなければ読み取れません。

```sh
rm -rf ~/.config/dupin ~/Library/Application\ Support/Dupin ~/Library/Caches/Dupin ~/Library/Logs/Dupin
security delete-generic-password -s app.dupin.Dupin.storage -a data-key
defaults delete app.dupin.Dupin
tccutil reset All app.dupin.Dupin
```

`brew uninstall --zap --cask dupin@nightly` はフォルダーと `defaults` domain を削除しますが、Keychain の項目や macOS の権限は削除しません。

<details>
<summary>各手順で削除されるもの</summary>

| 場所                                  | 内容                                                                                                                            |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `~/.config/dupin`                     | `config.toml`、[スクリプト](./features/scripts.ja.md)、[拡張機能](./features/extensions.ja.md)、`extension-grants.toml`         |
| `~/Library/Application Support/Dupin` | `storage/` 内の暗号化ストレージ、同期状態、完了前のファイル操作が残したコピー                                                   |
| `~/Library/Caches/Dupin`              | 計算機の為替レート                                                                                                              |
| `~/Library/Logs/Dupin`                | `dupin.log`                                                                                                                     |
| Keychain：`app.dupin.Dupin.storage`   | data key。account は `data-key`、名前は「Dupin storage key」です                                                                |
| `defaults` domain：`app.dupin.Dupin`  | Dupin がアクセシビリティ許可を求めたかどうか、Settings と Script Output のウィンドウを最後に開いた場所                          |
| `tccutil reset`                       | Dupin に対して macOS が記録したアクセシビリティ、オートメーション、Bluetooth、カレンダー、連絡先、ほかのアプリへの Paste の許可 |

`XDG_CONFIG_HOME`、`XDG_DATA_HOME`、`XDG_CACHE_HOME` が設定されている場合、設定は `$XDG_CONFIG_HOME/dupin`、ストレージは `$XDG_DATA_HOME/dupin`、キャッシュは `$XDG_CACHE_HOME/dupin` にあります。これらも削除してください。

</details>

<details>
<summary>Keychain の項目</summary>

`security` はログイン Keychain にアクセスします。リリース版と Nix ビルドはそこに data key を保存します。項目が見つからないと表示された場合は、Keychain Access で `app.dupin.Dupin` を検索し、**Dupin storage key** を削除してください。

同期に参加した Mac には、service が `app.dupin.Dupin.sync` の **Dupin sync key (this Mac)** 項目もあります。1件ずつ同じ方法で削除してください。

```sh
security delete-generic-password -s app.dupin.Dupin.sync
```

「(this Mac)」が付いていない **Dupin sync key** は iCloud Keychain にあり、ほかの Mac と共有されています。別の Mac で同期を続ける間は、同期フォルダー（`~/Library/Mobile Documents/com~apple~CloudDocs/Dupin` など）とともに削除しないでください。

</details>
