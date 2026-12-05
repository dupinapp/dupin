# Settings

Settings は Dupin の環境設定ウィンドウです。macOS の設定パネルも、アプリと同じように検索できます。

## 開き方

パネルで <kbd>⌘,</kbd> を押すか、`dupin settings` と入力して <kbd>↩</kbd> を押します。[キー操作](../usage.md#keys)を参照してください。

## 表示される内容

- General、Search、Keywords、Snippets、Snapshots、Appearance、Permissions、Sync、Updates などのページを並べたサイドバー
- サイドバー上部の **Search settings**
- サイドバー下部の **Show Welcome** と **Acknowledgements**
- General の下部にある **Advanced**。System Command Automation、匿名の使用状況 ping、Relaunch、Configuration など、変更する機会が少ない項目を表示します。
- 読み取り専用の `config.toml` で設定した行はロックされ、**Managed by Nix** または **Set in config.toml** と表示されます。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/general-dark.png" />
<img alt="Settings → General に hotkey、selection hotkey、display、position、rows、input source、launch at login が表示されています。下に Advanced が折りたたまれ、サイドバーに各ページが並びます。" src="../images/settings/general-light.png" width="760" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/search-dark.png" />
<img alt="Settings → Search に Calculator、Currency conversion、Recent items、Calendar search、Clipboard history、Snippet pasting の切り替えが表示されています。" src="../images/settings/search-light.png" width="760" />
</picture>

## できること

| キー／操作                                                               | 動作                                                                                                                                                                                                                    |
| ------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| パネルで <kbd>⌘,</kbd>                                                   | Settings を開きます                                                                                                                                                                                                     |
| `bluetooth` などの設定パネル名を入力して <kbd>↩</kbd>                    | System Settings の該当パネルを開きます                                                                                                                                                                                  |
| **Search settings**／<kbd>⌘F</kbd>                                       | **Search settings** にフォーカスします。Snapshots と Extensions では、ページ内検索が使える場合、<kbd>⌘F</kbd> でページ専用の検索欄にフォーカスします。<kbd>Tab</kbd> またはクリックでサイドバーの検索欄に移動できます。 |
| 設定検索で <kbd>↑</kbd>／<kbd>↓</kbd>、<kbd>Return</kbd>、<kbd>Esc</kbd> | 検索結果を選択、移動、または検索語を消去します                                                                                                                                                                          |
| Settings → Keywords                                                      | すべてのキーワードを表示し、各コマンドを開く[ショートカット](./keywords.md#shortcuts)を記録します。[エイリアス](./keywords.md#aliases)、Dictionary と snippet のキーワードも編集できます                                |
| Settings → Snippets                                                      | すべての[スニペット](./snippets.md#adding-and-editing)を表示します。Dupin に保存したスニペットの追加、編集、削除ができ、`config.toml` が読み取り専用かどうかも確認できます                                              |
| **Rows**                                                                 | リストがスクロールする前にパネルへ表示する検索結果の行数、または **Auto** を設定します。**Use N** は、パネルを開いたディスプレイに推奨される行数を選びます。[行数](../configuration.md#rows)を参照してください          |
| General → **Up key / Down key**                                          | リスト内で <kbd>↑</kbd>／<kbd>↓</kbd> として使うキーの組み合わせを記録します。[上下移動キー](../configuration.md#up-and-down-keys)を参照してください                                                                    |
| **Launch at login**                                                      | ログイン時に Dupin を起動します。[ログイン時に起動](#launch-at-login)を参照してください                                                                                                                                 |
| **Anonymous usage ping**                                                 | 公式リリースが1日1回送る匿名 ping を無効にします。**Details** から[テレメトリー](./telemetry.md)を開けます                                                                                                              |
| **Relaunch**                                                             | Dupin を再起動します。ダウンロード済みの更新があれば、先に適用します                                                                                                                                                    |
| General → Advanced → Configuration → **Open file**                       | 既定のエディターで config.toml を開きます                                                                                                                                                                               |
| General → Advanced → Configuration → **Open folder**                     | Finder でファイルのあるフォルダーを表示します。存在しない場合は作成します。`extensions/` と `shaders/` もここにあります                                                                                                 |
| **Show Welcome**                                                         | [初回起動時](#first-run)の案内をもう一度表示します                                                                                                                                                                      |
| **Acknowledgements**                                                     | Dupin に含まれるオープンソースコードやデータのライセンスと著作権表示を開きます                                                                                                                                          |

## 補足

- 書き込み可能な場合、Settings は `config.toml` に保存します。読み取り専用の場合は、ほかの変更を Dupin の[暗号化ストレージ](./storage.md)に保存します。保存先と優先順位は[設定](../configuration.md)を参照してください。
- Search settings はページ間の設定名と関連語を検索しますが、値は変更しません。個人用スニペットの本文と Sync のパスフレーズは検索対象外です。
- ランチャーで macOS の設定パネルを検索しただけでは開きません。選択してください。

<details>
<summary>macOS の設定パネル</summary>

インストールされている macOS が設定拡張として宣言し、設定 URL scheme から開くことを明示的に許可するパネルを検索します。利用できるパネルと名前は macOS のバージョンによって異なります。検索だけで設定を開いたり変更したりすることはありません。

`dupin settings` は <kbd>⌘,</kbd> と同じウィンドウ切り替えを使います。

</details>

<details>
<summary>ロックされた行</summary>

書き込み可能な場合、Settings は `config.toml` に保存します。読み取り専用の場合、Settings が設定するキーはロックされます。ファイルが Nix store 内を指すと **Managed by Nix**、それ以外は **Set in config.toml** と表示します。ほかの変更は Dupin の[暗号化ストレージ](./storage.md)に保存します。

</details>

<details>
<summary>Acknowledgements</summary>

Dupin.app には `Contents/Resources/ThirdPartyNotices.txt` として表示内容が含まれています。`dupin --licenses` でも同じ内容を表示できます。

</details>

## 初回起動

初めて起動すると、短い案内とともに Settings が開きます。ホットキーの選択、ログイン時に起動する設定、[匿名の使用状況 ping](./telemetry.md)の送信内容と無効化方法、モード切り替えキーの説明を確認できます。

> [!TIP]
> <kbd>⌘Space</kbd> は Spotlight のショートカットでもあります。Dupin に割り当てるには、System Settings → Keyboard → Keyboard Shortcuts → Spotlight で Show Spotlight search を無効にするか、別のホットキーを選んでください。押したキーの組み合わせを別のアプリが使っている場合、Dupin はそのアプリ名を表示します。

<details>
<summary>案内を表示するタイミング</summary>

案内は一度だけ表示します。Dupin を以前使ったことがある場合は表示しません。具体的には、[暗号化ストレージ](./storage.md#built-in-namespaces)に使用履歴がある場合、または `~/Library/Application Support/Dupin` に以前の `history.json` があり、まだ移行していない場合です。最後の手順では[Settings → Sync](./sync.md)を案内しますが、同期について質問することはありません。サイドバーの **Show Welcome** で再表示できます。

</details>

## ログイン時に起動

Settings → General で **Launch at login** を切り替えます。macOS の承認が必要な場合は **Open Login Items** を選び、System Settings で Dupin を許可してください。Settings に戻ると状態を更新します。

Settings → General → Advanced の **Relaunch** を選ぶと Dupin を再起動します。更新がダウンロード済みの場合は、再起動時に適用します。

> [!NOTE]
> この設定は macOS が管理します。署名済みアプリが Nix store の外にある場合に利用できます。Nix では `launchd.enable` を使います。[設定 › Nix](../configuration.md#nix)を参照してください。
