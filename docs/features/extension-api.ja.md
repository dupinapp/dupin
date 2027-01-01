# 拡張API

拡張機能のモジュールは Dupin が呼び出すものをエクスポートします。`search` は各クエリに応答し、`items` はそれ自体に一致するカタログを Dupin に渡し、`actions`、`views`、`events` は選択したもの、パッケージが開くページ、および Dupin が監視する内容を処理します。 [`sdk/dupin.d.ts`](../../sdk/dupin.d.ts)はすべてを宣言します。

```js
export function search(query) {
	const input = query.trim();
	if (!input) return [];
	const count = input.split(/\s+/u).length;
	return [{ title: `${count} words`, text: String(count) }];
}
```

| 輸出                 | デュパンはそれをそう呼んでいます                            | 返品                                                       |
| -------------------- | ----------------------------------------------------------- | ---------------------------------------------------------- |
| `search(query, ctx)` | キーワードの後のキーストロークごとに                        | [Items](#searchquery-ctx), a list or sections              |
| `items(ctx)`         | On first use, then after `ttl` or `items.invalidate()`      | A [catalogue](#itemsctx) Dupin matches itself              |
| `actions`            | When you choose a `run` action or submit a form             | A toast, `hide`, `paste` or an [effect](#effects-on-pages) |
| `views`              | When a `push` opens a page                                  | A [list, detail or form](#views-and-forms)                 |
| `events`             | デュパンが荷物を監視している何かが起こるとき                | Nothing; see [Events](#events)                             |
| `filters`            | When [`[advanced]`](./advanced.ja.md#拡張機能) composes one | 試合または注文                                             |

マニフェストの説明は[拡張機能マニフェスト](./extension-manifest.ja.md)、host serviceの説明は[拡張機能の機能](./extension-permissions.ja.md)を参照してください。

<details>
<summary>検索またはアイテム</summary>

モジュールは `search`、`items`、またはその両方をエクスポートします。それぞれは関数または `async` 関数にすることができます。計算や検索など、クエリから計算する必要があるものには `search` を使用し、ブックマークやクリップボード履歴などのリストには `items` を使用します。Dupin は、パッケージを実行せずに、入力時にアプリと同じマッチャーと使用率ランキングを使用して照合します。両方を含むパッケージでは、最初に `search` がクエリに対して計算するものをリストし、次にカタログの一致をリストします。

</details>

<a id="searchquery-ctx"></a>

## `search(query, ctx)`

`search` は、キーワードの後に​​入力されたテキストを受け取り、項目を返します。結果がない場合は `[]` を返します。

| アイテムフィールド | 意味                                                       |
| ------------------ | ---------------------------------------------------------- |
| `title`            | 必須。 1 行、最大 512 バイト。                             |
| `subtitle`         | 最大2,048バイト。                                          |
| `url`              | **URLを開く**で開きます。                                  |
| `text`             | **コピー** は、最大 16 KiB までコピーします。              |
| `icon`             | An image in the package, or `sf:` and an SF Symbol's name. |
| `detail`           | Shown while the row is selected; see [Details](#details).  |
| `actions`          | More actions; see [Actions](#actions).                     |

<details>
<summary>受信するものと返すもの</summary>

`search` は、キーワードの後に​​入力されたテキストと、固定された `ctx` を受け取ります。その `limit` は Dupin が表示する行数です。見出しの下の項目については項目の配列 `{ type: "list", items: [...] }` または `{ sections: [{ title, items }, ...] }` を返します (`type` は省略される場合があります)。マニフェストで [`emptyQuery`](./extension-manifest.ja.md).

Enter を押すと最初のアクションが実行されます。項目に `url` がある場合は **URL** を開き、`text` がある場合は **Copy**、次に `actions` の順です。 → または ⌘K を押すとすべてがリストされます。

</details>

<details>
<summary>各項目フィールド</summary>

| アイテムフィールド | 限界                    | 意味                                                                                                                                                                                                                               |
| ------------------ | ----------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `title`            | 1行、512バイト          | 必須。                                                                                                                                                                                                                             |
| `subtitle`         | 2,048バイト             |                                                                                                                                                                                                                                    |
| `id`               | 128バイト               | Unique among the items. Optional for `search`, where Dupin numbers items without one; required for `items`.                                                                                                                        |
| `url`              | 2,048バイト             | An `http`, `https` or `dict://` URL, or from `search` or a view a link the same call's [calendar](./extension-permissions.ja.md#カレンダー) or [contacts](./extension-permissions.ja.md#連絡先) reads gave: **Open URL** opens it. |
| `text`             | 16 KiB                  | **コピー** でコピーします。                                                                                                                                                                                                        |
| `icon`             |                         | An image in the package or `sf:` and an SF Symbol's name, such as `sf:star.fill`.                                                                                                                                                  |
| `image`            |                         | A stored image, by its handle, in place of `icon`; see [Images](#images).                                                                                                                                                          |
| `section`          | 1行、128バイト          | アイテムがその下にリストされる見出し。                                                                                                                                                                                             |
| `detail`           |                         | `{ image, markdown, metadata }`, shown while the row is selected; see [Details](#details).                                                                                                                                         |
| `actions`          | 全部で8つ               | More actions, after the ones `url` and `text` add; see [Actions](#actions).                                                                                                                                                        |
| `accessories`      | 三つ                    | At the row's end; see [Accessories](#accessories).                                                                                                                                                                                 |
| `answer`           | 1行または2行、512バイト | From `search` or a [view](#views-and-forms) only: shown beside the `title` as two values, as a calculation is.                                                                                                                     |

</details>

<details>
<summary>アイテムルール</summary>

- `icon`は、`package.json`を基準としたパッケージ内のイメージです（`assets/repo.png`など）:`.png`、`.jpg`、`.jpeg`、`.svg`、`.pdf`または`.icns`ファイル。 `sf:` 記号が行のテキストの色で描画されます。 macOS という名前には、何も描画しないことを表すシンボルがありません。
- リストの`sections`の項目には、セクションのタイトルが`section`として付けられます。
- アクションのない項目は表示されますが何も行いません。 [`push`](#views-and-forms) アクションにより、パッケージ自体のビューが開きます。
- すべての値がチェックされます。不明なフィールド、間違ったタイプの値、空の `text`、または別のスキームを使用した URL は、項目とフィールドを示す行が表示され、回答全体として不合格となります。

</details>

<a id="accessories"></a>

### アクセサリ

最大 3 つのアクセサリが列の端にあり、それぞれが 1 つのキーを持つオブジェクトです。

| アクセサリー    | ショー                                                                                                                                    |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `{ text }`      | テキストそのまま: 1 行最大 64 バイト。                                                                                                    |
| `{ tag }`       | アクセントカラーのラベルとしてのテキスト: 1 行最大 64 バイト。                                                                            |
| `{ freshness }` | How long ago the row's data was read, from milliseconds since the epoch as `Date.now()` gives them: `12 s ago`, `5 min ago`, `2 h ago`.   |
| `{ state }`     | `"offline"`, shown as a red **Offline** label, for a source that can't be reached, or `"stale"`, an orange **Stale** label, for old data. |

<details>
<summary>鮮度と状態</summary>

デュパンは、行を描画するたびに、独自のクロックによって新鮮さを書き込みます。そのため、デュパンが保持しているカタログの行は、`items` が答えたときではなく、現在何年かを示します。時計より進んだ時間は `0 s ago` と読み取られます。 `dupin ext render` および `dupin ext test` は器具のクロックを使用します。言葉と色はデュパンのもので、明るいときも暗いときもすべてのパッケージで同じです。したがって、パッケージには、その行をどのように描画するかではなく、その行がどのような状態にあるかが示されます。

```js
export async function items() {
	const read = Date.now();
	const { ok, services } = await poll();
	return {
		ttl: 10,
		items: services.map((service) => ({
			id: service.name,
			title: service.name,
			accessories: [{ freshness: read }, ...(ok ? [] : [{ state: 'offline' }])],
		})),
	};
}
```

</details>

<a id="itemsctx"></a>

## `items(ctx)`

`items` はカタログ全体を返します。Dupin はカタログ全体を保持し、入力時に照合し、アプリと同様に使用状況に応じてランク付けします。すべての項目には、リストが変更されても保持される `id` が必要です。

```js
export function items() {
	return {
		ttl: 3600,
		items: [
			{
				id: 'dupin',
				title: 'Dupin',
				keywords: ['launcher'],
				url: 'https://github.com/dupinapp/dupin',
			},
		],
	};
}
```

| 分野        | 意味                                                         |
| ----------- | ------------------------------------------------------------ |
| `ttl`       | デュパンが再度尋ねるまでの秒数、1 ～ 86,400。                |
| `keywords`  | 項目を検索する単語をさらに 16 個追加します。                 |
| `time`      | When the item is from; the subtitle starts with `5 min ago`. |
| `webSearch` | Makes the item a [web search](#web-searches).                |

<details>
<summary>カタログのリストとランク付け方法</summary>

`items` は項目の配列、または `search` の場合は `items` または `sections` を含むリストを返します。これは、最初の使用時に、独自のホストのキーワードで実行されるため、最初の読み込みが遅くてもメイン検索のパッケージが保持されることはありません。再度実行されるのは、その 4 以降か、アクションまたはイベント ハンドラーの 1 つが無効化した場合のみです。その `ttl` だけが経過すると、Dupin は保持している行を照合し続けながら、バックグラウンドで独自のホストで再度質問するため、遅いプログラムが他のパッケージの検索を保留することはなく、その間カタログが無効化されない限り答えを受け取ります。そのため、タイピングがそれを待つことはありません。パネルにカタログがリストされている間、Dupin は 6 が通過するたびにキーストロークなしで再度質問し、返された内容で現在のクエリを再度検索します。パネルが非表示になるか先に進むと、そのパネルがリストされる次の検索を待ちます。 2 秒ごとにプロセスを実行するなど、短い `ttl` を持つカタログは、閲覧している間は最新の状態を維持し、閲覧しなければ費用はかかりません。

キーワードとスペース (`bm` など) を入力すると、カタログがそのセクションの下に独自の順序でリストされます。さらに入力すると、アプリのランク付けに応じて、タイトルまたはキーワードの一致度に基づいてすべてのアイテムがランク付けされ、そのクエリに対して最も頻繁に選択したアイテムが最初に表示されます。その後、見出しは 1 つのランク付けされたリストに置き換わります。

すべてのカタログ項目には、リストが変更されても保持される `id` が必要です。Dupin はそれによって更新を適用し、それによって選択した項目を記憶するため、ポジションは 1 つの項目の履歴をその場所に代わるものに引き渡します。

</details>

<details>
<summary>リストフィールドとctx</summary>

| リストフィールド | 価値                                                                                                                                       |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `ttl`            | 秒、1 ～ 86,400。デュパンは、上と同じように、彼らが通り過ぎると、後ろでもう一度尋ねます。これがないと、カタログは無効になるまで残ります。  |
| `cursor`         | Up to 256 bytes of the package's choosing, handed back as `ctx.cursor` the next time Dupin asks.                                           |
| `more`           | `true` when this is only the first part: Dupin asks again at once with `ctx.reason` `"more"` and the cursor, and keeps the parts together. |

`ctx` は凍結されています:

| `ctx` field   | 価値                                                                                                                                                        |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `cursor`      | The last answer's, or `null` when Dupin holds nothing.                                                                                                      |
| `reason`      | `"load"` when Dupin holds no catalogue, `"more"`, `"expired"` after `ttl`, or `"invalidated"` after an action or event handler called `items.invalidate()`. |
| `preferences` | The package's [preferences](./extension-manifest.ja.md#設定項目).                                                                                           |

</details>

<details>
<summary>カタログアイテムフィールド</summary>

| アイテムフィールド | 価値                                                                                                                                          |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `keywords`         | 同様にアイテムを検索する最大 64 バイトの最大 16 ワード。アプリのエイリアスと同様に、一致はタイトル上の同じ一致のすぐ下にランクされます。      |
| `aliases`          | ショートコードなどの他の名前は、同じ制限の下で、タイトルと同じランクになります。                                                              |
| `matchText`        | Up to 64 KiB of text that [matching words](#matching-words) finds the item by; it never shows.                                                |
| `time`             | Milliseconds since the epoch, as `Date.now()` gives them. The subtitle starts with how long ago that was, written each time: `5 min ago · …`. |
| `file`             | 絶対パス: 項目にはそのファイルの Finder アイコンが表示され、ファイルが存在しない間は **使用不可** として表示されます。                        |
| `webSearch`        | Makes the item a [web search](#web-searches).                                                                                                 |

`file` が付いた項目には、`icon` または `image` がない限り、そのファイルの Finder アイコンが表示されます。また、ファイルがなくなると、そのアイコンや画像、または `needsFile` アクションは表示されず、**利用不可**として表示されます。この項目にはファイルのみが表示されます。Dupin は、Dupin ではなく拡張機能がパスを選択しているため、自分で見つけたファイルに対して提供するアクション (開く、ゴミ箱に移動する、送信先から共有するなど) を追加しません。

</details>

<details>
<summary>部品、サイズ、タイミング</summary>

1 つの回答には最大 500 項目と 1 MiB のテキストが含まれるため、より大きなカタログには `more` が含まれる部分が含まれます。デュパンは、各項目またはテキストで終わる完全なカタログに必要なだけのパーツを取り、さらに追加が続くとカタログを削除します。最初の部品も含め、すべての部品は Dupin が要求した検索を行う 2 秒以内に到着する必要があるため、部品には時間ではなく、より多くのアイテムを収納できるスペースが確保されます。

Dupin は各カタログをメモリ内に最大 10,000 アイテムと 8 MiB のテキスト、およびすべての拡張子全体で 24 MiB を保持します。それを超えると、最も最近使用されていないカタログが削除され、次に使用するときに再度要求されます。ファイルへの編集を含めてパッケージを再ロードすると、空のカタログが開始されます。ディスクには何も書き込まれません。Dupin の起動後にカタログを再構築するには 1 回の呼び出しが必要で、カタログを保持しておくと、クリップボード履歴などのパッケージのリストがパッケージの指示を超えてディスク上に残ります。再起動後も存続する必要があるリストは、パッケージの [`storage`](./extension-permissions.ja.md#ストレージ) (`items` で読み取られます) 内に存在します。

環境設定を変更するとカタログが削除されるため、次回使用するときにカタログも一緒にリストされます。

</details>

<details>
<summary>使用できるアイテム</summary>

`items` は `search` と同様にホスト サービスに到達します。ユーザーがアクションを選択したからではなく、入力中に実行されるため、アクションを必要としないユーザーが許可したもの (ファイル、GET および HEAD、辞書、カレンダー、連絡先、書き込みと削除のいずれも必要ない `storage`、およびプロファイル `background` が宣言されているプログラム) が使用される可能性があり、クリップボードの読み取りなど、選択したアクションが必要なものはすべて `needs-activation` で失敗します。同意が必要なリクエストには、キーワードの下に質問が表示されます。

カタログは、読み取られたアクセスに属します。スコープを取り消すか拡張機能をオフにするとカタログが削除され、スコープでもカタログが削除されます。どちらにしても、次回の使用では最初から `reason` `"load"` で要求されます。

</details>

<details>
<summary>セクションを含む例</summary>

```js
export function items() {
	return {
		ttl: 3600,
		sections: [
			{
				title: 'Projects',
				items: [
					{
						id: 'dupin',
						title: 'Dupin',
						keywords: ['launcher'],
						url: 'https://github.com/dupinapp/dupin',
					},
				],
			},
		],
	};
}
```

</details>

### アップデート

`{ type: "update", … }` と答えると、すべてを再送信するのではなく、Dupin が保持するカタログが `id` (`prepend`、`append`、`replace`、`remove`) ずつ変更されます。

<details>
<summary>フィールド、例、エッジケースを更新する</summary>

クリップボード履歴などの長くて忙しいリストでは、すべてが再送信されることはありません。

```js
export function items(ctx) {
	if (ctx.reason === 'load') return { items: everything(), cursor: latest() };
	return {
		type: 'update',
		append: since(ctx.cursor),
		remove: forgotten(ctx.cursor),
		cursor: latest(),
	};
}
```

| 更新フィールド | する                                                                           |
| -------------- | ------------------------------------------------------------------------------ |
| `prepend`      | Dupin が保持していないアイテムを、独自の順序で他のアイテムより先に追加します。 |
| `append`       | それらを他のものの後に追加します。                                             |
| `replace`      | それらの ID を持つアイテムを所定の位置に交換します。                           |
| `remove`       | ドロップする ID をリストします。                                               |

Dupin が保持しない ID は `remove` では無視され、削除された ID は同じ更新で再び表示される可能性があるため、削除して先頭に追加すると先頭に移動します。 Dupin が既に保持している ID を追加する更新、または保持していない ID を置き換える更新は完全に拒否されます。Dupin は失敗を示し、カタログを削除し、カーソルなしで `reason` `"load"` を使用して最初から再質問します。 `items` の障害も同様です。

</details>

<a id="matching-words"></a>

### 一致する単語

マニフェストに `"match": "words"` を指定すると、入力されたすべての単語を保持する項目がカタログ独自の順序で保持されます。

<details>
<summary>詳細</summary>

照合では大文字と小文字が無視され、項目のタイトル、キーワード、または `matchText` 内の任意の場所が検索され、タイトル内の単語が強調表示されます。ピックがそのようなカタログを並べ替えることはなく、そのアイテムは使用ランキングから除外されます。

</details>

### 主な検索

マニフェストに `"defaultSearch": true` を指定すると、カタログは最大 8 行でアプリ間でランク付けされたメイン検索にも応答します。パッケージは、そこに入力された内容を認識することはありません。

<details>
<summary>マッチングとロードの方法</summary>

行は、アプリと同じマッチャーと使用法によってランク付けされます。同等の一致の間では、アプリが最初に表示され、次に拡張機能がフォルダーの順序で表示されます。 [words](#matching-words) と一致するカタログは独自の順序を維持するため、その行は代わりにアプリの後に来ます。 Dupin は保持しているカタログと一致するため、`search` が呼び出されることはありません。

メイン検索からカタログをロードすると、キーワードの下で行われる場合と同様にホスト サービスに到達しますが、メイン検索は同意を求めることはありません。同意の有無にかかわらずロードに失敗したカタログはカタログから除外され、その失敗と質問が独自のキーワードで表示されます。メイン検索では、アクセスが変更されるか、無効になるか、キーワードによってロードされるまで、失敗したカタログを再度尋ねることはありません。そのため、キーストロークごとに呼び出しコストはかかりません。

</details>

<a id="web-searches"></a>

### ウェブ検索

`webSearch` のカタログ アイテムは [Web 検索](./web-searches.ja.md): Dupin が URL 自体を入力して開くため、URL を入力してもパッケージは呼び出されません。

```js
webSearch: { alias: 'docs', url: 'https://doc.rust-lang.org/std/?search={query}', title: 'Search Rust documentation for {query}' }
```

<details>
<summary>フィールド、例およびルール</summary>

```js
export function items() {
	return [
		{
			id: 'docs',
			title: 'Search Rust documentation',
			subtitle: 'docs',
			webSearch: {
				alias: 'docs',
				url: 'https://doc.rust-lang.org/std/?search={query}',
				title: 'Search Rust documentation for {query}',
				fallback: 0,
			},
		},
	];
}
```

| `webSearch` | 価値                                                                                                                                     |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `alias`     | Required. Up to 32 ASCII letters, digits, `_` or `-`, matched case-sensitively. A keyword, and an earlier item's alias, take precedence. |
| `url`       | Required. An `http` or `https` URL with one `{query}`, or exactly `maps://?q={query}`, which opens Apple Maps.                           |
| `title`     | Required. The row's title once a query is typed: one line with one `{query}`, which the query replaces as typed.                         |
| `fallback`  | オプション、0 ～ 1,000。他にメイン検索に一致するものがない場合、アイテムはクエリとともに最も低いものから順に提供されます。               |

この項目には `url`、`text`、または `actions` はかかりません。パッケージ独自のキーワードには、入力した内容がすべて Web 検索でリストされます。

- `url` は最大 4,096 バイトで、ホストがあり、資格情報はなく、パス、クエリ、またはフラグメントに 1 つの `{query}` があり、Dupin はこれを UTF-8 としてパーセント エンコードします。
- バンドルされた [Web Search](./web-searches.ja.md) パッケージの Web 検索、または変更されていないコピーのみがメインの検索に到達し、送信先: 他のパッケージがそのキーワードの下に留まると、Dupin はそれを 1 回ログに記録します。
  メイン検索で - と入力すると、最初に項目が表示され、その項目自体に `title` が表示され、Tab キーを押すと `docs` とスペースが完成します。 `docs rust` は `Search Rust documentation for rust` を示し、Enter を押すとブラウザで URL が開きます。
- マップ検索にはクエリが必要です。
- このような各 Web 検索は、テキストの送信先でも提供されます。
- Web 検索は使用率ランキングにカウントされません。

</details>

<a id="details"></a>

## 詳細

項目のタイトルの下に辞書のエントリが `{ image, markdown, metadata }` であるため、項目が選択されている間はその行の代わりに項目の `detail` が表示されます。

<details>
<summary>詳細フィールド</summary>

| 詳細フィールド | 限界             | 価値                                                                                                                                                       |
| -------------- | ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `image`        |                  | A stored image, by its handle, shown large above the metadata; see [Images](#images).                                                                      |
| `markdown`     | 32 KiB           | Headings, paragraphs, bold, italic, lists, inline and fenced code and `http` or `https` links, which Dupin opens when you press them. Raw HTML stays text. |
| `metadata`     | 12件のエントリー | `{ label, text }`, each one line, `label` up to 64 bytes and `text` up to 512, shown above the Markdown.                                                   |

</details>

<a id="images"></a>

## 画像

アイテムの `image` とその詳細は、パッケージが保持するピクチャの名前をバイトではなくハンドルで指定します。保存された BLOB の `handle` または [クリップボード ウォッチ ](#events) が配信したファイルの `{ path, handle }`] です。

<details>
<summary>画像の読み取りと描画方法</summary>

数千の画像のカタログには、1 行あたり数十バイトのコストがかかります。ハンドルは次のいずれかです。

- 格納された BLOB の `handle`。[`storage`](./extension-permissions.ja.md#ストレージ)は、トークンによって格納されたクリップボード イメージなど、レコードの `blobs` で返します。
- `{ path, handle }`、クリップボード ウォッチが `handle` に同梱されていたファイル。

連続して画像はアイコンの正方形を取り、その形状を維持します。詳細には、カードと同じ幅、高さ 200 ポイントまで表示されます。

Dupin は、行を描画するときにパッケージ自身のストレージ名前空間からイメージを読み取ります。別のパッケージからは決して読み取りません。パッケージ独自のハンドルではない場合、またはそのパスと一致しないファイル ハンドルの場合は、何も描画されません。読書には `storage` の許可が必要ですが、拒否は何も求めず、何の疑問も示しません。行はイメージなしで描画されます。

Dupin は、macOS の ImageIO を使用して PNG、TIFF、HEIC、HEIF、JPEG、GIF、および WebP をデコードし、ローカル レンダラーを使用して SVG をレンダリングします。 GIF 画像には最初のフレームが表示されます。 SVG レンダリングでは、外部ファイルや埋め込み画像は読み込まれません。システム フォントは、テキストを含む SVG に対してオンデマンドで 1 回ロードされます。形状のみの SVG はフォント スキャンをスキップします。他の形式、またはデコードされない画像は、拒否されたものと同じように除外され、詳細にはそのためのスペースが確保されません。ラスター イメージは 64 MiB および 64 メガピクセルに制限されています。 SVG ファイルは 1 MiB および 20,000 `<` 区切り文字に制限されており、表示サイズで直接レンダリングされます。バイトと区切り文字は、バインドされたパーサーの作業を制限します。異常に複雑なパスの場合、レンダリングにさらに時間がかかることがあります。 Dupin は、ワーカー スレッド上でラスター イメージを縮小します。これは、画面上の行と画面全体の両側、および選択した行の詳細に対してのみ行われ、1 画面分のサムネイルと最後の 3 つのプレビューをメモリに保持するため、長い履歴をスクロールしても、表示されたものだけが読み取られます。

</details>

<a id="actions"></a>

## アクション

項目の `actions` は、`url` と `text` が行うアクションを含めて、最大 8 つのアクションを追加します。それぞれに `title` と次のいずれかがあります。

| アクション | する                                                            |
| ---------- | --------------------------------------------------------------- |
| `copy`     | テキストをコピーします。                                        |
| `paste`    | テキストをアプリの Dupin の前に貼り付けます。                   |
| `open`     | URLを開きます。                                                 |
| `reveal`   | Finder にファイルを表示します。                                 |
| `run`      | Calls `actions[run](data, ctx)` in the package.                 |
| `push`     | Opens one of the package's [views](#views-and-forms) on a page. |

```js
export const actions = {
	async save({ text }) {
		await storage.put(text);
		return { type: 'toast', text: 'Saved' };
	},
};
```

<details>
<summary>すべてのアクションとオプション</summary>

各アクションには、最大 512 バイトの 1 行 `title` と次のいずれかが含まれます。

| アクション | する                                                                                                                                                                                                                                                                                                                             |
| ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `copy`     | テキストを 1 バイトから 16 KiB までコピーします。                                                                                                                                                                                                                                                                                |
| `paste`    | Pastes the text, 1 byte to 16 KiB, into the app in front of Dupin once the panel closes; needs [`clipboard:paste`](./extension-permissions.ja.md#クリップボード).                                                                                                                                                                |
| `open`     | Opens the `http`, `https` or `dict://` URL, or from `search` or a view a link the same call's [calendar](./extension-permissions.ja.md#カレンダー), [reminders](./extension-permissions.ja.md#リマインダー) or [contacts](./extension-permissions.ja.md#連絡先) reads gave, such as a calendar event's `link` or `meeting.join`. |
| `reveal`   | Finder で選択した絶対パスのファイルを表示します。それは何も開かない。                                                                                                                                                                                                                                                            |
| `run`      | Calls `actions[run](data, ctx)` in the package.                                                                                                                                                                                                                                                                                  |
| `push`     | `{ view, state }`: opens `views[view](ctx)` on a [page](#views-and-forms) of its own, titled with the action's title, holding `state`.                                                                                                                                                                                           |

| オプション  | の上            | する                                                                                        |
| ----------- | --------------- | ------------------------------------------------------------------------------------------- |
| `data`      | `run`           | 最大 4 KiB の JSON、16 レベルの深さでネストされ、関数に渡されます。                         |
| `alternate` | どれでも        | `true` makes ⌘Enter choose it, for one action of an item.                                   |
| `confirm`   | `run`           | Dupin が最初に尋ねる質問。アクションのタイトルがボタンで、[キャンセル] が選択されています。 |
| `needsFile` | `run`           | In a catalogue, `true` leaves it out while the item's `file` is gone.                       |
| `template`  | `copy`, `paste` | Only for a bundled extension that replaces a built-in; see [Templates](#templates).         |

</details>

<details>
<summary>実行アクションが受け取り、返すもの</summary>

`run` アクションはランチャーを開いたままにします。その関数は `data` (アクションに何もない場合は `null`) と `preferences` を保持する凍結された `ctx` を受け取り、パッケージの [ページ](#views-and-forms)の 1 つでアクションが選択された場合、そのページの `query` と `state` (他の場所では `""` と `null`) を受け取ることはありません。メイン検索で入力された内容が表示されます)。次のものが返される場合があります:

| 戻る                      | する                                                                                                      |
| ------------------------- | --------------------------------------------------------------------------------------------------------- |
| 何もない                  |                                                                                                           |
| `{ type: "toast", text }` | パネルに最大 512 バイトの 1 行を表示します。                                                              |
| `{ type: "hide" }`        | コピーと同様にパネルを非表示にします。                                                                    |
| `{ type: "paste" }`       | Hides it and pastes what the action put on the clipboard into the app in front, as a `paste` action does. |
| 効果                      | One of the [effects on pages](#effects-on-pages).                                                         |

Dupin はアクションが終了すると現在のクエリを再度検索するため、変更がすぐに表示されます。

</details>

<details>
<summary>完全な例</summary>

```js
import { items as catalogue, storage } from 'dupin';

export async function search(query) {
	const { records } = await storage.list({ limit: 20 });
	return [
		{ title: `Save “${query}”`, actions: [{ title: 'Save', run: 'save', data: { text: query } }] },
		...records.map((note) => ({ title: note.data, text: note.data })),
	];
}

export const actions = {
	async save({ text }) {
		await storage.put(text);
		return { type: 'toast', text: 'Saved' };
	},
	forget(data) {
		forgetEntry(data.id);
		catalogue.invalidate();
	},
};
```

</details>

<details>
<summary>アクションの実行方法</summary>

- `run` は、パッケージの機能の 1 つを最大 64 文字の文字、数字、`_` または `$` で指定します。アクションを提供する行を持つ拡張機能のみがそれを実行し、`actions` の独自のプロパティのみがハンドラであるため、`toString` には何も名前を付けません。
- A `run` アクションはクエリと同様に新しいエンジンで実行されますが、最大 30 秒間、独自のホストで実行されるため、アクションが遅くても入力が妨げられることはありません。選択したアクションのみが、プログラムの書き込み、送信、実行、またはクリップボードのタッチを行うことができます。 「拡張機能](./extension-permissions.ja.md#さらに質問する)」を参照してください。
- `{ type: "paste" }` は、`clipboard:paste` が許可されたパッケージおよび macOS アクセシビリティ アクセスでのみ機能します。
- アクションまたは[イベントハンドラ](#events)で`dupin`から`items.invalidate()`を呼び出すと、カーソルと`reason``"invalidated"`を使用して`items`に再度質問します。 `search` または `items` から呼び出された場合、スローされます。
- パッケージにないエクスポートをスローするハンドラ、またはエクスポートに名前を付けるハンドラは、失敗を通知として表示します。
- [](./extension-permissions.ja.md#クリップボード) `"clipboard": ["paste"]` を宣言し、ユーザーが許可したパッケージのみが `paste` アクションを使用できます。そうでなければ、デュパンはテキストをコピーし、その理由を述べます。
- 最初のアクションが貼り付けられ、アクションによって `alternate` が作成されない行は、最初の `copy` アクションまで ⌘Enter でコピーされます。
- [config.toml の `text` および `url` 種類 ](./advanced.ja.md#種類別の操作) に追加するアクションは、記述されたとおりにコピーされる最初のテキストと開く最初の URL で、項目自体に従います。これらは 8 個にはカウントされず、パッケージではそれらが認識されることはなく、アイテムの `file` には何もかかりません。

</details>

<a id="templates"></a>

### テンプレート

[組み込み機能を置き換えるバンドル拡張機能](./extensions.ja.md#同梱拡張機能)の `copy`／`paste` actionでは、`template: true` を指定すると、[snippets](./snippets.ja.md#設定)と同様に選択時に `{date}`、`{time}`、`{datetime}`、`{clipboard}` が展開されます。

<details>
<summary>プレースホルダ、およびバンドル パッケージのみを使用する理由</summary>

Dupin は、その他の中括弧はすべて記載どおりに残します。

| プレースホルダー | になる                                   |
| ---------------- | ---------------------------------------- |
| `{date}`         | `2026-01-31`                             |
| `{time}`         | `09:05`, on a 24-hour clock              |
| `{datetime}`     | 両方                                     |
| `{clipboard}`    | クリップボードのテキスト、または何もない |

Dupin は `{clipboard}` についてのみクリップボードを読み取り、パッケージはそれや時刻を決して参照しません。この読み取りでは、組み込みが常に行っていたように、[クリップボード サービス](./extension-permissions.ja.md#クリップボード)がパッケージから隠すコピーを含むすべてのコピーが参照されるため、他のパッケージの`template`は無視され、そのテキストは書かれたとおりにコピーまたは貼り付けられます。

</details>

<a id="views-and-forms"></a>

## ビューとフォーム

`push` アクションは、リストの上にパッケージ独自のページを開きます。モジュールの `views` エクスポートは、リスト、詳細、またはフォームを返す各ページの関数に名前を付けます。一度に開くことができるページは最大 8 ページです。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/extensions/form-dark.png" />
<img alt="The Notes example's New Note form: a required Title, a multi-line Note, a Pinned checkbox and a Label picker, with ⌘↩ Save at the foot." src="../images/extensions/form-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/extensions/notes-dark.webp" />
<img alt="The Notes example: note and Space lists New note; ⌘K and Return open its form, which is filled in with a title, a note, Pinned and a label, and ⌘Return saves it, leaving Groceries in the list." src="../images/extensions/notes-light.webp" width="680" />
</picture>
```js
export const views = {
	async edit(ctx) {
		return {
			type: 'form',
			title: 'Edit Note',
			submit: 'save',
			fields: [{ type: 'text', id: 'title', title: 'Title' }],
		};
	},
};
```

| 鍵                                                | 何をするのか                                                             |
| ------------------------------------------------- | ------------------------------------------------------------------------ |
| <kbd>↩</kbd>                                      | 選択した行の最初のアクション、または詳細ページのアクションを実行します。 |
| <kbd>Esc</kbd>, or <kbd>⌫</kbd> in an empty field | ページを閉じて、そのページを開いた行を再度選択します。                   |
| <kbd>Tab</kbd> / <kbd>⇧Tab</kbd>                  | 次または前のフォームフィールドに移動します。                             |
| <kbd>⌘↩</kbd>                                     | フォームを送信します。                                                   |

[`examples/extensions/notes-js`](../../examples/extensions/notes-js)は、この方法で構築された完全なノート拡張機能であり、ノートの書き込み、読み取り、編集、削除を行うフィクスチャを備えています。

<details>
<summary>すべてのページおよびフォームキー</summary>

ページ上:

| 鍵                                                                   | 何をするのか                                                                   |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| <kbd>↩</kbd>                                                         | 選択した行の最初のアクション、または詳細ページの最初のアクションを実行します。 |
| <kbd>→</kbd> at the end of the input, <kbd>⌘K</kbd> or <kbd>⌃K</kbd> | 行のアクションをリストします。                                                 |
| <kbd>Esc</kbd>, or <kbd>⌫</kbd> in an empty field                    | ページを閉じて、そのページを開いた行を再度選択します。                         |

フォームの場合:

| 鍵                                                | 何をするのか                                                                         |
| ------------------------------------------------- | ------------------------------------------------------------------------------------ |
| <kbd>Tab</kbd> / <kbd>⇧Tab</kbd>                  | 次または前のフィールドに移動し、折り返します。                                       |
| <kbd>↓</kbd> / <kbd>↑</kbd>                       | 複数行フィールドを除いて同じです。                                                   |
| <kbd>Space</kbd>                                  | チェックボックスを切り替えるか、選択を次のオプションに移動します。                   |
| <kbd>→</kbd> / <kbd>←</kbd>                       | 選択を次または前のオプションに移動し、折り返します。チェックボックスを切り替えます。 |
| <kbd>↩</kbd> in a multi-line field                | 行を開始します。                                                                     |
| <kbd>⌘↩</kbd>, or <kbd>↩</kbd> in any other field | 提出します。                                                                         |
| <kbd>Esc</kbd>                                    | 下書きをキャンセルして削除します。                                                   |

</details>

<details>
<summary>ページとビュー</summary>

`push` アクションまたは `push` 効果によりページが開きます。キーワードのチップの後のページのタイトルがアクションのタイトルになります。 Dupin は各ページの `state`、そのプッシュで運ばれた JSON を保持し、それを返します。

ビューは、`query` (ページに入力された内容)、`state`、および `preferences` を保持する固定された `ctx` を受け取り、次のいずれかを返します。

| ビュー                                                          | ショー                                                                                                                                |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| An array of items, or `{ type: "list", … }`                     | A list, as `search` returns one, up to 50 items, which may push further pages. `emptyText`, one line of 256 bytes, shows while empty. |
| `{ type: "detail", title, markdown, metadata, image, actions }` | The [detail](#details) filling the page under its `title` (one line, 512 bytes), with up to eight `actions`; Enter runs the first.    |
| `{ type: "form", title, fields, submit, submitTitle }`          | A form of 1 to 16 `fields`. `submit` is a key of the module's `actions`; `submitTitle` names its key, `Submit` without it.            |

ビューはパッケージの常駐ホストで `search` と同様に最大 2 秒間実行され、ページのクエリまたは状態が変化するたびに再度実行されるため、ビューは独自の `storage` の読み取りと書き込みのみを行うことができ、 `items.invalidate()` を呼び出すことはできません。各呼び出しは新しいモジュール状態から開始されるため、ページは必要なものをその 3 に保持し、モジュール変数には保持しません。

</details>

<details>
<summary>フォームフィールドとフォームの動作</summary>

| 分野                                                          | ホールド                                                                                                                |
| ------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `{ type: "text", id, title, required, default, placeholder }` | 1 行最大 1 KiB。                                                                                                        |
| `{ type: "textarea", … }`                                     | 合計で最大 16 KiB の複数の行として同じです。                                                                            |
| `{ type: "checkbox", id, title, default }`                    | `true` or `false`, `false` without a `default`.                                                                         |
| `{ type: "select", id, title, options, default }`             | The `value` of one of 1 to 32 `options`, each `{ value, title }` of up to 128 bytes; the first one without a `default`. |

各フィールドはその `title` の横に配置され、クエリ フィールドには代わりにフォームの `title` が表示されます。フィールドの `id` は 1 ～ 64 文字の文字、数字、`_` または `-` でフィールドごとに異なり、その `title` と `placeholder` は最大 128 バイトの 1 行になります。

Dupin は、そのページが開いている間 (その上のページが開いている間も含めて) フォームに入力された内容を保持し、ビューが同じフィールドで再度応答したときにも保持します。何かがパッケージに届く前に、Dupin は各必須フィールドにスペース以上のものが含まれているかどうか、および各フィールドが適合しているかどうかをチェックし、フィールドの下に問題があることを示します。次に、`run` アクションを選択する場合と同じように、`id` による各フィールドの値を使用して `actions[submit](values, ctx)` を呼び出し、アクションが応答するまでフォームを保持します。 2 回目の送信はそれを待ちます。

</details>

<details>
<summary>完全な例: メモ</summary>

```js
import { storage } from 'dupin';

export async function search() {
	const { records } = await storage.list();
	return records.map((note) => ({
		id: note.id,
		title: note.data.title,
		accessories: note.data.pinned ? [{ tag: 'Pinned' }] : [],
		actions: [{ title: 'Read', push: { view: 'note', state: { id: note.id } } }],
	}));
}

export const views = {
	async note(ctx) {
		const note = await storage.get(ctx.state.id);
		if (!note) return { type: 'list', items: [], emptyText: 'This note was deleted.' };
		return {
			type: 'detail',
			title: note.data.title,
			markdown: note.data.body,
			actions: [
				{ title: 'Edit', push: { view: 'edit', state: { id: note.id } } },
				{ title: 'Delete', run: 'remove', data: { id: note.id }, confirm: 'Delete this note?' },
			],
		};
	},
	async edit(ctx) {
		const note = await storage.get(ctx.state.id);
		return {
			type: 'form',
			title: 'Edit Note',
			submit: 'save',
			fields: [
				{ type: 'text', id: 'title', title: 'Title', required: true, default: note.data.title },
				{ type: 'textarea', id: 'body', title: 'Note', default: note.data.body },
				{ type: 'checkbox', id: 'pinned', title: 'Pinned', default: note.data.pinned },
			],
		};
	},
};

export const actions = {
	async save(values, ctx) {
		if (values.title.trim() === 'Untitled')
			return { type: 'fieldErrors', errors: { title: 'Name it' } };
		const { data } = await storage.get(ctx.state.id);
		// Storing under the same key replaces the note and keeps its ID.
		await storage.put({ ...values, key: data.key }, { key: data.key });
		return { type: 'pop', toast: 'Saved' };
	},
	async remove({ id }) {
		await storage.delete(id);
		return { type: 'pop', toast: 'Deleted' };
	},
};
```

</details>

<a id="effects-on-pages"></a>

### ページへの影響

アクションまたはフォームの送信は、トーストの代わりに `push`、`pop`、`refresh`、`replaceState`、または `fieldErrors` を返して、選択されたページを変更したり、選択された内容を別のコマンドに渡すために `enter` を返したりすることがあります。

<details>
<summary>影響と特殊なケース</summary>

| 効果                                          | する                                                                                                                                             |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `{ type: "push", view, title, state, toast }` | Opens `views[view]` above the page the action was chosen on, titled `title`, or the extension's title without one.                               |
| `{ type: "pop", toast }`                      | Esc と同様に、そのページを閉じます。                                                                                                             |
| `{ type: "refresh", toast }`                  | ページのビューを再度尋ねるか、キーワードで再度検索します。                                                                                       |
| `{ type: "replaceState", state, toast }`      | Gives the page `state` and asks its view again.                                                                                                  |
| `{ type: "fieldErrors", errors }`             | From a form's submit only: shows each message (one line, 256 bytes) under the field whose `id` keys it, for up to 16 fields, and keeps the form. |
| `{ type: "enter", command, query }`           | Leaves the page for the command `command` names, with `query` (optional, one line of up to 1 KiB) typed after its keyword.                       |

`toast` はオプションで、Dupin が残りを完了すると最大 512 バイトの 1 行が表示されます。`state` は 16 レベルの深さでネストされた JSON の最大 16 KiB です。

`enter` はコマンドに [エイリアス](./keywords.ja.md#別名) またはショートカットの名前を付けます: `calendar` や `dictionary` などの組み込みの名前、または `port` などの拡張機能のパッケージ名。したがって、指定したキーワードが何であってもコマンドに到達します。キーワードを入力するとコマンドが入力され、クエリも入力されるため、コマンドは、ユーザーが入力したかのようにクエリを検索し、フィールドにクエリが表示されます。どのパッケージでも独自のコマンドを入力できます。 Dupin に同梱されているパッケージのみが別の名前を付けることができます。そのコマンドのパッケージがテキストを受信し、他のパッケージは読み取った内容を他のパッケージに渡すことができ、他のパッケージに送信できるからです。オンになっていないコマンド、またはパッケージに名前が付けられていないコマンドは、その旨の通知として失敗します。

```js
export const actions = {
	ports({ pid }) {
		return { type: 'enter', command: 'port', query: String(pid) };
	},
};
```

各効果は、アクションが選択されたページがまだ画面上にある間にのみ適用されます。そのため、次のページに移動した後にアクションが終了したり、最初にページを移動した後に同じページで 2 番目のアクションを実行したりしても、何も変わりません。乾杯の音はまだ表示されています。他の形状、9 ページ目、または送信以外の `fieldErrors` の効果は、通知として失敗し、何も変更されません。

</details>

<a id="events"></a>

## イベント

`events` エクスポートは、Dupin がパッケージを監視している内容を受け取ります。 `events.clipboard(change)` は、パッケージがオンになっている間に新しいコピーをそれぞれ取得し、[`clipboard:watch`](./extension-permissions.ja.md#クリップボード):

```js
export const events = {
	async clipboard(change) {
		if (change.type === 'text') await storage.put({ text: change.text });
	},
};
```

<details>
<summary>ハンドラーが受け取るもの</summary>

`change` は凍結され、`clipboard.read()` がコピーに加えて、Dupin が知っているときの元のアプリの名前である `source` を返します。ハンドラの 2 番目の引数は、`preferences` を保持する凍結された `ctx` です。 `items.invalidate()` を呼び出すハンドラは、Dupin にカーソルと `reason` `"invalidated"` を使用して `items` を再度尋ね、パネルのキーワードまたはメイン検索でそのカタログがリストされている間に、現在のクエリを再度検索して、変更がすぐに表示されるようにします。

- テキストは 64 KiB にカットされ、以前は `truncated: true` でした。
- 画像の PNG は Dupin に残ります。`change` には、その `width`、`height`、`size` および `blob` トークンが保持されます。これらのトークンは、変更がパッケージの最新である間、拡張子にバイトが交差することなく、最大 32 MiB まで `storage.put(data, { blobs: [change.blob] })` に保存されます。
- コピーされた各ファイルには、その `folder`、`size`、および `kind`（統一タイプ）が含まれており、パッケージはその `storage`を使用する可能性がありますが、`clipboard.write`が元に戻せるようにする `handle`を持ちます。ハンドルを作成できるのは Dupin だけです。これは、パッケージのストレージ名前空間内のキー付きハッシュであり、パッケージに格納されているキーがどのようなものであっても、レコード ID と等しくすることはできません。

</details>

<details>
<summary>配達の仕組み</summary>

パッケージごとに一度に 1 つの配送が実行されます。その間に到着したコピーは最新のものに結合されるため、遅いハンドラーがキューを構築することはありません。ハンドラーはバックグラウンドで実行されます。ハンドラーは `storage` を読み取って使用できますが、選択したアクションが必要なものはすべて `needs-activation` で失敗します。スコープを取り消すか、拡張機能をオフにするか、macOS がアクセスを取り消すと、配信がすぐに停止されます。

</details>

<details>
<summary>例: クリップボード履歴</summary>

履歴はこの方法で保存される 1 つのカタログです。各コピーはその内容に名前を付けた `key` で保存されるため、再度コピーすると置き換えられ、最新としてリストされます。カーソルは最新のレコードの ID であり、その前にリストされているレコードのみ `items` を付加するか、カタログがなくなったりカタログの有効期限が切れた場合にはすべてを再送信します。 [`extensions/clipboard-history`](../../extensions/clipboard-history/main.ts)はデュパン自身の全体です：

```js
import { items as catalogue, storage } from 'dupin';

const row = (record) => ({ id: record.id, title: record.data.text, time: record.data.copiedAt });

export async function items(ctx) {
	const { records } = await storage.list({ limit: 200 });
	const seen = records.findIndex((record) => record.id === ctx.cursor);
	const cursor = records[0]?.id;
	if (ctx.reason !== 'invalidated' || seen < 0) {
		return { items: records.map(row), cursor, ttl: 3600 };
	}
	const fresh = records.slice(0, seen);
	const ids = fresh.map((record) => record.id);
	return { type: 'update', prepend: fresh.map(row), remove: ids, cursor, ttl: 3600 };
}

export const events = {
	async clipboard(change) {
		if (change.type !== 'text') return;
		await storage.put({ text: change.text, copiedAt: Date.now() }, { key: change.text });
		catalogue.invalidate();
	},
};
```

</details>

## モジュールが到達できる範囲

このモジュールは、`Intl`、ファイル、ネットワーク、プロセス、タイマー、または独自のコンソールを持たない、プレーンな最新の JavaScript ([QuickJS-ng](https://quickjs-ng.github.io/quickjs/es_features/))] です。他のすべてはホスト モジュール `dupin` から取得され、[capability](./extension-permissions.ja.md) ごとに 1 つのオブジェクトが生成されます。

<details>
<summary>デュパンモジュールとエンジン</summary>

エンジンにはモジュール `async`/`await`、正規表現 `Date` および `JSON` がありますが、`Intl` はなく、独自のファイル、ネットワーク、プロセス、クリップボード、タイマー、コンソールはありません。 [imports](./extension-manifest.ja.md#モジュールとtypescript)は、独自のフォルダとホストモジュール`dupin`にのみ到達します。

| `dupin` export                                                                                                                                | それは何ですか                                                                          |
| --------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `apiVersion`                                                                                                                                  | `5`                                                                                     |
| `DupinError`                                                                                                                                  | What a failed request rejects with; see [Errors](./extension-permissions.ja.md#エラー). |
| `items`                                                                                                                                       | Its `invalidate()` is called from an action or event handler.                           |
| `http`, `files`, `exec`, `storage`, `clipboard`, `dictionary`, `calculator`, `snippets`, `calendar`, `contacts`, `windows`, `context`, `apps` | 機能ごとに 1 つのオブジェクト。その関数は Promise を返します。                          |

各機能はパッケージで宣言されているものに対してのみ機能し、`search`、`items` からのアクションとイベントを同様に許可します。各クエリ、`items` 呼び出し、ビュー、アクション、イベントは新しいエンジンで実行されるため、モジュール レベルの変数が 1 つの呼び出しから次の呼び出しに引き継がれることはありません。 `cursor` は、`items` がどこで中断したかを認識し、`storage` が他に継続する必要があるものを保持する方法です。エンジンは別のサンドボックス プロセスで実行されます。 [セキュリティモデル](./extension-permissions.ja.md#セキュリティモデル)を参照。

</details>

## 制限

クエリ、`items` ロードまたはコンパイルには 2 秒、`run` アクションには 30 秒かかります。回答には最大 50 個の項目が含まれます (`items` の場合は 500 個)。失敗は「_Name_ failed」行になり、Dupin や他の拡張機能には影響しません。

<details>
<summary>すべての制限</summary>

| 限界                                            | 価値                                                                                     |
| ----------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Modules (`.js` and `.ts`)                       | 256 および 4 MiB                                                                         |
| ヒープ                                          | 16 MiB、またはコンパイル中は 64 MiB                                                      |
| スタック                                        | 512 KiB                                                                                  |
| Time per query, `items` load, action or compile | 2秒                                                                                      |
| Time per `run` action                           | 30秒                                                                                     |
| 通話ごとに仕事を約束する                        | 10,000                                                                                   |
| 1 つの回答内の項目とテキスト                    | 50 and 256 KiB; for `items`, 500 and 1 MiB                                               |
| カタログ                                        | 10,000 のアイテムと 8 MiB のテキスト。すべての拡張子で 24 MiB                            |
| 拡張機能の読み取り                              | 64 フォルダー                                                                            |
| 拡張ホストメモリ                                | 64 MiB に加えてバイトコードの 2 倍、またはコンパイル ヒープとコンパイル中のソースの 4 倍 |

</details>

<details>
<summary>障害</summary>

もう一度入力すると、実行中のクエリがキャンセルされます。スローされたエラー、拒否または解決されない Promise、使い果たされた制限、または無効な回答は、ファイル、行、またはフィールドに問題がある "_Name_ failed" 行になり、その行で <kbd>↩</kbd> を開くと、[設定] → [拡張機能] が開きます。 Dupin や他の拡張機能には決して影響しません。拡張機能のキーワードには「**Turn on _Name_?**」などの質問が表示されますが、代わりに質問が表示されます。 Dupin がフォルダーをロードまたは再ロードすると、拡張機能ホストがすべてのモジュールをコンパイルするため、最初のクエリの前に、構文エラー、ビルドが必要な TypeScript またはインポートの破損が、そのファイルと行とともに設定で報告されます。

</details>

<details>
<summary>コスト</summary>

JavaScript エンジン ([QuickJS-ng](https://quickjs-ng.github.io/quickjs/) ～ [`rquickjs`](https://github.com/DelSkayn/rquickjs))] は `-O3` で Dupin にコンパイルされ、署名付きアプリに約 1 MiB が追加されます。拡張ホストは同じ実行可能ファイルであるため、ファイルは追加されません。拡張機能ホストは、Dupin がフォルダーを読み込むときにパッケージをバイトコードにコンパイルするため、クエリはバイトコードから新しいエンジンを開始し、実行に対してのみ料金を支払います。 Blacksmith M4 ランナーでは、バイトコードを含む実行中のホストへの 2,000 クエリ以上で、50 行を返す 400 の候補検索に中央値で 1.4 ミリ秒、p95 で 1.8 ミリ秒かかりました。このパッケージをコンパイルすると、コンパイル用のホストが起動され、中央値で 11.7 ミリ秒、p95 で 12.0 ミリ秒かかりました。保持されたバイトコードからの最初のクエリには 10.3 ミリ秒と 12.0 ミリ秒かかりました。起動の大部分は、Dupin の実行可能ファイルを起動するコストです。ウォーム クエリ後のホストのフットプリントは約 6.2 MiB でした。 `cargo test --release -p dupin --test extension_host -- --ignored --nocapture` は測定を繰り返します。

カタログには、キーストロークごとに、マッチング以外の費用はかかりません。 `scripts/latency/catalogue.extensions` の 5,000 アイテムのフィクスチャで、Blacksmith M4 ランナーで `nu scripts/latency.nu run --only catalogue` を 1 回実行すると、キー押下により結果が中央値で 2.0 ～ 2.5 ミリ秒、キーワードの下の p95 で 3.1 ミリ秒かかりました。そのうち、行の一致には p95 で 1.0 ～ 1.3 ミリ秒、カタログを使用したメイン検索では p95 で 3.5 ミリ秒かかりました。それ。

</details>
