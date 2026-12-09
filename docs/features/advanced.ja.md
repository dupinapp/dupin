# 高度な構成

`config.toml`の`[advanced]`を使うと、Dupinの検索構成を変更できます。データソースが使うmatcherとsorter、メイン検索に追加する検索対象、各種類の行に付ける操作と表示順を指定します。Shougo Matsushita氏の[ddu.vim](https://github.com/Shougo/ddu.vim)の構成モデルに沿っています。

## 開き方

`config.toml`の`[advanced]`テーブルを編集します。設定 → 検索で現在の設定を確認できます。

## 表示内容

- 設定 → 検索に、`[advanced]`が設定した読み取り専用の構成を表示します。
- 選んだmatcherとsorterで照合・並べ替えた行。
- メイン検索では、追加したデータソースの結果をアプリの下に表示します。
- 操作画面には、種類に追加した操作を、その種類本来の操作の後に表示します。その後に有効なパッケージが既定で追加する操作が続きます。
- 操作画面には、種類ごとに指定した順番で操作を表示し、非表示にした操作は出しません。

## 操作

| キー／操作                                               | 内容                                                                      |
| -------------------------------------------------------- | ------------------------------------------------------------------------- |
| 入力欄の末尾で<kbd>→</kbd>、<kbd>⌘K</kbd>、<kbd>⌃K</kbd> | 操作画面を開き、行の種類に追加した操作を指定順に表示します                |
| `script`操作                                             | 行の値を唯一の引数として[スクリプトコマンド](./scripts.ja.md)を実行します |
| `url`操作                                                | 行の値を埋め込んだURLを開きます                                           |
| `extension`操作                                          | 許可後、行の値を使って拡張機能の種類別操作を実行します                    |
| <kbd>↩</kbd>、<kbd>⌘↩</kbd>、<kbd>⌘Y</kbd>、**Send to…** | 非表示にした操作を実行する場合も含め、行の種類が元々行う操作を維持します  |

その他のキーは[キー操作](../usage.ja.md#キー操作)を参照してください。

## 注意点

- テーブルに書いた箇所だけを変更します。設定がなければ、空のファイルと同じ動作です。
- 操作を隠すと操作画面からだけ取り除きます。[非表示と順序](#hide-and-order)を参照してください。
- `[advanced]`が無効だと`config.toml`全体が無効になります。[問題](#problems)を参照してください。
- [Home Managerモジュール](../configuration.ja.md#nix)では`settings.advanced`に設定します。設定画面でテーブル全体がロックされます。

<details>
<summary>補足</summary>

- matcherとsorterを指定できるのは`apps`と`folder`だけです。
- 拡張機能自身の行に`file`や`app`の操作を追加することはできません。また、行に追加した`text`や`url`操作について拡張機能へ知らせることもありません。

</details>

## 設定

```toml
[advanced.sources.apps]
matcher = "builtin.prefix"

[[advanced.kinds.url.actions]]
title = "Wayback Machineで開く"
url = "https://web.archive.org/web/{url}"

[advanced.kinds.file]
hide = ["quick-look"]
order = ["reveal"]
```

| テーブル                            | 変更内容                                                                    |
| ----------------------------------- | --------------------------------------------------------------------------- |
| `[advanced.sources.<source>]`       | データソースの[matcherとsorter](#sources)                                   |
| `[advanced.commands.default]`       | アプリ以外に[メイン検索](#the-main-search)で検索する対象                    |
| `[[advanced.kinds.<kind>.actions]]` | 種類のすべての行に追加する[操作](#kind-actions)                             |
| `[advanced.kinds.<kind>]`           | 操作画面で種類の操作を[非表示にする、または先頭に表示する](#hide-and-order) |

<details>
<summary>構成の仕組みと詳しい例</summary>

Dupinの組み込み検索は、データソースが項目を作り、フィルターが照合・並べ替え、種類が各行の操作を定義する構成です。`[advanced]`はその一部を変更し、機能が決めるほかの部分はそのままにします。設定 → 検索には、`[advanced]`で設定した読み取り専用の構成を表示します。変更するには`config.toml`を編集してください。

```toml
[advanced.sources.apps]
matcher = "builtin.prefix"

[advanced.commands.default]
append_sources = ["files"]

[[advanced.kinds.file.actions]]
title = "Zedで開く"
script = "open-in-zed"

[[advanced.kinds.url.actions]]
title = "Wayback Machineで開く"
url = "https://web.archive.org/web/{url}"
```

</details>

## データソース

`[advanced.sources.<source>]`で`apps`（インストール済みアプリ）または`folder`（[フォルダー閲覧](./folder-browsing.ja.md)）の`matcher`と`sorter`を設定します。

| キー      | 既定値              | 値                                                                                          |
| --------- | ------------------- | ------------------------------------------------------------------------------------------- |
| `matcher` | `builtin.fuzzy`     | `builtin.fuzzy`、`builtin.prefix`、または[パッケージ](#extensions)の`<package>/<filter>`    |
| `sorter`  | `builtin.relevance` | `builtin.relevance`、`builtin.title`、または[パッケージ](#extensions)の`<package>/<filter>` |

<details>
<summary>データソース一覧と組み込み処理</summary>

| データソース     | 内容                                      | フィルターステージ |
| ---------------- | ----------------------------------------- | ------------------ |
| `apps`           | インストール済みアプリ、メイン検索        | 対応               |
| `files`          | Spotlightのファイル検索                   | 非対応             |
| `files.contents` | Spotlightの内容検索、`in`                 | 非対応             |
| `folder`         | [フォルダー閲覧](./folder-browsing.ja.md) | 対応               |
| `recent`         | [最近使った項目](./recent-items.ja.md)    | 非対応             |

`apps`と`folder`だけが自身の候補を照合します。Spotlightと最近使った項目は独自の索引で検索し、どちらのステージも使いません。

| 組み込み機能        | 内容                                                                                                                                                       |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `builtin.fuzzy`     | 検索語の文字を順番に含む結果を探します。先頭一致、単語の先頭、連続文字を優先し、使用回数に関係なく、検索語で始まる名前や単語をほかの一致より上に表示します |
| `builtin.prefix`    | 大文字・小文字を区別せず、検索語で始まる名前または名前内の単語だけを探します                                                                               |
| `builtin.relevance` | 最適な一致を先に表示します。利用履歴により選択した項目が上がります                                                                                         |
| `builtin.title`     | 大文字・小文字を区別せず名前順に表示します。利用履歴は順序に影響しません                                                                                   |

フォルダー閲覧ではどちらのsorterでも、フォルダーを先に表示します。

</details>

## メイン検索

`[advanced.commands.default]`の`append_sources`に、メイン検索自身の検索対象に追加するデータソースを指定します。`files`と`files.contents`を指定すると、最大`file_limit`件までのSpotlight結果をアプリの下に表示します。

<details>
<summary>追加できないもの</summary>

`apps`はメイン検索自身のソースであり、`folder`は閲覧中フォルダーの項目だけを一覧表示するため、どちらも追加できません。無効な機能（既定で無効な`recent`など）のソースは、通知を表示して除外します。拡張機能はデータソースとして直接追加しません。マニフェストの`defaultSearch`が有効なパッケージのカタログだけがメイン検索に加わります。

</details>

## 種類別の操作

`[[advanced.kinds.<kind>.actions]]`で種類（`text`、`url`、`file`、`app`）のすべての行に最大16個の操作を追加できます。操作画面では、その種類本来の操作の後に表示します。それぞれに`title`と、`script`、`url`、`extension`のいずれか1つを設定します。

<details>
<summary>種類、キー、プレースホルダー</summary>

Enter、⌘Enter、Send to…の動作は変わりません。

| 種類   | 行                   | 渡す値         | URLのプレースホルダー |
| ------ | -------------------- | -------------- | --------------------- |
| `text` | テキスト             | テキスト       | `{text}`              |
| `url`  | URL                  | URL            | `{url}`               |
| `file` | ファイルとフォルダー | ファイルのパス | `{path}`、`{name}`    |
| `app`  | アプリ               | アプリのパス   | `{path}`、`{name}`    |

| キー        | 実行内容                                                                                                                                                          |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `script`    | scriptsフォルダーにある[スクリプトコマンド](./scripts.ja.md)のファイル名。行の値を唯一の引数として渡すため、`# @dupin.argument path`のように引数を宣言します      |
| `url`       | ホスト名を含む`http`または`https` URLを開きます。行の値をパーセントエンコードして、ホスト名より後ろにあるプレースホルダーへ埋め込みます。`{name}`はファイル名です |
| `extension` | `<package>/<name>`形式で指定する[拡張機能](#extensions)の種類別操作                                                                                               |

</details>

<details>
<summary>操作を付ける行</summary>

操作の実行時にDupinがスクリプトを探します。パネルを開いたままにするかはスクリプトの出力モードで決まります。パスが有効なUTF-8でない場合、スクリプトやURLへ別のパスが渡るため、設定した操作は付きません。

`file`と`app`の操作はDupin自身のソースから見つかった行（アプリ検索、ファイル検索、内容検索、フォルダー閲覧、最近使った項目）に表示します。[拡張機能](./extensions.ja.md)の行は、テキストをそのままコピーする場合は`text`、URLを開く場合は`url`として扱います。コピーする最初のテキストと開く最初のURLに、ユーザーだけが実行できる`text`／`url`操作を適用します。拡張機能にはこの操作の存在を知らせません。拡張機能が指定したパス（`file`）はDupinが検証していないため、`file`または`app`操作を付けません。

</details>

## 非表示と順序

`[advanced.kinds.file]`と`[advanced.kinds.app]`で、アクションIDの一覧`hide`と`order`を指定します。`hide`は操作画面から隠し、`order`は指定順に先頭へ表示します。ほかの操作は通常の順で続きます。

```toml
[advanced.kinds.file]
hide = ["quick-look", "compress"]
order = ["reveal", "open"]
```

| キー    | 指定内容                                               | 動作                                                                 |
| ------- | ------------------------------------------------------ | -------------------------------------------------------------------- |
| `hide`  | 種類のアクションIDまたは`<package>/<action>`を最大32個 | 操作画面から隠します。キー操作からは実行できます                     |
| `order` | 同じ形式                                               | 指定順に先頭へ表示し、残りを通常順で続けます。Send to…は常に最後です |

<details>
<summary>アクションID一覧</summary>

IDは固定されており、どのリリースでも同じ操作を示します。

| 種類   | ID           | 操作                                  |
| ------ | ------------ | ------------------------------------- |
| `file` | `open`       | Open。<kbd>↩</kbd>で実行              |
| `file` | `browse`     | Browse。フォルダーのみ                |
| `file` | `open-with`  | Open with…                            |
| `file` | `reveal`     | Reveal in Finder。<kbd>⌘↩</kbd>で実行 |
| `file` | `quick-look` | Quick Look。<kbd>⌘Y</kbd>で実行       |
| `file` | `copy`       | Copy                                  |
| `file` | `copy-name`  | Copy name                             |
| `file` | `rename`     | Rename…                               |
| `file` | `move-to`    | Move to…                              |
| `file` | `copy-to`    | Copy to…                              |
| `file` | `duplicate`  | Duplicate                             |
| `file` | `compress`   | Compress                              |
| `file` | `trash`      | Move to Trash                         |
| `app`  | `open`       | Open。<kbd>↩</kbd>で実行              |
| `app`  | `reveal`     | Reveal in Finder。<kbd>⌘↩</kbd>で実行 |
| `app`  | `quick-look` | Quick Look。<kbd>⌘Y</kbd>で実行       |
| `app`  | `pin`        | Pin to Recent Items                   |
| `app`  | `unpin`      | Unpin from Recent Items               |

file行の既定順です。`rename`から`compress`まではUTF-8として有効な名前がある行だけ、`browse`はフォルダーだけ、`pin`と`unpin`は[最近使った項目](./recent-items.ja.md)が有効なときだけ表示します。行にないIDを指定しても、その行には影響しません。

</details>

<details>
<summary>キー、構成した操作、ほかの種類</summary>

非表示にしても操作を無効にはしません。<kbd>↩</kbd>と<kbd>⌘↩</kbd>は引き続き`open`と`reveal`、<kbd>⌘Y</kbd>は`quick-look`を実行します。使い慣れたキーを維持しつつ、対応する行だけ隠せます。確認が必要な非表示操作は、確認画面を出すためだけに表示します。

[パッケージの種類別操作](#extensions)は`actions`で追加した場合も[既定](#default-kind-actions)で追加された場合も`<package>/<action>`形式で指定します。パッケージが種類へ構成していない操作を指定しても影響しません。`script`と`url`にはIDがなく、`order`に指定した操作の後で、追加した順に表示します。隠すには`actions`から削除してください。

`text`と`url`ではこれらのキーを使いません。拡張機能の行には拡張機能自身の操作を表示し、Dupinの`text`と`url`操作はそれぞれ<kbd>↩</kbd>の動作だけです。

</details>

## 拡張機能

拡張機能はマニフェスト（[拡張機能マニフェスト](./extension-manifest.ja.md)）の`provides`オブジェクトでフィルターと種類別操作を宣言できます。`config.toml`で`<package>/<name>`を指定するまで構成しません。ただし、パッケージが`default`を宣言した種類別操作は、パッケージ有効中にその種類の全行へ追加します（[既定の種類別操作](#default-kind-actions)）。

```toml
[advanced.sources.apps]
matcher = "kana/romaji"
```

<details>
<summary>宣言とエクスポート</summary>

`<package>`には`package.json`のパッケージ名を指定します。各機能はパッケージのエントリーモジュールからエクスポートします。

```toml
[advanced.sources.apps]
matcher = "kana/romaji"

[[advanced.kinds.file.actions]]
title = "アップロード"
extension = "uploader/upload"
```

```json
"dupin": {
	"title": "Kana",
	"keyword": "kana",
	"capabilities": { "rows": { "app": ["title"] }, "query": ["read"] },
	"provides": { "filters": { "romaji": { "stage": "matcher" } } }
}
```

```js
export const filters = {
	romaji(input) {
		return input.candidates
			.map((candidate, index) => ({ index, score: 0, title: toRomaji(candidate.title) }))
			.filter((found) => found.title.startsWith(input.query))
			.map(({ index, score }) => ({ index, score }));
	},
};
```

| 宣言                           | 定義                                   | 構成先                                       | 必要な許可                                                         |
| ------------------------------ | -------------------------------------- | -------------------------------------------- | ------------------------------------------------------------------ |
| `provides.filters.<name>`      | `stage`に`matcher`または`sorter`       | `apps`または`folder`の`matcher`／`sorter`    | `title`を読む`rows:app`または`rows:file`。matcherでは`query`も必要 |
| `provides.kinds.<kind>.<name>` | `field`に`text`、`url`、`name`、`path` | 種類別操作の`extension = "<package>/<name>"` | 該当フィールドの`rows:<kind>`                                      |

種類別操作には、`title`、`default`、`confirm`、app操作には`when`も宣言できます。

| キー      | 意味                                                                                                                                |
| --------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `title`   | Dupinが既定構成で使う操作画面の名前。1行、最大128バイト。`default`に必要です                                                        |
| `default` | `true`ならパッケージが有効な間、その種類のすべての行に追加します                                                                    |
| `confirm` | `true`なら、構成場所に関係なくMove to Trashのように実行前に確認します（例：「Safariを強制終了しますか？」。ボタンにタイトルを表示） |
| `when`    | `"running"`なら、アプリ起動中だけ、構成場所に関係なく表示します                                                                     |

matcherは候補ごとに`{ index, score?, positions? }`を返します。sorterはすべてのindexを並び順に1回ずつ返します。`dupin.d.ts`に`Provides`、`Filters`、`FilterInput`、`FilterMatch`、`KindActionData`を定義しています。

</details>

<details>
<summary>フィルターの実行</summary>

フィルターには対象ソースの候補1バッチ分のタイトル（最大1000件、各512バイト）が渡され、matcherには検索語も渡します。パッケージが並べた行はその順を維持し、利用履歴は順序を変えません。フィルターは入力中にサンドボックス内で実行され、パッケージのアクセス許可は使えません。ホスト要求はすべて失敗します。

各バッチの前にDupinはブローカーで、ソース種類（アプリなら`rows:app`、フォルダーなら`rows:file`）の`title`と、matcherの場合は`query`も許可されているか確認します。実行中に許可を取り消した場合は応答を破棄します。まだ許可されていない要求は設定 → Extensionsで確認できます。

パッケージが起動していない、該当stageのフィルターを提供しない、必要な許可がない、250 msを超える、有効なindex以外を返す、または候補が1000件を超える場合、その検索ではソース自身のstageを使い、理由を一度ログに記録します。

</details>

<details>
<summary>種類別操作の実行</summary>

種類別操作は`actions`エクスポートです。Dupin自身のソースで見つけた行だけに表示し、拡張機能の行を別パッケージの種類別操作に渡しません。選択すると、選択した操作に限って`rows:<kind>`と該当フィールドをブローカーに要求し、パッケージのほかの操作と同様に、効果を伴って`actions[name]({ <field>: value })`を実行します。フィールドが許可されていない場合は理由を表示します。

</details>

### 既定の種類別操作

パッケージの`default`操作は`[[advanced.kinds.<kind>.actions]]`の追加操作の後に、パッケージ名の順に並びます。`<package>/<action>`形式で名前を付けるため、種類本来の操作と同様に[`hide`と`order`](#hide-and-order)で非表示・移動できます。

```toml
[advanced.kinds.app]
hide = ["running-apps/quit_forcibly"]
order = ["open", "running-apps/quit"]
```

`[[advanced.kinds.<kind>.actions]]`で同じ操作を独自のタイトルと位置で指定した場合、Dupinは既定操作として重複追加しません。

<details>
<summary>表示条件</summary>

既定操作はほかのパッケージの種類別操作と同様に、Dupin自身のソースが見つけた行だけに表示し、パッケージが有効な間だけ使えます。パッケージを無効にすると表示しません。`when = "running"`を宣言した操作は、操作画面を開くときに、その時点で起動しているアプリを確認します。入力を待たせません。起動していないアプリの操作画面には表示されません。

</details>

## 問題

`[advanced]`に誤りがあると、問題箇所を示して`config.toml`を無効にします。起動時は既定値を使い、再読み込み時は最後に有効だった設定を維持します。

<details>
<summary>エラーになる条件</summary>

Dupinが認識しないキー、存在しないソース・matcher・sorter、ソースにないstage、`/`を含むスクリプト名、ルールに合わないURLテンプレート、`<package>/<name>`形式でないフィルターや操作は無効です。種類に存在しないID、重複したID、`hide`と`order`の両方にあるID、`text`や`url`に`hide`／`order`を指定した場合もエラーです。再読み込み中は構成を含め最後に有効だった設定を維持します。スクリプトが見つからない場合は操作の実行時に通知します。

</details>
