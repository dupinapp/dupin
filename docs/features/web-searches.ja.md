# ウェブ検索

キーワードと検索語を入力すると、Google、GitHub、YouTube、または設定したサイトで検索できます。

## 開き方

- キーワード、<kbd>Space</kbd>、検索語の順に入力します。例：`g rust lifetimes`、`gh dupin`、`yt piano`
- `web` と入力して <kbd>Space</kbd> を押し、検索語を入力すると、その語に対応するすべてのウェブ検索を表示します。

## 表示される内容

- 一致するアプリとともに、検索結果を先頭に表示します。
- 各ウェブ検索の行に地球アイコンとキーワードを表示します。
- キーワード、またはその先頭部分（`y` など）を入力すると、検索行を表示します（[キーワード](./keywords.ja.md)）。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/web-searches/alias-dark.png" />
<img alt="gh dupin と入力したパネルに1行だけ表示されています。Search GitHub for dupin という結果に gh キーワードが付いています。" src="../images/web-searches/alias-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/web-searches/every-search-dark.png" />
<img alt="rust の Web Search チップの下に Google、GitHub、Apple Maps、YouTube の各検索がキーワード付きで表示されています。" src="../images/web-searches/every-search-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/web-searches/clip-dark.webp" />
<img alt="gh、Space、dupin と入力すると、dupin の GitHub 検索が表示されます。⌘A と ? を押すと、すべてのウェブ検索がキーワード付きで表示されます。" src="../images/web-searches/clip-light.webp" width="680" />
</picture>

## できること

| キー／操作                        | 動作                                                                     |
| --------------------------------- | ------------------------------------------------------------------------ |
| <kbd>↩</kbd>                      | 既定のブラウザーで検索を開きます                                         |
| キーワードだけの行で <kbd>⇥</kbd> | 空白を追加し、検索語を入力できるようにします                             |
| 選択したテキストで **Send to…**   | テキストを検索できるウェブ検索を表示します（[Send to](./send-to.ja.md)） |

ほかのキー操作は[キー操作](../usage.ja.md#キー操作)を参照してください。

## 補足

- 入力しただけではネットワークリクエストを送りません。Dupin が結果用 URL に検索語を encode し、選択したときだけブラウザーまたは Maps を開きます。
- ウェブ検索の結果は使用履歴による順位付けの対象外です。検索語の呼び出し方は、ほかのアプリ検索と同じです。
- 独自の `web_searches` table を設定すると初期値を置き換えます。[Apple Maps](./maps.ja.md)を残すには、下記の `maps` entry を追加してください。
- Settings → Extensions で **Web Search** 拡張機能を無効にすると、すべてのウェブ検索が無効になります。

## 設定

```toml
web_fallbacks = ["gh"]

[web_searches.gh]
name = "GitHub"
url = "https://github.com/search?q={query}"

[web_searches.maps]
name = "Apple Maps"
url = "maps://?q={query}"

[web_searches.docs]
name = "Rust documentation"
url = "https://doc.rust-lang.org/std/?search={query}"
```

| キー                     | 初期値                                                               | 説明                                                                                                                                                                         |
| ------------------------ | -------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `web_searches.<keyword>` | `g`（Google）、`gh`（GitHub）、`maps`（Apple Maps）、`yt`（YouTube） | ウェブ検索です。表示名 `name` と、`{query}` を1つ含む URL template を指定します。明示的に table を設定すると初期値を置き換えます。`web_searches = {}` ですべて無効にできます |
| `web_fallbacks`          | `[]`                                                                 | キーワードを最大20件、表示順に指定します。アプリ検索のプロバイダーが一致しなかった場合にだけ表示します                                                                       |

[`[aliases]`](./keywords.ja.md#別名) に `goo = "web:g"` のようなエイリアスを加えると、別のキーワードからウェブ検索を使えます。ファイル検索と辞書検索は、それぞれ独自のプロバイダーを使います。

<details>
<summary>URL template</summary>

各項目に表示名と HTTP または HTTPS の URL template を設定します。`{query}` は path、query、fragment のいずれかにちょうど1つ必要です。`maps://?q={query}` という template は Apple Maps を直接開きます。検索語は UTF-8 の URL data に encode します。認証情報を template に含めたり、placeholder を origin に置いたりすることはできません。名前に `{query}` を含めることもできません。

</details>

<details>
<summary>キーワードのルール</summary>

キーワードは ASCII の英字、数字、アンダースコア、ハイフンを最大32文字まで使えます。大文字小文字を区別します。

`in`、設定済みの Dictionary alias、既定の `snip` などの snippet alias がウェブ検索より優先されます。ウェブ検索は拡張機能のキーワードより優先されます（[キーワードの優先順位](./keywords.ja.md#キーワードの割り当て順)）。Calendar search が有効な場合は `cal`、クリップボード履歴が有効な場合は `clip` もウェブ検索より優先されます。

初期設定のものも含め、無効または競合するウェブ検索や、対応する検索がない fallback は通知を出してスキップします。有効な項目は引き続き使えます。変更は使用中の検索にすぐ反映し、設定の再読み込みによってブラウザーを開くことはありません。

</details>

<details>
<summary>仕組み</summary>

ウェブ検索は [`extensions/web-search`](../../extensions/web-search) にある同梱の **Web Search** 拡張機能です。[web search item](./extension-api.ja.md#ウェブ検索)として検索を一覧表示します。Dupin がキーワードを照合し URL を組み立てるため、入力時に拡張機能の応答を待ちません。Dictionary や snippet の alias、または `web_searches` 内の `web` entry など、別のコマンドがキーワード `web` を使う場合は Settings に表示します。`web` と入力してすべての検索を一覧表示する機能だけが使えなくなります。

`dupin ext eject web-search` は拡張機能フォルダーにコピーします。変更しない間は同梱版と同じように動作します。変更するとサードパーティーの拡張機能になり、`config.toml` の `web_searches` と `web_fallbacks` は受け取りません。検索はキーワード `web` の下にだけ表示されます。同梱版、または変更していないコピーだけが alias と fallback をメイン検索に追加し、Send to に検索項目を追加します。ほかの拡張機能が入力内容を受け取る検索を追加することはできません。

</details>
