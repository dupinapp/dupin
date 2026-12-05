# スニペット

日付、時刻、クリップボードの内容を差し込んで、保存したテキストをコピーまたは貼り付けます。

## 開き方

`snip`と<kbd>Space</kbd>を押し、名前やキーワードを入力して絞り込みます。

## 表示内容

- **Snippets**チップ。
- 先頭の**Add Snippet**行。
- 各スニペットの名前、キーワード、テキストの冒頭。`config.toml`のスニペットには**config.toml**タグが付きます。
- よく使うスニペットは、アプリと同じように上位に表示します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/snippets/list-dark.png" />
<img alt="スニペット一覧。Add Snippetに続いてHome address、Quote the clipboard、Email signature、Checked stampが並び、それぞれのキーワード、テキストの冒頭、config.tomlタグが表示されています。" src="../images/snippets/list-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/snippets/clip-dark.webp" />
<img alt="snipとSpaceを入力するとスニペットが並びます。↓で移動し、sigと入力するとEmail signatureだけが表示されます。" src="../images/snippets/clip-light.webp" width="680" />
</picture>

## 操作

| キー／操作                                 | 内容                                                                                                                         |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------- |
| <kbd>↩</kbd>                               | プレースホルダーを置き換えたテキストをコピーしてパネルを閉じます。**Paste snippets**が有効なら、使用中のアプリに貼り付けます |
| <kbd>⌘↩</kbd>                              | **Paste snippets**が有効なら、テキストをコピーするだけです                                                                   |
| <kbd>→</kbd>、<kbd>⌘K</kbd>、<kbd>⌃K</kbd> | 操作一覧を表示します                                                                                                         |
| **Paste into Front App**                   | **Paste snippets**が有効なら貼り付けます                                                                                     |
| **Copy to Clipboard**                      | コピーします                                                                                                                 |
| **Edit Snippet**、**Delete Snippet**       | 自分で追加したスニペットを編集、または確認後に削除します                                                                     |
| **Add Snippet**                            | 新しいスニペットの入力画面を開きます。すべての行から開けます                                                                 |
| 検索欄が空のときに<kbd>⌫</kbd>             | アプリ検索に戻ります                                                                                                         |

