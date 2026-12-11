# 拡張機能マニフェスト

拡張機能のマニフェストは`package.json`の`dupin`キーです。Dupinの設定とJavaScriptツールを1つのファイルにまとめられます。Dupinはコードを実行する前に、マニフェストを通常のJSONとして読み込みます。

```json
{
	"name": "word-count",
	"version": "0.1.0",
	"dupin": { "title": "Word Count", "keyword": "wc" }
}
```

| キー                  | 既定値    | 意味                                                                                                                                                                           |
| --------------------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `name`                | 必須      | 拡張機能のID。小文字、数字、ハイフンを1～64文字使い、拡張機能間で一意にします。npmスコープは使えません                                                                         |
| `version`             | 必須      | 空白なしで1～32文字です                                                                                                                                                        |
| `dupin.title`         | 必須      | キーワードのチップと設定画面に表示する名前。最大80文字です                                                                                                                     |
| `dupin.keyword`       | 必須      | 空白なしで最大32バイトです。[シェーダー](#shaders)だけを提供するパッケージは指定しません。メイン検索から入力内容を受け取るCalculatorも指定せず、そのコピーでも省略します       |
| `dupin.icon`          | なし      | `sf:`とSF Symbol名、またはフォルダー内の画像ファイル。[アイコン](#icons)を参照してください                                                                                     |
| `dupin.main`          | `main.js` | `search`または`items`をエクスポートするモジュール。パッケージ内の`.js`、`.mjs`、`.ts`、`.mts`、`.tsx`ファイルを指定します（例：`dist/index.js`、`src/main.ts`）                |
| `dupin.defaultSearch` | `false`   | `true`なら、パッケージの[`items()`](./extension-api.ja.md#items-ctx)カタログも[メイン検索](./extension-api.ja.md#主な検索)に表示し、アプリと同じように順位付けします           |
| `dupin.emptyQuery`    | `false`   | `true`なら、キーワードを入力した時点で空の検索語を使って[`search`](./extension-api.ja.md#search-query-ctx)を呼びます。予定など、入力前から表示する情報があるパッケージ向けです |
| `dupin.match`         | `"fuzzy"` | `"words"`なら、履歴検索と同様にカタログを照合します。[単語の照合](./extension-api.ja.md#一致する単語)を参照してください                                                        |
| `dupin.preferences`   | なし      | 各呼び出しが`ctx.preferences`として受け取る選択肢。[設定項目](#preferences)を参照してください                                                                                  |
| `dupin.capabilities`  | なし      | 拡張機能が要求できる機能。[拡張機能のアクセス許可](./extension-permissions.ja.md)を参照してください                                                                            |
| `dupin.provides`      | なし      | `[advanced]`用のフィルターと種類別アクション。[高度な構成](./advanced.ja.md#拡張機能)を参照してください                                                                        |
| `dupin.shaders`       | なし      | パッケージが提供する背景シェーダー。[シェーダー](#shaders)を参照してください                                                                                                   |

> [!NOTE]
> `dupin`内にこれ以外のキーがあるとエラーになります。`scripts`、`dependencies`、`devDependencies`など`package.json`のほかのキーは無視します。

<details>
<summary>Dupinが認識しないフォルダーとキーワード</summary>

`package.json`に`dupin`キーのないフォルダーは拡張機能ではなく、設定画面にその旨を表示します。ほかのコマンドがすでに使っているキーワード（`in`、Dictionaryの別名、`config.toml`または別の拡張機能のWeb検索キーワードなど）は設定画面に表示して、その拡張機能をスキップします。拡張機能がほかの機能からキーワードを奪うことはありません。Web SearchはキーワードがなくてもWeb検索を一覧表示します。

</details>

### アイコン

`dupin.icon`は、キーワードのチップ、設定 → Extensions、メイン検索の行で使うパッケージ独自のアイコンです。`sf:`とSF Symbol名（`sf:puzzlepiece.extension`のようなASCII英字、数字、ピリオドを1～64文字）、またはパッケージ内の画像ファイルを指定します。画像ファイルは項目の[`icon`](./extension-api.ja.md#search-query-ctx)と同様に扱います。ファイルがない場合や、シンボリックリンクがパッケージ外を参照する場合はパッケージを読み込めません。

## 設定項目

`preferences`には最大16個の選択肢を名前で指定します。それぞれ1行の`title`と`default`を設定します。

```json
"preferences": {
	"compact": { "title": "Compact rows", "type": "checkbox", "default": true },
	"range": { "title": "Range", "type": "select", "options": ["1d", "7d"], "default": "7d" },
	"count": { "title": "Rows", "type": "number", "min": 1, "max": 100, "default": 20 }
}
```

| `type`     | 設定項目                |
| ---------- | ----------------------- |
| `checkbox` | `default`               |
| `select`   | `options`、`default`    |
| `number`   | `min`、`max`、`default` |

`items`、アクション、イベントの呼び出しはそれぞれ`ctx.preferences`として設定を受け取ります。値は呼び出し中に変更できません。設定を変更するとカタログを破棄し、次に使うとき新しい設定で再登録します。

<details>
<summary>設定値の由来</summary>

パッケージとして同梱される機能は、設定画面の専用項目から値を選びます。それ以外のパッケージでは、現在は既定値を使います。[Snippets](./snippets.ja.md)や[Web searches](./web-searches.ja.md)のように`config.toml`を読む同梱機能向けにDupinが提供するパッケージは、設定項目を宣言しなくても、スニペットやWeb検索の一覧などを取得します。コピーしたパッケージでは、同梱版から変更するまで取得できます。

</details>

## シェーダー

`"shaders"`には、[背景シェーダー](./shaders.ja.md)を名前で最大16個登録します。それぞれに設定画面用の`title`と、パッケージ内の`.wgsl`ファイルを指定します。

```json
"shaders": {
	"grid": { "title": "Neon Grid", "file": "shaders/grid.wgsl" }
}
```

設定 → 外観の**Backdrop**に表示し、`config.toml`では`backdrop = "ext:<package>/<name>"`の形式で指定します。`keyword`のないパッケージはシェーダー集として扱います。Dupinはコードを実行しないため、`main`は不要です。また、`main`、`defaultSearch`、`emptyQuery`、`match`、`preferences`、`capabilities`、`provides`は指定できません。詳しくは[シェーダーの共有](./shaders.ja.md#シェーダーの共有)を参照してください。

## モジュールとTypeScript

モジュールは同じフォルダーの`.js`または`.mjs`ファイルを、拡張子を含む相対パスで読み込めます（`import { rows } from "./lib/rows.js"`）。`dupin.main`がTypeScriptなら`.ts`、`.mts`、`.tsx`も読み込めます。また、ホストモジュール`dupin`を利用できます。それ以外は解決できません。パッケージ名、URL、絶対パス、パッケージ外を指すパスやシンボリックリンクは使えません。

型を消去するだけで動くTypeScriptはそのまま実行できます（[ビルド不要のTypeScript](#typescript-without-a-build)を参照）。JSX、コンパイルが必要なTypeScript、npmパッケージは手元でビルドし、Rolldownを使う`dupin ext build`で拡張機能を1つのJavaScriptモジュールにまとめます。`dupin ext new <dir> --bundle`でビルド用のパッケージを作れます（[バンドルの作成](./extension-distribution.ja.md#バンドルの作成)）。Dupinは型チェックを行わず、パッケージマネージャーやパッケージのスクリプトも実行しません。

### ビルド不要のTypeScript

`dupin.main`が`.ts`、`.mts`、`.tsx`ファイルなら、パッケージ内のTypeScriptファイルもモジュールとして扱い、拡張機能ホストがコンパイル時に型を消去します。型チェックはしないため、必要に応じて`tsc --noEmit`を実行してください。

- `allowImportingTsExtensions`で`tsc`が受け付けるように、`./util.ts`のように拡張子を付けてTypeScriptファイルを読み込みます。
- 型は`import type`または`type`指定子で読み込みます。値として読み込んだ型は残りますが、エクスポートする実体がないためリンクに失敗します。ひな形の`verbatimModuleSyntax`と`erasableSyntaxOnly`は両方の誤りを`tsc`とエディターで検出します。
- 宣言ファイル（`.d.ts`、`.d.mts`）はモジュールではなく、コンパイルもしません。
- `dupin.main`がJavaScriptならTypeScriptファイルは無視します。バンドルするパッケージでは、ソースを同じ場所に置けます。

npmパッケージを使う場合、以下で拒否される構文が必要な場合、または1ファイルで配布する場合は`dupin ext build`でバンドルします。作成方法や既存パッケージの変換方法は[バンドルの作成](./extension-distribution.ja.md#バンドルの作成)を参照してください。

<details>
<summary>消去される構文</summary>

型注釈、インターフェース、型エイリアス、型引数、型だけの構文は、改行を維持したまま同じ長さの空白に置き換わります。エラーやスタックフレームの行・列がソースと一致するため、ソースマップは不要です。2000行のファイルの消去は約1.3ミリ秒です。

消去するもの：型注釈と戻り値の型、`interface`、`type`、型パラメーターと引数、`as`、`satisfies`、非nullの`!`、`import type`、`export type`と`type`指定子、`declare`、`abstract`クラスとメンバー、オーバーロード宣言、名前の後の`?`と`!`、クラスメンバーの`public`、`private`、`protected`、`readonly`、`override`、インデックスシグネチャ、`implements`、`this`パラメーター、型だけを含む名前空間。

</details>

<details>
<summary>ビルドが必要な構文</summary>

次の構文は`typescript-needs-build`エラーになり、ファイル、行、列、ヒントを表示します：`enum`（`const`や`declare const enum`も含む。列挙値はコンパイラーが埋め込みます）、値を含む`namespace`または`module`、パラメーターのプロパティ（`constructor(private x)`）、デコレーター、JSX、`import x = require(…)`、`import A = B.C`、`export =`。JavaScriptを生成するためのコンパイラーが必要です。ヒントに従って書き換えるか、パッケージをバンドルしてください。

`<T>value`形式の型アサーションも`erasableSyntaxOnly`が拒否します。`return`の後に行末まで続く型を消すと、その位置で文が終わるためです。代わりに`value as T`と書いてください。括弧が1000段を超えて入れ子になったモジュールは、上限を超えた括弧で`stack-limit`エラーになります。

</details>

## Wasm拡張機能

DupinはWebAssembly拡張機能を実行しません。`extension.toml`があり、`dupin`キーを含む`package.json`がないフォルダーはスキップします。設定 → Extensionsと`dupin ext check`には`extension.toml: Wasm extensions were removed; port to JavaScript`と表示します。

<details>
<summary>移行方法</summary>

`package.json`が正しいJSONでない、または64 KiBを超える場合は、別のエラーを表示します。移行中のファイルを修正する場所を確認できます。[拡張機能](./extensions.ja.md#javascript拡張機能)の説明に従ってJavaScriptで`search`を書き換えるか、`dupin ext new`から始めます。`package.json`に`dupin`キーがあると、残った`extension.toml`は無視します。プッシュしたビューには、まだJavaScriptでの代替機能がありません。

</details>
