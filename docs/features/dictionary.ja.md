# 辞書

Dupin は Dictionary.app で有効になっている辞書を使って、単語を調べます。

## 開き方

`define` と入力して <kbd>Space</kbd>、または `d` と入力して <kbd>Space</kbd> を押し、単語を入力します。

## 表示される内容

- 「Define」チップ
- Dictionary.app の文章を整えて表示します。発音、番号付きの意味を含む品詞、イタリック体の用例、「Phrases」や「Origin」などの見出しに分けた項目を表示します。
- どの辞書にも載っていない単語では、定義が見つからないことを表示します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/dictionary/entry-dark.png" />
<img alt="Dictionary モードで serendipity と入力した状態。発音、イタリック体の用例を含む名詞の意味、語源が表示されています。" src="../images/dictionary/entry-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/dictionary/clip-dark.webp" />
<img alt="define と Space を入力すると Define に切り替わります。serendipity と入力すると発音、意味、語源が表示され、→ でアクションを開けます。" src="../images/dictionary/clip-light.webp" width="680" />
</picture>

## できること

| キー／操作                                                        | 動作                                                     |
| ----------------------------------------------------------------- | -------------------------------------------------------- |
| <kbd>↩</kbd>                                                      | Dictionary.app で単語を開きます                          |
| <kbd>→</kbd>、<kbd>⌘K</kbd>、<kbd>⌃K</kbd>、または Actions リンク | アクションを表示します                                   |
| **Open in Dictionary**                                            | Dictionary.app で単語を開きます                          |
| **Copy Definition**                                               | 辞書に記載された定義をそのままコピーします               |
| **Send to…**                                                      | 定義をほかの機能に渡します（[Send to](./send-to.ja.md)） |
| 空の検索欄で <kbd>⌫</kbd>                                         | アプリ検索に戻ります                                     |

ほかのキー操作は[キー操作](../usage.ja.md#キー操作)を参照してください。

## 補足

- Settings → Extensions で `dictionary` パッケージを有効にした場合だけ、`define` で検索できます。無効の場合は、Dictionary が使えないことを表示します。

## 設定

```toml
dictionary_keywords = ["define", "d"] # キーワードの後に Space を押すと単語を調べます
```

| キー                  | 初期値            | 説明                                                                                                 |
| --------------------- | ----------------- | ---------------------------------------------------------------------------------------------------- |
| `dictionary_keywords` | `["define", "d"]` | 辞書検索のエイリアスです。項目の追加、削除、置き換えができます。有効な変更は再起動せずに反映されます |

[`[aliases]`](./keywords.ja.md#別名) または Settings → Keywords からエイリアスを追加することもできます。

<details>
<summary>エイリアスのルール</summary>

エイリアスは空ではなく、前後に空白を含まず、`in` などほかのコマンドのキーワードを使える状態にする必要があります。無効または重複するエイリアスはパネルに表示して無視します。それ以外のエイリアスは引き続き使えます。

</details>

<details>
<summary>辞書の項目表示</summary>

Dupin は Dictionary.app の文章を次のように整えて表示します。

- ラベルの横に発音を表示します。
- 品詞（名詞、動詞など）ごとに小見出しを付け、番号付きの意味（1、2、3 または ①、②、③）をリスト表示します。
- `•` の後に続く細かい意味は、該当する意味の下に表示します。
- 意味の後のコロンまたは `▸` に続く用例をイタリック体で表示します。
- 対義語を太字で表示します。
- 「Phrases」や「Origin」などの項目は、それぞれ独自の見出しにまとめます。

それ以外の形式の文章も段落として表示し、内容を省きません。

</details>

<details>
<summary>仕組み</summary>

Dictionary は、リポジトリの [`extensions/dictionary`](../../extensions/dictionary) に TypeScript で実装された `dictionary` という[同梱拡張機能](./extensions.ja.md#同梱拡張機能)です。[`dictionary` 機能](./extension-permissions.ja.md#辞書)を使って Dictionary Services から単語を調べ、Dupin で表示できる形に整えます。行の詳細には、項目の Markdown を表示します。

Dictionary 自身のコマンドに応答するため、キーワードは `dictionary_keywords` で設定します。`package.json` の `keyword` は使いません。Settings → Extensions には、提供元、パッケージの切り替え、権限とともに組み込みコマンドとして表示されます。読み込みに失敗した場合は、辞書検索の代わりに理由を表示します。

</details>

<details>
<summary>変更する</summary>

拡張機能フォルダーにコピーし、内容を編集してください。

```sh
dupin ext eject dictionary
```

拡張機能フォルダーが有効な間は、[組み込み機能の置き換え](./extensions.ja.md#組み込み機能の置き換え)で説明しているように、コピーした拡張機能が同梱版に代わって辞書検索を行います。同梱パッケージから変更すると、サードパーティーの拡張機能として扱われます。定義を表示するには、パネルで有効にして、単語検索を許可してください。フィクスチャは `dupin ext test ~/.config/dupin/extensions/dictionary` で実行できます。

</details>
