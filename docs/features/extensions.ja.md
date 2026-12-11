# 拡張機能

拡張機能は、1つのキーワードに応答するJavaScriptまたはTypeScriptのパッケージです。キーワード、Space、クエリの順に入力すると、拡張機能が返した行をDupinが表示します。拡張機能はDupin内のサンドボックスで動作します。ターミナル、スクリプト、AIエージェントからDupinを操作する場合は、[コマンドライン](./cli.ja.md)または[MCPサーバー](./mcp.ja.md)を使います。

Dupinの検索はすべてパイプラインです。このモデルはShougo Matsushita氏の[unite.vim](https://github.com/Shougo/unite.vim)、[denite.nvim](https://github.com/Shougo/denite.nvim)、[ddu.vim](https://github.com/Shougo/ddu.vim)（[Shougoism](https://zenn.dev/shougo/articles/vimconf-2024)）に着想を得ています。ソースが行を作り、フィルターが一致判定と並べ替えを行い、行の種類が操作を決めます。コアを小さく保ちながら、拡張機能で各段階に機能を追加できます。

<Pipeline>

ソースはクエリに対する行を作り、フィルター（マッチャーとソーター）は一致判定と並べ替えを行います。種類（テキスト、URL、ファイル、アプリ）は行ごとの操作を提供します。拡張機能は独自キーワードを持つソースになったり、マッチャーやソーター（`rows:<kind>` と `query` scope）を提供したり、種類の行に操作（`rows:<kind>`）を追加したりできます。[`[advanced]`](./advanced.ja.md)では各段階を組み替えられます。

</Pipeline>

## 開き方

パネルに拡張機能のキーワードを入力してSpaceを押します。`?`ですべてのキーワードを一覧表示できます。拡張機能は設定 → Extensionsで管理し、`dupin ext`でインストールまたは作成します。

## 表示内容

- キーワードチップに拡張機能のタイトル、その下に行が表示されます。詳細があれば、行の選択時に表示されます。
- 拡張機能が開いたページやフォームは一覧の上に表示されます。
- 許可が必要な場合、行の上に**Turn on _Name_?**または**Allow _Name_ to …?**が表示されます。
- 設定 → Extensionsにはキーワードと有効状態を含む一覧が表示されます。名前、キーワード、パッケージで検索できます（<kbd>⌘F</kbd>、<kbd>↑</kbd>、<kbd>↓</kbd>）。一覧の横には選択中の拡張機能のスイッチ、提供元、scope、保留中のリクエストが表示されます。スキップされたフォルダーと理由も確認できます。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/extensions/keyword-dark.png" />
<img alt="Word Countのサンプル拡張機能。Word Countチップの後に「two words」と入力され、回答「2 words」が表示されています。" src="../images/extensions/keyword-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/extensions/clip-dark.webp" />
<img alt="wcとSpaceを入力するとWord Count拡張機能に切り替わり、two wordsと入力すると2 wordsと表示されます。" src="../images/extensions/clip-light.webp" width="680" />
</picture>

## 操作

| キー／操作                                                 | 内容                                                                                                                                                                                                                  |
| ---------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| <kbd>↩</kbd>                                               | 行の最初のアクションを実行します。                                                                                                                                                                                    |
| <kbd>⌘↩</kbd>                                              | 行の別アクションを実行します。                                                                                                                                                                                        |
| 入力末尾で<kbd>→</kbd>、<kbd>⌘K</kbd>、<kbd>⌃K</kbd>       | 行のアクション一覧を表示します。                                                                                                                                                                                      |
| <kbd>Esc</kbd>、または入力欄が空のときの<kbd>⌫</kbd>       | 拡張機能が開いたページを閉じます。                                                                                                                                                                                    |
| **Turn on _Name_?**                                        | <kbd>↩</kbd>で有効化して再検索します。<kbd>⌘↩</kbd>で設定を開きます。許可は付与しません。                                                                                                                             |
| **Allow**／**Deny**                                        | 行の上のリクエストに回答します。<kbd>↩</kbd>で許可して再検索します。パスを選ぶfilesまたはexec scopeでは設定を開きます。キー操作は[許可のリクエスト](./extension-permissions.ja.md#さらに質問する)を参照してください。 |
| **Request Access**                                         | <kbd>↩</kbd>で必要なアクセスをmacOSに一度だけ要求します。<kbd>⌘↩</kbd>で設定を開きます。                                                                                                                              |
| **_Name_ failed**                                          | <kbd>↩</kbd>で設定を開きます。実行中にアクセス権が変わった場合は、再入力します。                                                                                                                                      |
| 設定 → Extensions → **Allow**、**Revoke**、**Delete Data** | scopeを許可または取り消すか、保存データを削除します。                                                                                                                                                                 |
| `dupin ext install`、`update`、`remove`                    | パッケージを管理します。[インストールと更新](#インストールと更新)を参照。                                                                                                                                             |
| `dupin ext eject NAME`                                     | 同梱拡張機能をコピーして編集します。                                                                                                                                                                                  |
| `dupin ext new`、`dev`、`test`                             | 拡張機能を作成・テストします。[JavaScript拡張機能](#javascript-拡張機能)を参照。                                                                                                                                      |

その他のキー操作は[キー操作](../usage.ja.md#キー操作)を参照してください。

<details>
<summary>各操作の詳細</summary>

| キー／操作                                                        | 内容                                                                                                                       |
| ----------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| <kbd>↩</kbd>                                                      | 行の最初の操作を実行します。順序は**Open URL**、**Copy**、拡張機能独自の操作です。                                         |
| <kbd>⌘↩</kbd>                                                     | 別アクションを実行します。最初の操作が貼り付けで別アクションがない行では、代わりにコピーします。                           |
| <kbd>Esc</kbd>、空欄で<kbd>⌫</kbd>                                | 拡張機能が開いたページを閉じ、開く前に選択していた行へ戻ります。                                                           |
| **Deny**                                                          | 設定で許可するまでscopeを取り消します。                                                                                    |
| **Request Access**                                                | CalendarやAccessibilityなど、必要なアクセスをmacOSに要求します。                                                           |
| 設定 → Extensions → **Extensions folder**                         | インストールまたは作成した拡張機能を有効にします。[有効化](#有効化)を参照。                                                |
| 設定 → Extensions → 拡張機能のスイッチ                            | 拡張機能を有効または無効にします。                                                                                         |
| 設定 → Extensions → **Allow**、**Revoke**                         | scopeを許可または取り消します。パス未指定のfilesまたはexec scopeは、ここで対象ファイル、フォルダー、プログラムを選びます。 |
| `dupin ext install`、`list`、`update`、`remove`、`sync`、`search` | パッケージをインストール・管理します。                                                                                     |
| `dupin ext eject NAME`                                            | [組み込み機能の置き換え](#組み込み機能の置き換え)を参照。                                                                  |
| `dupin ext new`、`dev`、`check`、`run`、`test`、`render`、`types` | [拡張機能の開発とテスト](./extension-testing.ja.md)を参照。                                                                |

</details>

<details>
<summary>フォーム内のキー操作</summary>

| キー                                                | 内容                                                           |
| --------------------------------------------------- | -------------------------------------------------------------- |
| <kbd>Tab</kbd>／<kbd>⇧Tab</kbd>                     | 次または前のフィールドへ移動します。                           |
| <kbd>↓</kbd>／<kbd>↑</kbd>                          | 複数行フィールド以外でフィールド間を移動します。               |
| <kbd>Space</kbd>                                    | チェックボックスを切り替えるか、選択肢を次に進めます。         |
| <kbd>→</kbd>／<kbd>←</kbd>                          | 選択肢を次または前に進めます。チェックボックスも切り替えます。 |
| 複数行フィールド内の<kbd>↩</kbd>                    | 改行します。                                                   |
| <kbd>⌘↩</kbd>、または他のフィールド内の<kbd>↩</kbd> | フォームを送信します。                                         |
| <kbd>Esc</kbd>                                      | 入力内容を破棄してキャンセルします。                           |

</details>

## 注意事項

- 同梱版以外の拡張機能は、[要求するアクセス](./extension-permissions.ja.md#さらに質問する)をすべて有効化してscopeごとに許可するまで使いません。
- インストール時にパッケージのコードは実行されず、パッケージの審査もありません。信頼できる拡張機能だけをインストールしてください。
- 拡張機能はmacOS上でのみ、サンドボックス化されたヘルパープロセス内で動作します。

<details>
<summary>補足</summary>

- Running AppsとContactsを除き、同梱拡張機能は最初から有効です。
- パッケージが新たなアクセスを要求する更新では、再度許可を求めます。
- Dupinが独自にmacOSへアクセス許可を求めることはありません。
- サードパーティー拡張機能は読み込まれるとキーワードに応答しますが、有効化するまで要求した機能を使わず、有効化後もscopeごとの許可が必要です。
- 新しいアクセスを求めない更新では以前の選択を引き継ぎます。
- パッケージマネージャー、インストールスクリプト、ビルドはありません。アクセス範囲は審査ではなく、許可した[capabilities](./extension-permissions.ja.md)で決まります。
- macOSへのアクセス要求は**Request Access**を選ぶか、無効状態で配布された同梱拡張機能を有効にしたときだけ行われます。
- 組み込みコマンド、Web検索、同梱拡張機能が使用中のキーワードは割り当てられません。

</details>

## 設定

### 有効化

設定 → Extensionsで**Extensions folder**を有効にするか、`config.toml`に次を設定します。

```toml
extensions = true # config.toml と同じ場所の extensions フォルダーから実行
```

| キー         | 既定値  | 意味                                                             |
| ------------ | ------- | ---------------------------------------------------------------- |
| `extensions` | `false` | `config.toml`の隣にある`extensions/`内のフォルダーを実行します。 |

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/extensions-dark.png" />
<img alt="設定 → Extensions。Extensions folderのスイッチと、拡張機能の読み込み元フォルダーを表示しています。" src="../images/settings/extensions-light.png" width="760" />
</picture>

<details>
<summary>フォルダー、再読み込み、設定の保存先</summary>

`extensions`は`config.toml`の隣にある`extensions/`内のサードパーティーフォルダーを実行し、それぞれのキーワードに応答します。その後Dupinは`$XDG_CONFIG_HOME/dupin/extensions/`（または`~/.config/dupin/extensions/`）を読み込みます。各フォルダーに1つの拡張機能を置きます。同梱拡張機能はこの設定にかかわらず実行されます。

Dupinの実行中にフォルダーやJavaScriptファイルを追加、編集、削除すると変更が反映されます。設定 → Extensionsには読み込み済み拡張機能、キーワード、個別スイッチと、スキップしたフォルダーおよび理由が表示されます。フォルダーから読み込んだ拡張機能は読み込み後にキーワードへ応答しますが、有効化するまで要求機能は使いません。無効にすると応答を停止します。選択内容は[暗号化ストレージ](./storage.ja.md#組み込み名前空間)の`extension-grants`名前空間に保存されます。

</details>

### Nixで宣言する

[Home Managerモジュール](../configuration.ja.md#nix)でパッケージと許可scopeを宣言することもできます。

```nix
programs.dupin.extensions = [
  { src = pkgs.fetchFromGitHub { /* … */ }; grants = [ "http:https://api.example.com" ]; }
];
```

| オプション | 既定値               | 意味                                                                                              |
| ---------- | -------------------- | ------------------------------------------------------------------------------------------------- |
| `src`      | 必須                 | パッケージ。extensionsフォルダーに読み取り専用でリンクします。                                    |
| `name`     | `package.json`の名前 | フォルダー名。Nixの評価時にパッケージを読み込まないよう指定できます。                             |
| `grants`   | `[]`                 | この`src`に事前許可するscope。filesまたはexecには`bindings`でパスも必要です。                     |
| `bindings` | `{}`                 | 許可したfilesまたはexec scopeが参照する絶対パス。対象ファイル／フォルダー、またはプログラムです。 |
| `deny`     | `[]`                 | Dupinからも許可できないscope。                                                                    |
| `enable`   | `true`               | `false`にするとDupinでの選択にかかわらず無効にします。                                            |

<details>
<summary>設定全体の例とオプション</summary>

```nix
programs.dupin = {
  enable = true;
  settings.extensions = true;
  extensions = [
    {
      src = pkgs.fetchFromGitHub {
        owner = "someone";
        repo = "dupin-word-count";
        rev = "0123456789abcdef0123456789abcdef01234567";
        hash = "sha256-…";
      };
      grants = [ "http:https://api.example.com" "files:notes" ];
      bindings."files:notes" = "/Users/me/Notes";
      deny = [ "clipboard:read" ];
    }
  ];
};
```

| オプション | 既定値               | 意味                                                                                        |
| ---------- | -------------------- | ------------------------------------------------------------------------------------------- |
| `src`      | 必須                 | パッケージをextensionsフォルダーに読み取り専用でリンクします。                              |
| `name`     | `package.json`の名前 | フォルダー名。Nix評価時にパッケージを読ませないため指定できます。                           |
| `grants`   | `[]`                 | この`src`だけに事前許可するscope。filesまたはexecには`bindings`でパスも必要です。           |
| `bindings` | `{}`                 | 許可したfilesまたはexec scopeが使う絶対パス。ファイル／フォルダーまたは実行プログラムです。 |
| `deny`     | `[]`                 | Dupinからも許可できないscope。                                                              |
| `enable`   | `true`               | `false`にするとDupinでの選択に関係なく無効になります。                                      |

Nixで固定されるパッケージは[インストール済み拡張機能一覧](./extension-distribution.ja.md#インストール済み拡張機能一覧)に含まれません。`dupin ext update`と`remove`も変更せず、Home Managerに管理を任せます。

</details>

<details>
<summary>許可ファイル</summary>

許可は`config.toml`の隣に`extension-grants.toml`として保存され、ブローカーの読み取り専用ベースになります。

```toml
version = 1

[packages.word-count]
revision = "blake3:…"
enabled = true
grant = ["http:https://api.example.com", "files:notes"]
deny = ["clipboard:read"]
bindings = { "files:notes" = "/Users/me/Notes" }
```

許可は指定した`revision`だけに適用されます。`dupin ext revision DIR`で表示でき、Home Managerは設定のビルド時に`src`のrevisionを設定します。`src`を変えたら新しいrevisionが必要です。編集したコピーには適用されません。パッケージはフォルダー名ではなく`package.json`の`name`で識別され、同名が2つあるとビルドに失敗します。

</details>

<details>
<summary>宣言した許可とDupinでの選択の組み合わせ</summary>

Dupinの`extension-grants`名前空間に保存した選択は、宣言済み許可を取り消すことはできますが、範囲は広げられません。拒否済みscopeは許可できません。ベースファイルを変更すると、拒否、`enable = false`、許可の取り消しはすぐ適用されます。新しい許可はDupin再起動後に適用されます。macOSの許可は**Request Access**を選んだときだけ要求されます。

</details>

<details>
<summary>許可ファイルのエラー</summary>

`grants`、`deny`、`bindings`にはブローカーが認識できるscopeを指定してください。読めない項目が`extension-grants.toml`にあれば、そのパッケージの項目だけ保留し、全scopeを拒否して無効化します。設定 → Extensionsに理由を表示し、他の項目は適用を続けます。項目を直すと問題が解消し、Dupin再起動後に再度有効化できます。

ファイル自体を読み込めない、または解析できない場合は、設定画面にファイル名とエラーを表示します。修正するまで、同ファイルの許可も同梱拡張機能の許可も使われず、Dupinで許可した内容だけが適用されます。拡張機能は読み込まれ、許可不要の機能には応答します。ファイルを直すと同梱版の許可は即時復元されますが、ファイル内の許可はDupin再起動後に適用されます。ファイルがなければ何も宣言されていない扱いです。

</details>

#### Nixで同梱拡張機能を設定する

`bundledExtensions`で、[同梱拡張機能](#同梱拡張機能)を`package.json`の名前ごとに有効化したり、無効化したり、scopeを拒否したりできます。

```nix
programs.dupin.bundledExtensions = {
  running-apps.enable = true;
  calendar.deny = [ "calendar" ];
};
```

<details>
<summary>オプション、設定形式、検証</summary>

```nix
programs.dupin.bundledExtensions = {
  running-apps.enable = true;
  calendar.deny = [ "calendar" ];
  clipboard-history.enable = false;
};
```

| オプション | 既定値 | 意味                                                                                                                                                                             |
| ---------- | ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `enable`   | `null` | スイッチをDupinに任せます。`true`はRunning AppsとContactsを含めて有効化しますが、設定画面から無効にできます。`false`は無効を保ち、対応する組み込みコマンドは利用不可になります。 |
| `deny`     | `[]`   | `calendar`、`clipboard:watch`、`contacts:read`、`apps:control`など、同梱時に許可済みでも使わせないscopeです。                                                                    |

同梱パッケージは配布された署名済みコピーだけを実行するためrevisionは不要です。同じ`extension-grants.toml`の`bundled:<name>`に設定します。

```toml
[packages."bundled:running-apps"]
enabled = true

[packages."bundled:calendar"]
deny = ["calendar"]
```

Dupinは同梱パッケージが宣言するscopeを事前許可します。同梱パッケージはパス指定を要するfilesやprogramを宣言しません。指定した`package`名が同梱されていない場合や、未宣言scopeを拒否した場合は評価エラーとなり、同梱パッケージ名または宣言scopeを示します。組み込みコマンドの登録には`calendar.enabled`などの設定も必要です。extensionsフォルダーの変更済みコピーは独立したパッケージで、この設定は適用されません。

</details>

## 同梱拡張機能

一部の拡張機能はDupinに同梱され、extensionsフォルダー設定の有効・無効にかかわらず実行されます。各拡張機能には設定画面のスイッチがあります。

| 拡張機能                             | キーワード | 内容                                                                                                         |
| ------------------------------------ | ---------- | ------------------------------------------------------------------------------------------------------------ |
| **Dupin**                            | `help`     | Dupinのドキュメント、Issue、ソース、Webサイトを検索します。                                                  |
| [Emoji & Symbols](./emoji.ja.md)     | `emoji`    | 英語または日本語名で絵文字や記号を選びます。                                                                 |
| [Contacts](./contacts.ja.md)         | `contact`  | 連絡先を検索し、書き込み、通話、FaceTimeを行います。初期状態では無効です。                                   |
| [Running Apps](./running-apps.ja.md) | `quit`     | 実行中アプリを隠す、終了する、強制終了するほか、アプリの行にこれらの操作を追加します。初期状態では無効です。 |

<details>
<summary>パッケージとしての組み込み機能</summary>

[Calculator](./calculator.ja.md)、[Calendar検索](./calendar.ja.md)、[Clipboard history](./clipboard.ja.md)、[Dictionary](./dictionary.ja.md)、[Snippets](./snippets.ja.md)も同梱拡張機能です。固有の設定とキーワードを持ち、設定 → Extensionsでは組み込みコマンドとして表示されます。パッケージの`keyword`は組み込み機能が標準で応答するキーワードで、コピー側の`keyword`は無視されます。**Dupin**（`help`）はキーワードの後の単語を受け取ります。Web Searchはメイン検索で使えるWeb検索を別名で一覧表示します。変更するには[extensionsフォルダーへコピー](#組み込み機能の置き換え)します。

Calculatorはメイン検索に応答するため、キーワードを宣言しません。入力に数字が含まれ、パッケージが`query`を保持している場合だけ入力を受け取ります。組み込み機能の設定行はパッケージの[preferences](./extension-manifest.ja.md#設定項目)として渡されます。機能を監視するパッケージは、機能が有効な間だけ監視します。Snippetsなど`config.toml`を読む機能の設定もpreferencesに含まれますが、受け取るのは同梱コピーだけです。コピーを変更するとサードパーティー扱いになり、設定は渡されません。

</details>

<details>
<summary>配置場所</summary>

| 場所                     | 内容                                                                                                                                                                                                                                     |
| ------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Dupin.app`              | `Contents/Resources/extensions/<name>/`。読み取り専用で、アプリのコード署名内にあります。                                                                                                                                                |
| ソースツリーからのビルド | リポジトリの[`extensions/`](../../extensions)。`cargo run`やヘッドレス描画でパッケージなしに読み込みます。                                                                                                                               |
| リポジトリ               | Dupinがそのまま実行するTypeScript、または`// @ts-check`付きJavaScriptです。型は[`sdk/dupin.d.ts`](../../sdk/dupin.d.ts)で確認できます。CIの`checks.extensions-typecheck`は`extensions/tsconfig.json`に対して`tsc --noEmit`を実行します。 |

各ビルドは同梱パッケージフォルダーの全ファイルのハッシュを記録し、内容が一致する場合だけ読み込みます。追加ファイルや変更ファイルのあるフォルダーは無効になり、スキップ一覧に表示されます。ソースツリーからビルドした場合は、ビルド時のリポジトリ`extensions/`の状態を記録するため、編集後は再ビルドしてください。

</details>

<details>
<summary>許可とキーワード</summary>

Running AppsとContactsを除く同梱拡張機能は、設定 → Extensionsで無効にするまで有効です。この2つは画面または[Nix](#nixで宣言する)で有効にするまで無効で、何にも応答しません。Dupinは`name`と`package.json`および各モジュールのハッシュで同梱版を識別します。配布時と同じファイルの間は[capability broker](../capability-broker.ja.md)が宣言scopeを事前許可し、macOS自身のアクセス許可は初回使用時に要求されます（[アクセス許可](./permissions.ja.md#拡張機能)）。ブローカーは許可とスイッチを`bundled:<name>`に保存し、extensionsフォルダーのパッケージと分けます。

ユーザー拡張機能は組み込みコマンドと同様、同梱拡張機能のキーワードを使えません。`dupin ext install`は拒否します。すでにフォルダーにある場合は設定でスキップ対象となり、応答しないことが示されます。extensionsフォルダーの拡張機能は同梱版の読み込み後に読み込まれるため、起動中に一時的にキーワードを占有することもありません。

`dupin ext install`は同梱拡張機能と同じ名前のパッケージを拒否します。後から同名が同梱された場合、以前のパッケージは無効のまま理由付きで設定に表示されます。`dupin ext remove`で削除してください。

</details>

### 組み込み機能の置き換え

`dupin ext eject NAME`は同梱拡張機能を`extensions/NAME`にコピーします。extensionsフォルダーが有効なら、そのコピーが同梱版に代わって応答します。

```sh
dupin ext eject dupin
```

| コピーの状態    | 適用される設定                                 |
| --------------- | ---------------------------------------------- |
| 未変更          | 同梱版の許可とスイッチ。                       |
| 1バイトでも変更 | 独自の許可とスイッチ。有効化するまで無効です。 |
| 削除            | 同梱版が元の許可とスイッチで復帰します。       |

<details>
<summary>ejectとコピーの動作</summary>

`dupin ext eject NAME`は編集可能なファイル一式を同梱パッケージ`NAME`からコピーします。フォルダーがすでにある場合は拒否します。フォルダー内に同梱版と同じ`name`を持つパッケージがあると、キーワード、メイン検索、または組み込みコマンドのキーワードで代わりに応答します。組み込みコマンドに応答するものを含め、すべての同梱拡張機能に同じ規則が適用されます。

| コピーの状態    | 動作                                                                                                                                 |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| 未変更          | 同梱版の許可とスイッチを使用し、設定画面には未変更コピーと表示されます。                                                             |
| 1バイトでも変更 | extensionsフォルダーの通常パッケージとして扱います。応答はしますが、有効化するまで宣言機能は使えず、capabilityごとに許可が必要です。 |
| 削除            | 同梱版が、削除前の許可とスイッチで復帰します。extensionsフォルダーを無効にした場合も同じです。                                       |

初期状態からやり直すには再度ejectします。以前の変更済みコピーの許可、有効状態、保存データはリセットされます。

</details>

<details>
<summary>変更したコピーの規則</summary>

- `package.json`またはモジュールが1バイトでも異なると、同梱版の許可、同意、選択は適用されず、同名の独自パッケージとして扱われます。有効化するまで宣言機能は使えず、capabilityごとに許可が必要です。同じパッケージを再編集した場合は、スイッチと宣言範囲を広げない許可を引き継ぎます。設定画面では同梱版の置き換えと表示されます。
  +- **ejectすると初期化されます。** `dupin ext eject`は、以前の変更済みコピーの許可、有効状態、保存データをリセットします。リセットできない場合はコピーを削除して理由を表示します。
  +- **削除だけでは初期化されません。** ejectせずに変更済みフォルダーを手動で戻すと、以前のコピーの編集として扱います。有効状態、宣言範囲を超えない許可、保存データを引き継ぎます。初期化には再度ejectするか、設定で無効にして許可を取り消します。

</details>

<details>
<summary>組み込みコマンドのコピー</summary>

組み込みコマンドは固有の設定とキーワードを保持します。コピーはコマンド設定が有効で、その設定のキーワードを使った場合だけ応答します。`package.json`の`keyword`は無視されます。コマンド設定がコマンドを登録し、設定画面のパッケージスイッチがパッケージ実行を許可するため、両方を有効にする必要があります。パッケージを無効にするとコマンドは利用不可と表示され、コピーを無効にしても同梱版は復帰しません。

設定 → Extensionsには組み込みコマンドを含む同梱拡張機能すべてが表示され、提供元（同梱、未変更コピー、置き換え用の変更済みコピー）、スイッチ、許可を確認・変更できます。組み込みコマンドの行には、キーワードではなくそのコマンドに応答することが示されます。

`dupin`クレートの`extensions::overrides`テストは各パッケージについて、eject、応答、編集、許可、コピーとextensionsフォルダーの無効化、削除、変更済みコピーの手動復元、以前の設定をリセットできない場合とできる場合を検証します。追加パッケージに専用ケースがない場合も失敗します。

</details>

## 拡張機能の例

リポジトリの[`examples/extensions`](../../examples/extensions)にはDupinに同梱されないパッケージがあります。いずれもインストールまたはコピーして使える拡張機能です。CIは`dupin ext test`でフィクスチャを再生し、SDK変更による不具合を検出します。

| 拡張機能                                       | キーワード | 内容                                                   |
| ---------------------------------------------- | ---------- | ------------------------------------------------------ |
| [Processes](./processes.ja.md)                 | `proc`     | 実行中プロセスを一覧表示し、終了します。               |
| [Ports](./ports.ja.md)                         | `port`     | 待ち受けポートと使用元を一覧表示します。               |
| [Repositories](./repo.ja.md)                   | `repo`     | Gitリポジトリをエディターまたはターミナルで開きます。  |
| [Window Management](./window-management.ja.md) | `window`   | フォーカス中のウィンドウを移動・サイズ変更します。     |
| [Audio](../../examples/extensions/audio/)      | `audio`    | 音声の入出力先を選び、音量を設定します。               |
| Reminders                                      | `rem`      | 未完了リマインダーを一覧表示し、完了にします。         |
| Notes                                          | `note`     | リストでノートを管理し、フォームから追加・編集します。 |
| Word Count                                     | `wc`       | キーワードの後に入力した単語数を数えます。             |

リポジトリをcloneしてサンプルをインストールし、設定 → Extensionsでextensionsフォルダーとパッケージを有効にします。

```sh
git clone https://github.com/dupinapp/dupin
dupin ext install ./dupin/examples/extensions/proc
```

サンプルも通常のパッケージと同じく、最初から許可はありません。各scopeを許可してください。`dupin ext update proc`でフォルダーを再コピーします。

<details>
<summary>Processes、Ports、Repositories、Window Managementは以前同梱されていました</summary>

AlfredやRaycastから移行した人が初期設定で使うと期待し、単発で使われ、インストールでは得られない価値がある場合にだけDupinはパッケージを同梱します（[同梱の基準](../design/extension-platform.ja.md#同梱拡張機能としての組み込み機能)）。この4つは監視するプロセス、ポート、リポジトリを一覧表示するか、実行中プログラムやフォルダーの読み取りを必要とするため、サンプルへ移動しました。

以前有効にしていた場合でも、旧スイッチと許可は通知なしに無視されます。`bundled:<name>`に保存されていた設定ですが、該当名のパッケージはもうありません。再利用するにはサンプルをインストールし、改めて有効化してscopeを許可してください。`programs.dupin.bundledExtensions`ではこれらの名前を指定できなくなりました。Repositories専用だった`grants`と`bindings`も使えません。サンプルは`programs.dupin.extensions`で宣言してください。

</details>

## インストールと更新

`dupin ext install`はGitHub、Git URL、またはフォルダーからパッケージを取得してextensionsフォルダーへ配置します。extensionsフォルダーが[有効](#有効化)な場合に実行されます。

```sh
dupin ext install github:someone/dupin-word-count   # 最新のバージョンタグ
```

| コマンド                   | 内容                                                                       |
| -------------------------- | -------------------------------------------------------------------------- |
| `dupin ext search [QUERY]` | `dupin-extension`トピック付きのGitHubリポジトリを一覧表示します。          |
| `dupin ext list`           | インストール済みパッケージ、状態、許可scopeを表示します。                  |
| `dupin ext update [NAME]`  | 指定したパッケージまたはすべてを最新バージョンへ更新します。               |
| `dupin ext remove NAME`    | パッケージ、許可、保存データを削除します。                                 |
| `dupin ext sync`           | ロック済みcommitから、欠落または変更済みパッケージを再インストールします。 |

[拡張機能の配布](./extension-distribution.ja.md)には、取得元とrefの解決方法、インストール時の検査、[インストール済み拡張機能一覧](./extension-distribution.ja.md#インストール済み拡張機能一覧)の説明があります。

<details>
<summary>取得元と各コマンドの詳細</summary>

パッケージ名は`package.json`の`name`です。

```sh
dupin ext install github:someone/dupin-word-count          # 最新のバージョンタグ
dupin ext install github:someone/dupin-word-count@v1.2.0   # タグまたはブランチ
dupin ext install github:someone/dupin-word-count@0123456789abcdef0123456789abcdef01234567
dupin ext install https://git.example.com/me/notes.git@main # https://、ssh://、file:// URLまたはuser@host:path
dupin ext install ./word-count                              # 現時点のフォルダーをコピー
```

| コマンド                   | 内容                                                                                                                                       |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `dupin ext search [QUERY]` | `dupin-extension`トピック付きGitHubリポジトリを一覧表示します。[パッケージ検索](./extension-distribution.ja.md#パッケージを探す)を参照。   |
| `dupin ext list`           | 取得元、commit、状態（インストール済み、欠落、変更済み）、インストール済みrevisionに許可されたscopeを表示します。                          |
| `dupin ext update [NAME]`  | 指定または全パッケージを最新タグ（または既定ブランチ）へ更新するか、フォルダーを再コピーし、追加・削除されるcapability scopeを表示します。 |
| `dupin ext remove NAME`    | フォルダーと登録情報、許可、保存データを削除します。                                                                                       |
| `dupin ext sync`           | 欠落または変更済みパッケージをロック済みcommitから再インストールし、内容ハッシュも確認します。                                             |

各コマンドに`--json`を指定できます。

</details>

## JavaScript拡張機能

`~/.config/dupin/extensions/`内のフォルダーに次の2ファイルを置くと、拡張機能になります。

```json
{
	"name": "word-count",
	"version": "0.1.0",
	"dupin": { "title": "Word Count", "keyword": "wc" }
}
```

```js
export function search(query) {
	const input = query.trim();
	if (!input) return [];
	const count = input.split(/\s+/u).length;
	return [{ title: `${count} words`, text: String(count) }];
}
```

`wc two words`と入力すると**2 words**と表示されます。Enterで`2`をコピーします。自作するには`dupin ext new word-count --ts`を実行し、編集中の変更を反映し続けるには`dupin ext dev word-count`を使います。[npmパッケージ](./extension-distribution.ja.md#バンドルの作成)を使う場合は`--bundle`で作成し、`dupin ext dev`の前に`word-count`内で`bun install`を実行してください。

参考：[マニフェスト](./extension-manifest.ja.md)、[API](./extension-api.ja.md)、[capabilities](./extension-permissions.ja.md)、[開発とテスト](./extension-testing.ja.md)、[配布](./extension-distribution.ja.md)。

<details>
<summary>フォルダーとコマンド</summary>

```text
~/.config/dupin/extensions/word-count/
├── package.json
└── main.js
```

`package.json`にはマニフェスト、`main.js`にはモジュールを置きます。[`examples/extensions/word-count-js`](../../examples/extensions/word-count-js)に同じ2ファイルがあります。

```sh
dupin ext new word-count --ts   # package.json、src/main.ts、dupin.d.ts、フィクスチャを作成
dupin ext dev word-count        # 編集中 extensions/word-count を更新
dupin ext run word-count --query 'two words'
```

リファレンスでは、マニフェストのアイコン、preferences、モジュール、ビルド不要のTypeScript、APIのカタログ、詳細、画像、制限、HTTP、ファイル、プログラム、ストレージ、クリップボード、カレンダー、連絡先、ウィンドウなどのcapabilities、`dupin ext check`、`run`、`test`、`render`、バンドルのビルド、公開、インストール時の解決と検査、インストール済み一覧を説明しています。

</details>

## テストと描画

`dupin ext test`はパッケージの`fixtures/`内のフィクスチャを再生し、このMac上のサービスではなくフィクスチャの応答で期待値と照合します。`dupin ext render`はフィクスチャが作るパネルをPNGに描画します。

```sh
dupin ext test greeter
dupin ext render greeter greeter/fixtures/search.json search.png
```

[拡張機能の開発とテスト](./extension-testing.ja.md#テストと描画)ではコマンド、[フィクスチャ形式](./extension-testing.ja.md#フィクスチャ)、エージェント向けの[MCPツール](./mcp.ja.md#拡張機能ツール)を説明しています。
