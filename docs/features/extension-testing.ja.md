# 拡張機能の開発とテスト

`dupin ext` はパッケージのひな形を作成し、ランチャーで開発用コピーを読み込み続けます。また、ランチャーを起動せずに、ランチャーと同じサンドボックス化された拡張機能ホストでパッケージの検査、実行、テスト、描画を行えます。

```sh
dupin ext new greeter --ts                 # パッケージのひな形を作成
dupin ext dev greeter                      # extensions フォルダーに開発用コピーを配置
dupin ext check greeter                    # 読み込んでコンパイル
dupin ext run greeter --query 'Dupin'      # クエリを1件実行
dupin ext test greeter                     # フィクスチャを再生
dupin ext render greeter greeter/fixtures/search.json search.png
```

| コマンド                                                                                            | 内容                                                                                  |
| --------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| [`dupin ext new <dir> [--ts \| --bundle]`](#パッケージの作成)                                       | 新規または空のフォルダーにパッケージを作成します。                                    |
| [`dupin ext dev <dir> [--sourcemap]`](#開発中のライブ更新)                                          | 開発用コピーを extensions フォルダーに配置し、変更を反映し続けます。                  |
| [`dupin ext types <dir> [--check] [--json]`](#dupin dts-の更新)                                     | パッケージの `dupin.d.ts` を、この Dupin に付属する定義に置き換えます。               |
| [`dupin ext check <dir>`](#検査と実行)                                                              | パッケージを読み込んでコンパイルし、エクスポート内容を表示します。                    |
| [`dupin ext run <dir> --query Q [--json]`](#検査と実行)                                             | ランチャーと同様にクエリを1件実行します。                                             |
| [`dupin ext test <dir> [--update] [--json]`](#テストと描画)                                         | すべてのフィクスチャを再生し、各ステップを `expect` と比較します。                    |
| [`dupin ext render <dir> <fixture> <output.png> [--step N] [--record DIR] [--json]`](#テストと描画) | フィクスチャのステップ後のパネルを描画します。`--record` を付けると再生も記録します。 |
| [`dupin ext build <dir> [--sourcemap]`](./extension-distribution.ja.md#バンドルの作成)              | npm 依存関係を含めてパッケージをバンドルします。                                      |

<details>
<summary>パッケージとホスト</summary>

すべてのコマンドは、ランチャーと同じサンドボックス化された拡張機能ホストでパッケージをコンパイルして実行します。そのため、あなたやエージェントがテストするときもランチャーと同じように動作し、同じ範囲に制限されます。パッケージの `name` が ID と `extensions/` 内のフォルダー名になります。[マニフェスト](./extension-manifest.ja.md)は `package.json` の `dupin` キーです。

</details>

## パッケージの作成

`dupin ext new <dir>` は、マニフェスト、クエリに挨拶を返す `search`、エディター用の `dupin.d.ts`、フィクスチャを含むパッケージを作成します。`dupin ext new .` は現在のフォルダー名をパッケージ名にします。

| オプション | `dupin.main`   | 用途                                                        |
| ---------- | -------------- | ----------------------------------------------------------- |
| なし       | `src/main.js`  | 通常の JavaScript。                                         |
| `--ts`     | `src/main.ts`  | Dupin がそのまま実行する TypeScript。                       |
| `--bundle` | `dist/main.js` | `src/main.ts` からバンドルする npm 依存関係付きパッケージ。 |

<details>
<summary>作成されるファイル</summary>

フォルダーは新規または空である必要があります。フォルダー名が ID になり、小文字の英字、数字、ハイフンを1〜64文字使えます。

| ファイル                      | 用途                                                                                                                                                                                                        |
| ----------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `package.json`                | 名前、バージョン `0.1.0`、`"keywords": ["dupin-extension"]`、`dupin` キー。ID がキーワードになり、アイコンは `sf:puzzlepiece.extension` です（[マニフェスト](./extension-manifest.ja.md#アイコン)を参照）。 |
| `src/main.js`, `src/main.ts`  | クエリに挨拶を返す `search`。標準は JavaScript、`--ts` または `--bundle` では TypeScript です。                                                                                                             |
| `dupin.d.ts`                  | エディターと `tsc --noEmit` 用の API 宣言。                                                                                                                                                                 |
| `fixtures/search.json`        | [フィクスチャ](#フィクスチャ)。クエリ、回答の行、Enter を押したときの動作を記述します。                                                                                                                     |
| `README.md`                   | 開発、ビルド、共有の方法。                                                                                                                                                                                  |
| `jsconfig.json`               | オプションなしの場合に作成します。ゲストと同じく ES2023 のみを使う JavaScript ファイルに `dupin.d.ts` の型を適用します。                                                                                    |
| `tsconfig.json`, `.gitignore` | `--ts` と `--bundle` の場合に作成します。コンパイラーが参照するのはゲストと同じ ES2023 のみです。                                                                                                           |
| `rolldown.config.ts`          | `--bundle` の場合のみ作成します。`dupin ext build`、`dupin ext dev`、ワークフローで `src/main.ts` をバンドルする設定です。                                                                                  |
| `.github/workflows/build.yml` | `--bundle` の場合のみ作成します。`main` への push でソースが変わると Rolldown で `dist/main.js` を再ビルドしてコミットします。                                                                              |

</details>

<details>
<summary><code>--bundle</code> のひな形</summary>

`--bundle` を指定すると、`package.json` に `"source": "src/main.ts"` が追加され、`devDependencies` で `rolldown` のバージョンが固定されます。`dupin.main` は `dist/main.js` になります。Dupin は `source` を参照しません。これは `dupin ext build` にバンドル対象を伝える設定です。`bun install` を一度実行し、生成された `bun.lock` をコミットしてください。

ワークフローは `--frozen-lockfile` を使い、インストールスクリプトを実行せずに `bun.lock` の内容だけをインストールします。同じ `rolldown.config.ts` を使い、Bun 上で Rolldown を実行します。依存コードをインストールしてバンドルするジョブにはリポジトリの読み取り権限だけを与え、Git 認証情報は渡しません。書き込みトークンを持つ別のジョブは依存コードを実行せず、バンドルをコミットします。

</details>

<details>
<summary><code>dupin.d.ts</code></summary>

`dupin.d.ts` は、作成時点の Dupin に対応する [`sdk/dupin.d.ts`](../../sdk/dupin.d.ts) のコピーです。[`dupin ext types`](#dupin-dts-の更新)で最新にできます。`apiVersion` はホストが公開する `dupin` モジュールの値と一致します。apiVersion 5 の API はすべて `dupin` モジュールにあります。`search`、`items(ctx)`、セクション、詳細、アクセサリーと回答、項目アクション、リスト・詳細・フォームを備えた `views`、ページへの効果を持つ `actions`、`events`、パッケージが [[advanced] に提供する](./advanced.ja.md#拡張機能) `filters` と種類別アクション、capabilities、`DupinError` が含まれます。

</details>

## `dupin.d.ts` の更新

`dupin ext types <dir>` は、パッケージの `dupin.d.ts` をこの Dupin に付属する定義で置き換えます。これによりエディターと `tsc` がランチャーの現在の API を認識できます。`dupin.d.ts` は生成ファイルなので、独自の宣言は別のファイルに置いてください。`--check` を指定すると変更せず、ファイルが一致しない場合は `types-outdated` で失敗します。CI での確認に適しています。

`dupin ext check` も、パッケージの `dupin.d.ts` がこの Dupin のものと異なる場合に通知します。ただし、より新しい `apiVersion` を宣言している場合は除きます。`--json` では `typesOutdated` として報告します。API は `apiVersion` の更新間にも拡張されるため、同じバージョンの定義ファイルでも一部の API が不足する場合があります。

## 開発中のライブ更新

`dupin ext dev <dir>` は開発用コピーを extensions フォルダーに配置し、変更を反映し続けます。**Extensions folder** を有効にした状態で Dupin を起動しておくと、変更のたびに再読み込みされます。`dev` は ⌃C で停止します。最後のリビジョンは `extensions/<name>` と `extensions/.dev/<name>` を削除するまでインストールされたままです。

<details>
<summary>動作の仕組み</summary>

ドットファイル、`node_modules`、バンドルを除いてパッケージを監視します。変更のたびに（`source` がある場合は）バンドルし、`package.json` とモジュールを新しいリビジョンにコピーして、`dupin ext check` と同じ検査を行います。検査に合格したリビジョンだけを有効にします。`extensions/<name>` は `extensions/.dev/<name>/r<N>` へのシンボリックリンクで、単一の rename で置き換えるため、Dupin が書き込み途中のコピーを読むことはありません。ビルドまたは検査に失敗すると診断を表示し、直前のリビジョンを維持します。標準出力にはリビジョンごとに1行、`--json` の場合は1行ごとに JSON オブジェクトを出力します。

`dev` は、自身が作成したシンボリックリンクではない `extensions/<name>` を置き換えません。同じ名前のインストール済み拡張機能はそのまま保護されます。

</details>

## 検査と実行

```sh
dupin ext check examples/extensions/word-count-js
dupin ext run examples/extensions/word-count-js --query 'two words'
```

`check` はパッケージをコンパイルし、`search` または `items` のどちらをエクスポートしているかを表示します。`run` はランチャーと同じようにクエリを1件実行します。ホストへのリクエストは `unavailable` で失敗するため、フィクスチャを使って応答させるには [`dupin ext test`](#テストと描画) を使います。どちらも失敗時はゼロ以外で終了します。

<details>
<summary>各コマンドの動作</summary>

`check` はランチャーと同じようにフォルダーを読み込み、拡張機能ホストにコンパイルさせ、モジュールのトップレベルコードを実行して、`search` または `items` がエクスポートされていることを確認します。`run` は `search` と `items` カタログからクエリに答え、各セクションの行とアクションを表示します。空の `--query` はカタログを一覧表示します。`run` はホストへのリクエストに回答せず、すべて `unavailable` になります。フィクスチャから回答し、複数のステップを期待値と照合するには `dupin ext test` を使います。

比較用に、各種制限に抵触する拡張機能が [`crates/dupin-js-runtime/tests/fixtures`](../../crates/dupin-js-runtime/tests/fixtures) にあります。

</details>

<details>
<summary>JSON 出力と診断</summary>

```sh
dupin ext run examples/extensions/word-count-js --query 'two words' --json
```

`--json` を指定すると、`run` は[プロトコル](../plugin-protocol.ja.md)の `results` 形式で回答を出力します。各行には `section`、`icon` または `image`、`detail` が含まれ、`run` アクションの効果は `{"kind": "run", "handler", "data"}` として表されます。失敗時には、エージェントが対処できる診断を返します。

```json
{
	"error": "main.js: `items[1].title` must be a string, not a number",
	"diagnostic": {
		"code": "invalid-field",
		"message": "must be a string, not a number",
		"file": "main.js",
		"field": "items[1].title",
		"hint": "Convert values with `String(value)`."
	}
}
```

`code` は安定した値です。`file` はパッケージフォルダーからの相対パスです（マニフェストの問題では `package.json`）。`field` は `dupin.keyword` のようなキーを示します。問題にソース位置がある場合は `line` と `column` も含まれます。

</details>

## テストと描画

```sh
dupin ext test greeter
dupin ext test greeter --update
dupin ext render greeter greeter/fixtures/search.json search.png
```

`dupin ext test` は `fixtures/` 内のすべての[フィクスチャ](#フィクスチャ)を再生し、各ステップを `expect` と比較します。`--update` はステップが生成した内容に期待値を書き換えます。`dupin ext render` はステップ `N`（1から数えます）の後、または最後のステップの後のパネルを PNG に描画します。描画はパネルをファイルに出力するだけです。ランチャー内に結果を保存する [Snapshots](./snapshots.ja.md) とは別の機能です。

```text
FAIL fixtures/search.json
  step 1, query "Dupin":
    rows[0].title: expected "Hello, Dupin!", got "Hi, Dupin!"
1 fixture: 0 passed, 1 failed
```

<details>
<summary>テストの実行と結果</summary>

`test` はランチャーと同様にパッケージを読み込んでコンパイルし、サンドボックス化された拡張機能ホストで各ステップを実行します。ホストへのリクエストも、ランチャーと同様にブローカーを経由します。

| オプション | 内容                                                                                                                                           |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `--update` | すべてのステップを実行できたフィクスチャについて、各ステップの期待値を実際の結果に書き換えます。変更があった場合のみ更新して成功扱いにします。 |
| `--json`   | レポートを JSON で出力します。                                                                                                                 |

差分には結果内のパスと、期待値・実際の値が示されます。期待値にない結果は `unexpected`、結果にない値は `got nothing` です。回答にない行を選択するなど、実行できないステップがあるとそのフィクスチャを中断します。フィクスチャの失敗または読み込み失敗が1件でもあれば、`test` はゼロ以外で終了します。

`--json` は `{ "package", "passed", "fixtures": [{ "file", "passed", "updated", "steps": [{ "step", "action", "passed", "outcome", "differences", "problem" }] }] }` を出力します。読み込めないフィクスチャには `steps` の代わりに `diagnostic` が含まれます。

</details>

<details>
<summary>描画の仕組み</summary>

`render` は `test` と同様、フィクスチャの `replies` でホストへのリクエストに答え、ブローカーを経由して `consent` を適用します。そのため `search` と `items` はランチャー上と同じように表示されます。

`render` は一時ホームで Dupin をヘッドレス起動します。一時ホームにあるのはパッケージの `package.json` とモジュールのコピーだけで、**Extensions** を有効にし、設定、履歴、Mac 上のほかの情報は使いません。各クエリをキーワードの後に入力し、ステップに従って選択を移動して、Dupin が描画したパネルを保存します。Calendar や Calculator など Dupin に同梱された組み込みパッケージの場合、ランチャーと同様に該当機能を有効にしてクエリを入力します。キーワードがない機能ではメイン検索に入力します。組み込み設定の代わりにフィクスチャの `preferences` を渡し、フィクスチャの `consent` で与えた許可だけを適用します。行のアクションパネルから `push` と `run` を選び、フォームの入力・送信やキー操作によるページの終了も再現するため、アクションで開いたページやトーストもパネルに表示されます。`clipboard` イベントは該当ステップでコピーと同様にパッケージへ届きます。アクションが `hide` または `paste` を返すステップでは、次にパネルが開いた状態、つまり空のメイン検索が描画されます。そのアクション直前の画面を見るには、前の `--step` を指定してください。Copy、Paste、Open URL、Reveal の各アクションや、画面を変えないイベントは再生されません。最初のステップより前に保存されていたデータを表示するには、`replies.storage` に初期値を設定します。

フィクスチャで指定したテーマ、パネル幅、スケール、高さ（指定時）を使います。高さが未指定ならパネル本来の高さを使います。ゲストからはフィクスチャの時計、seed、タイムゾーンが見えます。行の `time` からの経過時間も同じ時計で計算されるため、同じ Mac であれば同じフィクスチャの描画は日付にかかわらず同じバイト列になります。リリース版を含むすべての Dupin ビルドで描画できます。`--no-default-features` でビルドした場合のみ Rune のヘッドレス描画機能が含まれず、`render-failed` で失敗します。`--json` は `{ "png", "step", "width", "height", "scale", "shown" }` を出力します。`shown` はパネル内のすべてのテキストをレイアウト順に並べたものです。

`--record DIR` を付けると、同じステップまでの再生も記録します。`DIR/frame_0000.png` 以降に、フィクスチャのスケールで毎秒10フレームを保存します。パネルが伸びる余地を確保するため、高さは最低720ポイントです。押したキーは Rune のスクリプト形式で `DIR/script.json` に保存されます。録画では静止画より遅く、見て追える速さでキーを押しますが、`output.png` の静止画はどちらの場合も同じです。`scripts/docs-images.nu` を使うと録画からドキュメント用の動画を作成できます。

</details>

## フィクスチャ

フィクスチャは `fixtures/` に置く JSON ファイルです。名前順に読み込まれ、形式バージョン、ホストサービスの応答、期待される結果を持つステップを記述します。

```json
{
	"fixture": 1,
	"steps": [{ "query": "Dupin", "expect": { "rows": [{ "id": "#0", "title": "Hello, Dupin!" }] } }]
}
```

| キー          | 値                                                          |
| ------------- | ----------------------------------------------------------- |
| `fixture`     | 必須。形式バージョン `1`。                                  |
| `description` | 任意。人向けの説明。                                        |
| `environment` | 任意。時計、タイムゾーン、描画設定。[環境](#環境)を参照。   |
| `replies`     | 任意。ホストサービスからの応答。[応答](#応答)を参照。       |
| `preferences` | 任意。すべての呼び出しで `ctx.preferences` に渡す値。       |
| `steps`       | 必須。1〜64個の[ステップ](#ステップ)。最初は `query` です。 |

<details>
<summary>全キーと詳細な例</summary>

シンボリックリンクは拒否されるため、フィクスチャからパッケージ外のファイルを読み込むことはできません。

```json
{
	"fixture": 1,
	"description": "リポジトリがアーカイブされているか確認します。",
	"environment": { "now": "2026-01-01T09:00:00Z", "timeZone": "Europe/London" },
	"replies": {
		"http": [
			{
				"request": { "url": "https://api.github.com/repos/dupinapp/dupin" },
				"response": { "json": { "archived": false } }
			}
		]
	},
	"steps": [
		{
			"query": "dupin",
			"expect": { "rows": [{ "id": "#0", "title": "Active repository", "actions": [] }] }
		},
		{ "select": 0 }
	]
}
```

| キー          | 値                                                                                                                                                                                             |
| ------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `fixture`     | 必須。形式バージョン `1`。異なるバージョンは推測で処理せず、エラーとして報告します。                                                                                                           |
| `description` | 任意。人向けの説明。                                                                                                                                                                           |
| `environment` | 任意。通常はこの Mac から取得する実行環境。[環境](#環境)を参照。                                                                                                                               |
| `replies`     | 任意。ホストサービスの応答。省略すると、ホストへのリクエストはすべて `unavailable` で失敗します。[応答](#応答)を参照。                                                                         |
| `preferences` | 任意。宣言された既定値に重ねて、すべての呼び出しの [`ctx.preferences`](./extension-manifest.ja.md#設定項目) に渡す値。バンドルされた移植版の config.toml 設定などを指定します。省略時は `{}`。 |
| `steps`       | 必須。1〜64個。最初は `query` です。各ステップには `query`、`select`、`activate`、`event`、`back`、`fill`、`submit` のいずれか1つと `expect` を指定します。                                    |

フィクスチャの `preferences.snippets`（各項目の `source` は `config` または `stored`）は、[`snippets`](./extension-permissions.ja.md#スニペット) サービスが確認・変更する値です。変更後の値は次の呼び出しの preferences に反映されます。これは Dupin が同梱パッケージに値を渡す方法と同じです。

</details>

### ステップ

各ステップは1つの操作を行い、結果を `expect` で指定できます。比較するのは `expect` に記載したキーだけです。

| ステップ                              | 内容                                                     |
| ------------------------------------- | -------------------------------------------------------- |
| `{ "query": "…" }`                    | クエリを入力して回答を待ちます。                         |
| `{ "select": 2 }`                     | 0始まりの番号で行を選択します。                          |
| `{ "activate": "Copy" }`              | 選択中の行のアクションをタイトルまたは ID で実行します。 |
| `{ "event": "clipboard", "data": … }` | イベントをパッケージに送ります。                         |
| `{ "back": true }`                    | Esc キーと同様に、最前面のページを閉じます。             |
| `{ "fill": { "title": "Tea" } }`      | 画面上のフォームにフィールド ID で値を入力します。       |
| `{ "submit": true }`                  | ⌘Enter と同様に、画面上のフォームを送信します。          |

<details>
<summary>各ステップの動作と結果</summary>

| ステップ                              | 動作                                                                                                                                                                                       | 結果                                                                                                                                 |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------ |
| `{ "query": "…" }`                    | キーワードの後、または最前面のページで、前の入力を置き換えてクエリを入力し、回答を待ちます。最初の行が選択されます。                                                                       | 行がある場合は `rows` と `selected`、ページ上では `view`、検索または表示の失敗時は `error`。                                         |
| `{ "select": 2 }`                     | 0始まりの番号で行を選択します。                                                                                                                                                            | `selected`。                                                                                                                         |
| `{ "activate": "Copy" }`              | タイトルまたは ID で選択行のアクションを実行します。`run` は Enter と同様にパッケージの `actions` ハンドラーを呼び、`push` はビューを開きます。Copy と Open URL は記録のみで実行しません。 | `effect`。`run` では `toasts` または `error`、`push` またはページを移動・変更する `run` では `rows`、`selected`、`view` も含みます。 |
| `{ "event": "clipboard", "data": … }` | Dupin がパッケージを監視している場合と同様に `events[event](data)` を呼びます。                                                                                                            | ハンドラーがカタログを無効化した場合は `invalidated`、失敗した場合は `error`。                                                       |
| `{ "back": true }`                    | Esc と同様に最前面のページを閉じます。                                                                                                                                                     | `rows`、`selected`。ページに残る場合は `view` も含みます。                                                                           |
| `{ "fill": { "title": "Tea" } }`      | フィールド ID でフォームに入力します。テキスト、チェックボックスの `true` / `false`、または選択肢の `value` を指定します。                                                                 | `rows` と `view`。                                                                                                                   |
| `{ "submit": true }`                  | ⌘Enter と同様にフォームを送信します。まず Dupin 自身の検証を行い、その後フォームの `submit` アクションを実行します。                                                                       | 各フィールドの `error` を含む `view`、または `activate` と同様のアクション結果。                                                     |

ステップの結果には、パッケージがクリップボードに書き込んだテキスト `clipboard`、フォーカス中のウィンドウを移動した各フレーム `windows`、ストレージが変更された場合は古い順の全レコード（blob を除く）の `data` を持つ `storage` も含まれます。

`expect` では `rows`、`selected`、`effect`、`toasts`、`panel`（パネルを隠す場合の `"hide"` または `"paste"`、別コマンドに入る場合の `{ "enter": { "command", "query" } }`）、`clipboard`、`windows`、`storage`、`invalidated`、`error`、`view` を指定できます。指定したキーだけを正規化済み JSON として比較します。結果にキーがない場合は `null` と比較します。

</details>

<details>
<summary>結果の形式</summary>

- `view` は最前面のページです。形式は `{ "name", "title", "depth", "state", "type", "emptyText" }`。`type` は `list`、`detail`、`form` のいずれかで、`state` と `emptyText` はページにある場合のみ含まれます。フォームには送信キーのタイトル `submit` と、`{ "id", "type", "title", "value", "required", "error" }` 形式の `fields` も含まれます。`required` と `error` は該当する場合のみです。詳細ページの1行は `detail` にタイトル、詳細、アクションを持ちます。
- 行は `{ "id", "title", "subtitle", "answer", "accessories", "aliases", "keywords", "icon", "image", "section", "detail", "actions" }` です。各項目は存在するときだけ含まれます。`detail` は `{ "image", "markdown", "metadata" }`、各アクションは `{ "title", "copy" | "paste" | "url" | "run" | "push" }` 形式です。テンプレートには `"template": true` が付き、結果には未入力のテキストが表示されます。`id` は項目固有の ID、または `#0`、`#1` などです。
- `error` は `dupin ext run --json` と同様の診断で、`code`、`message`、`file`、`field`、`line`、`column`、`hint` を持ちます。

</details>

<details>
<summary>ステップの実行方法</summary>

`activate` ではランチャーが付けるアクション ID も使えます。行の最初の Copy、Paste、Open URL はそれぞれ `copy`、`paste`、`open`、その他は `action-<index>` です。

クエリステップはキーワード検索と同様に回答します。空でないクエリには `search` の行を使い、次に `items()` カタログの一致項目を Dupin のマッチャーで順位付けします（フィクスチャにはない使用履歴は使いません）。クエリで順位付けされた項目からは `section` が外れます。その後、クエリを埋め込んだ Web 検索を行います。

フィクスチャはランチャーと同じくステップ間でカタログを保持します。`activate` または `event` のハンドラーが `items.invalidate()` を呼ぶと、結果に `invalidated: true` が含まれます。次のクエリでは `reason` が `"invalidated"` の `items` リクエストをカーソルとともに送り、返された更新を適用します。リポジトリの `extensions/` など Dupin の同梱拡張機能が置かれるフォルダー内のパッケージは、ランチャーと同じく同梱パッケージとして再生します。専用ストレージを持ち、別パッケージのコマンドに入る動作も再現できます（同梱パッケージのみ可能）。

</details>

### 環境

| `environment` のキー | 既定値                         | 固定するもの                        |
| -------------------- | ------------------------------ | ----------------------------------- |
| `now`                | `"2026-01-01T09:00:00Z"`       | 進まない時計。                      |
| `seed`               | `1`                            | `Math.random`。                     |
| `timeZone`           | `"UTC"`                        | 拡張機能ホストのタイムゾーン。      |
| `locale`             | `"en-GB"`                      | ヘッドレス描画の `LANG`。           |
| `theme`              | `"dark"`                       | `render` の外観。                   |
| `window`             | `{ "width": 680, "scale": 2 }` | `render` のパネルサイズとスケール。 |

<details>
<summary>各キーの詳細</summary>

| `environment` のキー | 既定値                         | 固定するもの                                                                                                    |
| -------------------- | ------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| `now`                | `"2026-01-01T09:00:00Z"`       | UTC の時刻。ミリ秒は任意です。`Date.now()` と `new Date()` はこの値を返し、時刻は進みません。                   |
| `seed`               | `1`                            | `Math.random`。同じ seed なら同じ数列を返します。                                                               |
| `timeZone`           | `"UTC"`                        | 拡張機能ホストのタイムゾーン。ローカル時刻を扱う `Date` メソッドに使う、この Mac にある tz データベース名です。 |
| `locale`             | `"en-GB"`                      | ヘッドレス描画の `LANG`。ゲストには `Intl` がないため、現時点で結果には影響しません。                           |
| `theme`              | `"dark"`                       | `render` の外観。`dark` または `light`。                                                                        |
| `window`             | `{ "width": 680, "scale": 2 }` | `render` のパネル幅（400〜1200ポイント）、スケール（1〜3）、任意の高さ（60〜2000ポイント）。                    |

</details>

### 応答

`replies` では、この Mac の代わりにホストリクエストへサービスごとに回答します。対象は `http`、`files`、`exec`、`storage`、`clipboard`、`dictionary`、`calculator`、`calendar`、`contacts`、`windows`、`context`、`audio` と、各 scope の許可を決める `consent` です。応答が指定されていないリクエストは、ネットワーク、プログラム、手元のファイルにアクセスせず失敗します。

<details>
<summary>各応答の詳細</summary>

各リクエストは必ずブローカーを経由し、`package.json` で宣言された scope に照らして検査されます。宣言されていない接続先、許可範囲外のメソッドやパス、入力中のクリップボード読み取りは、応答を検索する前にランチャーと同じように失敗します。

| `replies` のキー | 値                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `http`           | `[{ "request": { "method", "url" }, "response": { "status", "headers", "body" または "json" } }]`。既定の `method` は `GET`、`status` は `200` です。URL は完全一致が必要です。それ以外のリクエストは `network` で失敗します。                                                                                                                                                                                                                                                                              |
| `files`          | 宣言された各 `files` scope の内容を名前で指定します。`file` scope は文字列、`directory` scope は相対パスとテキストのオブジェクトです。各 scope は指定したファイルだけを含む一時フォルダーに割り当てられ、省略時は空です。`files.root` は `~/` 以下のパスを指定する scope に対し、ホームを `/Users/dupin` として報告します。それ以外は `/fixture/<name>` です。これにより Mac ごとに結果が変わりません。パスを指定する scope が未決定の場合は、この Mac にフォルダーがない場合と同様に見つからない扱いです。 |
| `exec`           | `[{ "profile", "args", "status", "stdout", "stderr" }]`。`profile` は宣言した名前（`@script:` を含む）です。`args` を指定した場合は、入力でテンプレートを埋めた後の引数と一致する必要があります。実際には何も実行しません。                                                                                                                                                                                                                                                                                 |
| `storage`        | フィクスチャ開始時にパッケージのストレージが持つ各レコードの `data`。古い順に並び、宣言済み容量内に一時ストアとして保存され、フィクスチャ終了時に破棄されます。                                                                                                                                                                                                                                                                                                                                             |
| `clipboard`      | クリップボード読み取りの戻り値。例：`{ "type": "text", "text": "…" }`。空の場合は `null`。監視中のコピーは `event` ステップとして渡します。                                                                                                                                                                                                                                                                                                                                                                 |
| `dictionary`     | 各語句の項目を[辞書](./extension-permissions.ja.md#辞書)の形式で指定します。それ以外の語句は `unavailable` で失敗します。                                                                                                                                                                                                                                                                                                                                                                                   |
| `calculator`     | 各式の回答を[計算機](./extension-permissions.ja.md#電卓)の形式で指定します。回答できない式には `null` を指定します。それ以外の式は `unavailable` で失敗します。                                                                                                                                                                                                                                                                                                                                             |
| `calendar`       | 読み取りで参照できるイベントを[カレンダー](./extension-permissions.ja.md#カレンダー)の形式で指定します。範囲と重なり `query` に一致するものを `order` に従って返します。日数は `now` から UTC で数えます。                                                                                                                                                                                                                                                                                                  |
| `contacts`       | `[{ "id", "name", "organization", "emails": [{ "label", "value" }], "phones": [{ "label", "value" }] }]`。読み取り可能な連絡先カードを、連絡先アプリの表示順に指定します。サービスが件数を制限してリンクを作成する前の値です。`id` 以外は省略できます。キー自体を省略すると、すべての読み取りが `unavailable` で失敗します。                                                                                                                                                                                |
| `windows`        | `{ "displays": [...], "focused": … }`。ディスプレイとフォーカス中ウィンドウを[windows サービス](./extension-permissions.ja.md#windows)の形式で指定します。ウィンドウがない場合は `null`。移動は Mac 上と同じ範囲検査を通り、`focused` を更新するため次のステップでは移動後の状態が見えます。                                                                                                                                                                                                                |
| `context`        | `{ "frontmost": …, "document": … }`。[context サービス](./extension-permissions.ja.md#コンテキスト)の形式でアプリとファイルを指定します。該当なしの場合は `null` または省略します。                                                                                                                                                                                                                                                                                                                         |
| `audio`          | `{ "outputs": [...], "inputs": [...], "volumeSteps": 16 }`。[audio サービス](./extension-permissions.ja.md#オーディオ)の形式でオーディオデバイスを指定します。デバイスが音量を丸める段階数も任意で指定できます。既定デバイス、音量、ミュートの変更は Mac 上と同じ検査を通り、状態が更新されるため次のステップで変更を確認できます。                                                                                                                                                                         |
| `consent`        | grant ファイルと同じ scope 名で、各 scope への判断を指定します。`"allow"`、`"deny"`（許可後に取り消す）、`"pending"`（`needs-consent`）を指定します。省略した scope は許可済みとして扱い、macOS のアクセス権も許可済みとします。パッケージが宣言していない scope を指定するとエラーです。                                                                                                                                                                                                                   |

</details>

## MCP 経由で使う

[`dupin mcp --workspace DIR`](./mcp.ja.md#拡張機能ツール) は、`DIR` 内のパッケージに対してエージェントが使える `ext_check`、`ext_run`、`ext_test`、`ext_render` を提供します。

<details>
<summary>コマンドとの違い</summary>

上記コマンドをオフラインで実行します。ビルドは行わず、ワークスペースにも書き込みません（`ext_test` は更新しません）。ユーザーが許可した scope は適用されず、macOS にアクセス許可を求めることもありません。`ext_render` は PNG 自体を返します。

</details>