その他のキー操作は[キー操作](../usage.md#keys)を参照してください。

### 追加と編集

**Add Snippet**で名前、キーワード、テキストを入力します。設定 → Snippetsではすべてのスニペットを表示し、Dupinに保存するものを追加、編集、削除できます。

| キー／操作                  | 内容                       |
| --------------------------- | -------------------------- |
| <kbd>⇥</kbd>、<kbd>⇧⇥</kbd> | 次／前の入力欄に移動します |
| テキスト欄で<kbd>↩</kbd>    | 改行します                 |
| <kbd>⌘↩</kbd>               | 保存します                 |
| <kbd>Esc</kbd>              | 保存せずに閉じます         |

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/snippets-dark.png" />
<img alt="設定 → Snippets。Add Snippetの下にHome address、Quote the clipboard、Email signature、Checked stampが並び、それぞれキーワードとテキスト、From config.tomlの表示があります。" src="../images/settings/snippets-light.png" width="760" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/snippets/add-dark.webp" />
<img alt="Add Snippetでフォームが開きます。名前、Tab、キーワード、Tab、テキストの順に入力し、⌘Returnで保存します。" src="../images/snippets/add-light.webp" width="680" />
</picture>

## 注意点

- ほかのアプリで入力している最中に、スニペットを自動展開することはありません。
- 貼り付けにはAccessibilityアクセスが必要です。設定 → 検索で**Paste snippets**を有効にすると、必要に応じてアクセスを要求します。`config.toml`で`snippet_paste`を設定した場合は、アクセスが必要な最初の貼り付け時に要求します。アクセスできない間はテキストをコピーします。
- 追加したスニペットは[暗号化ストレージ](./storage.md)に保存し、`config.toml`には書き込みません。[同期](./sync.md)が有効ならほかのMacにも同期します。
- ストレージまたは`config.toml`に同じキーワードがある場合は拒否し、入力欄の下にメッセージを表示します。
- ランチャーのフォームで編集できるテキストは最大16 KiBです。これより長いスニペットは設定で編集します。行にEdit Snippetは表示しません。

## 設定

`config.toml`にも読み取り専用のスニペットを宣言できます。保存済みのものと並べて表示し、設定画面やランチャーからは変更しません。`snippets`の各項目では短いキーワードをキーにし、コピーするテキストと任意の表示名を設定します。

```toml
snippet_keywords = ["snip"] # どのキーワードでも入力後にSpaceを押すと検索できます
snippet_paste = false # スニペットでEnterを押したとき、使用中のアプリにも貼り付けるか

[snippets.sig]
name = "Email signature"
text = """
Best wishes,
Sherlock"""

[snippets.stamp]
text = "Checked on {datetime}"

[snippets.quote]
name = "Quote the clipboard"
text = "> {clipboard}"
```

| キー                      | 既定値     | 意味                                                                                                                                                   |
| ------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `snippet_keywords`        | `["snip"]` | Snippets検索の別名。[`dictionary_keywords`](./dictionary.md#configuration)と同じ規則に従い、`[aliases]`（[別名](./keywords.md#aliases)）と併用できます |
| `snippet_paste`           | `false`    | <kbd>↩</kbd>で<kbd>⌘V</kbd>も押し、使用中のアプリに貼り付けます。設定 → 検索 → **Paste snippets**                                                      |
| `snippets.<keyword>.name` | なし       | 任意の表示名。最大80文字                                                                                                                               |
| `snippets.<keyword>.text` | なし       | 必須のテキスト。最大64 KiB                                                                                                                             |

| プレースホルダー | 置き換え後                                         |
| ---------------- | -------------------------------------------------- |
| `{date}`         | 現地の日付。例：`2026-01-31`                       |
| `{time}`         | 24時間表記の現地時刻。例：`09:05`                  |
| `{datetime}`     | 日付と時刻。例：`2026-01-31 09:05`                 |
| `{clipboard}`    | クリップボードのテキスト。テキストがない場合は空欄 |

プレースホルダーは一覧表示時ではなく、使用時に置き換えます。それ以外の波括弧は通常の文字なので、コードのスニペットでエスケープする必要はありません。Dupinは`{clipboard}`を使うスニペットの場合だけ、クリップボードを読み取ります。

<details>
<summary>上限</summary>

キーワードは大文字・小文字を区別し、最大32バイト、空白なしです。名前は最大80文字、テキストは必須で最大64 KiBです。ストレージと`config.toml`をあわせて最大10000件、キーワード・名前・テキストの合計は最大1 MiBです。無効な項目や、キーワード順に上限を超えた項目はパネルに通知してスキップします。残りは引き続き使用できます。保存済みスニペットも同じ条件で検証します。開いているスニペット検索を含め、変更はすぐ反映します。

</details>

<details>
<summary>例外的な動作</summary>

- スニペットが1つもない場合、未使用の機能が邪魔にならないよう、キーワード入力中の候補にも`?`の一覧にもSnippetsを表示しません。キーワードは使えます。`snip`とSpaceを入力すると、最初の項目を追加する**Add Snippet**が表示されます。
- 貼り付けのアクセスがまだない場合、次回以降の試行でも許可方法を知らせます。設定 → 検索に、システム設定 → プライバシーとセキュリティ → アクセシビリティを開くボタンを表示します。

</details>

<details>
<summary>config.tomlと保存済みスニペット</summary>

`config.toml`とストレージに同じキーワードの項目がある場合、`config.toml`の項目を表示して使用し、そのキーワードを通知します。ファイルで宣言した内容を保存済み項目が黙って置き換えないためです。保存済みの項目は設定 → Snippetsで名前を変更してください。[同期](./sync.md)でも同じ規則を適用し、各Macの`config.toml`の項目を優先します。同期はしません。

ファイルが書き込み可能な場合も、Home Managerが読み取り専用にした場合も、Dupinは`config.toml`の項目を書き換えません。設定 → Snippetsではそのまま表示します。Dupinに保存する場合は、画面で追加した後、ファイルの項目を削除してください。

</details>

<details>
<summary>仕組み</summary>

SnippetsはDupin.appに同梱されたTypeScriptパッケージ[`extensions/snippets`](../../extensions/snippets)で、[同梱拡張機能](./extensions.md#bundled-extensions)として動きます。`snip`と`snippet_keywords`に応答します。設定 → Extensionsでは、提供元、パッケージのスイッチ、アクセス許可とともに組み込みコマンドとして表示します（[組み込み拡張機能の置き換え](./extensions.md#overriding-a-built-in)を参照）。

パッケージは`config.toml`やストレージを直接読みません。Dupinがスニペットを検証し、有効な項目と出所（`"source": "config"`または`"stored"`）、`snippet_paste`を、読み取り専用の[`ctx.preferences`](./extension-api.md#itemsctx)としてパッケージに渡します。パッケージは[`items()`](./extension-api.md#itemsctx)で一覧を一度登録し、変更時だけ更新します。Dupin自身が名前とキーワードを検索するため、入力のたびに拡張機能コードを実行しません。

各行のコピーと貼り付け操作には[テンプレート](./extension-api.md#templates)を使います。Dupinは選択時にプレースホルダーを置き換えるため、拡張機能は時刻やクリップボードを読みません。貼り付けは`clipboard:paste`、編集は`snippets`のアクセス範囲を使い、同梱パッケージには最初から許可します。Accessibilityアクセスを求めるのは、上記のとおりDupinです。

</details>

<details>
<summary>ストレージ</summary>

保存済みスニペットはDupinの[暗号化ストレージ](./storage.md)の`snippets`名前空間に、キーワードをキーとして1件ずつ保存します。[同期設計](../design/sync.md#snippets)で定義し、[同期](./sync.md)が有効なら同期します。同じキーワードを編集した場合は、後の編集が優先されます。

Dupinは起動時にワーカースレッドで読み取ります。保存済み項目が一度もないMacでは、そのためにストレージキーを読みません。フォームの保存と削除操作は[`snippets`機能](./extension-permissions.md#snippets)を呼び出します。選択した操作だけが使用できます。Dupinは項目を検証・保存し、操作が応答する前にパッケージへ新しい一覧を渡すため、すぐ一覧に反映されます。

</details>

<details>
<summary>動作を変更する</summary>

一覧の表示方法を変えるには、パッケージを拡張機能フォルダーにコピーして編集します。

```sh
dupin ext eject snippets
```

拡張機能フォルダーが有効なら、同梱版の代わりにコピーがキーワードへ応答します（[組み込み拡張機能の置き換え](./extensions.md#overriding-a-built-in)）。同梱版と異なるコピーはサードパーティー拡張機能となります。Dupinからスニペットを受け取ったり、テンプレートを置き換えてもらったりしません。貼り付けや保存済みスニペットの変更を許可するまで、DupinはAccessibilityアクセスをmacOSに要求したり、変更を保存したりしません。コピーを削除すると元に戻ります。`dupin ext test`で`extensions/snippets/fixtures`の[fixture](./extension-testing.md#fixtures)を再生します。fixtureの`snippets`呼び出しも、Dupinと同様にパッケージへ渡す一覧を変更します。

</details>
