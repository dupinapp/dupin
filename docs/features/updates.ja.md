# アップデート

Homebrew の cask または GitHub Releases の zip からインストールしたビルドは、6時間ごとに更新チャンネルを確認し、新しいビルドがあれば自動でインストールします。

## 開き方

**Settings → Updates** を開きます（パネルで <kbd>⌘,</kbd>）。Nix または `cargo run` で起動したビルドには Updates ページがありません。

## 表示される内容

- 実行中のバージョン
- アップデーターの状態：**Checking…**、**Downloading…**、**Update ready**、**Update available**
- **Install updates automatically** の切り替え

## できること

| キー／操作                        | 動作                                                                                                                          |
| --------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| **Install updates automatically** | [`auto_update`](#configuration) を設定します。無効にすると6時間ごとの確認を停止します                                         |
| **Check for Updates**             | `auto_update = false` の場合も、すぐに確認します                                                                              |
| **Restart to Update**             | ダウンロード済みのアップデートを今すぐ適用します                                                                              |
| **Download**                      | 「Download only」モードで、インストールせずに新しいビルドをダウンロードします                                                 |
| パネルで <kbd>⌘Q</kbd>            | Dupin を終了します。ダウンロード済みの更新は次回起動時にインストールされます                                                  |
| メイン検索の **Update Dupin**     | ダウンロード済みの更新を適用するか、今すぐ確認して結果をランチャーに表示します（[システムコマンド](./system-commands.ja.md)） |
| メイン検索の **Restart Dupin**    | Dupin を再起動します                                                                                                          |

## 補足

- stable チャンネルはタグ付きリリースを、nightly チャンネルは `nightly` プレリリースを使います。
- **Restart to Update** を使わない場合、Settings を閉じた状態でパネルを閉じ、起動中のウィンドウがなくなると、ダウンロード済みの更新を適用して再起動します。
- Settings に「Download only」と表示される場合は、Dupin を `/Applications` または `~/Applications` に移動すると、自動更新できるようになります。
- `~/Library/Logs/Dupin/dupin.log` に、更新と確認失敗の記録が残ります。
- Nix または `cargo run` のビルドは自動更新されません。Nix から更新してください。Dupin の環境に `DUPIN_DISABLE_UPDATES=1` を設定すると、その起動中はアップデーターを無効にできます。

## 設定

```toml
auto_update = true # リリースビルドで更新チャンネルを確認し、新しい更新を自動でインストールします
```

| キー          | 初期値 | 説明                                                                         |
| ------------- | ------ | ---------------------------------------------------------------------------- |
| `auto_update` | `true` | リリースビルドで更新チャンネルを確認し、新しい更新を自動でインストールします |

<details>
<summary>インストール方法</summary>

Dupin はアプリの隣にある隠し `.Dupin-update-` フォルダーに更新をダウンロードします。実行中のアプリと同じ Developer ID で署名され、Gatekeeper の検査に通った場合だけ保持します。Dupin が更新後に再起動するか、⌘Q で終了して次回起動するときまで、インストール済みのアプリは変更しません。アプリは一度の操作で入れ替わるため、アプリが存在しない状態にはなりません。次回起動時に古いアプリを削除します。

</details>

<details>
<summary>ダウンロードのみ</summary>

アプリを置き換えられない場合（フォルダーへの書き込み権限がない場合や、ダウンロードフォルダーから移動していないため macOS が別の場所にコピーして実行している場合）は、更新を確認するだけです。Settings に「Download only」と表示され、インストールの代わりに新しいビルドのダウンロードリンクが表示されます。

</details>
