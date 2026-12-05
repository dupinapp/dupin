# Dupin の使い方

Dupin がこのように動作する理由は[設計方針](./philosophy.md)を参照してください。

Dupin は Dock アイコンやメニューバー項目を表示せず、バックグラウンドで動作します。ホットキー（既定は ⌘Space。詳しくは[設定](./configuration.md)を参照）を押してパネルを開き、文字を入力して ↩ を押します。ホットキーをもう一度押すか、Esc を押すか、別の場所をクリックするとパネルが閉じます。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/usage/search-dark.png" />
<img alt="Dupin のパネルで ma と入力した状態。最初に Maps が表示され、その下に maps キーワード付きの Search Apple Maps、Mail、Magnifier、App Store などが並んでいます。" src="images/usage/search-light.png" width="680" />
</picture>

## キー操作

| キー                                | パネルでの動作                                                                       |
| ----------------------------------- | ------------------------------------------------------------------------------------ |
| ホットキー                          | パネルを開閉します                                                                   |
| 文字を入力                          | インストール済みアプリをあいまい検索します                                           |
| 空の検索欄で Space                  | Spotlight でファイル名と表示名を検索します                                           |
| `in` の後に Space                   | Alfred の `in` と同じように、Spotlight でファイルの中身を検索します                  |
| `define` または `d` の後に Space    | macOS の辞書で単語を調べます                                                         |
| `clip` の後に Space                 | 有効な場合、クリップボード履歴を検索します                                           |
| `emoji` の後に Space                | 絵文字や記号を選びます                                                               |
| `snap` の後に Space                 | 保存した[スナップショット](./features/snapshots.md)を一覧表示します                  |
| `?`                                 | すべてのコマンドとキーワードを一覧表示します（[キーワード](./features/keywords.md)） |
| 空の検索欄で ⌫                      | フォルダー表示または現在の検索モードから戻ります                                     |
| メイン検索で `~/` または `/`        | 指定したパスのフォルダーを表示します。`name/` でサブフォルダーに入ります             |
| ↑ ↓                                 | 選択項目を移動します                                                                 |
| 選択されていない入力欄の末尾で Tab  | 選択中のキーワードを補完するか、コマンドを実行するか、フォルダーを開きます           |
| 空の検索欄で ↑、続けて ↑ ↓          | 前に行った検索を呼び出します                                                         |
| ↩                                   | アプリまたはファイルを開きます                                                       |
| ⌘↩                                  | Finder でファイルを表示します                                                        |
| ⌘Y                                  | 選択中のアプリまたはファイルを Quick Look でプレビューします                         |
| 入力欄の末尾で →、⌘K、または Ctrl+K | 選択中の結果のアクションを表示します。入力して候補を絞り込めます                     |
| Esc または別の場所をクリック        | パネルを閉じます                                                                     |
| ⌘Q                                  | Dupin を終了します                                                                   |
| ⌘,                                  | Settings を開きます                                                                  |

<details>
<summary>検索履歴の使い方</summary>

入力を消去する、パネルを閉じる、または検索結果を選ぶと、検索語を Dupin の起動中だけ記憶します。検索欄が空のときに ↑ を押すと、最新の検索語を先頭から呼び出します。続けて ↑ と ↓ を押すと、過去の検索語をたどって空の検索欄に戻れます。メイン検索ではすべてのモードの検索語が対象になり、呼び出した検索語のモードに切り替わります。そのため、直前に閉じたファイル検索を呼び出すと、ファイル検索に戻ります。それ以外のモードでは、そのモードで使った検索語だけをたどります。呼び出した検索語を編集すると、通常の検索結果選択に戻ります。履歴には最大100件を保存します。アプリの順位付けに使う履歴とは別です。

</details>

## 機能

- **検索**：[キーワード](./features/keywords.md)、[アプリ](./features/apps.md)、[最近使った項目](./features/recent-items.md)、[ファイル](./features/files.md)、[フォルダー表示](./features/folder-browsing.md)、[ファイル操作](./features/file-actions.md)、[送る](./features/send-to.md)、[辞書](./features/dictionary.md)、[ウェブ検索](./features/web-searches.md)、[マップ](./features/maps.md)、[計算機](./features/calculator.md)、[カレンダー](./features/calendar.md)、[クリップボード履歴](./features/clipboard.md)、[スニペット](./features/snippets.md)、[絵文字と記号](./features/emoji.md)、[スナップショット](./features/snapshots.md)
- **コマンド**：[スクリプトコマンド](./features/scripts.md)、[ホットキー](./features/hotkeys.md)、[選択したテキストの検索](./features/selected-text.md)、[システムコマンド](./features/system-commands.md)
- **アプリの設定**：[Settings](./features/settings.md)、[外観](./features/appearance.md)、[権限](./features/permissions.md)、[ストレージ](./features/storage.md)、[同期](./features/sync.md)、[アップデート](./features/updates.md)
- **拡張**：[拡張機能](./features/extensions.md)、[サンプル拡張機能](./features/extensions.md#example-extensions)、[応用設定](./features/advanced.md)
- **スクリプトとエージェント**：[コマンドライン](./features/cli.md)、[MCP サーバー](./features/mcp.md)
