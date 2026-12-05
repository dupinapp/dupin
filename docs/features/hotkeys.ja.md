# ホットキー

グローバルショートカットを使うと、どのアプリからでもパネルを開いたり、DupinのコマンドやWeb検索を開いたり、システム操作や拡張機能のコマンドを実行したりできます。アプリの起動や、シェルコマンド／スクリプトの実行にも使えます。

## 開き方

どのアプリからでもキーの組み合わせを押します。既定では <kbd>⌘Space</kbd> でパネルを開きます。別のキーは [`bindings`](#configuration) または設定 → キーワードで指定できます。

## 表示内容

- DupinのコマンドやWeb検索に割り当てたショートカットを押すと、パネルがその検索に切り替わります。たとえば、前に何を表示していたかにかかわらず、<kbd>⇧⌘V</kbd>でクリップボード履歴を開きます。
- Dupinの行に割り当てた場合（**Sleep**や、Running Apps の特定アプリに対する**Quit**など）、行を選んだときと同じ処理を実行するため、通常は何も表示しません。行からのお知らせ、確認、選択画面が必要な場合にだけパネルが表示されます。
- `?`を入力したときや検索中は、コマンドの行にキーワードとショートカットが表示されます。
- 設定 → 一般に、設定済みのショートカットが一覧表示されます。

## できること

| キー／操作 | 内容 |
| --- | --- |
| パネルのホットキー（<kbd>⌘Space</kbd>） | パネルを表示／非表示にします |
| コマンドに割り当てた`dupin` | 指定したコマンドでパネルを開き、必要なら検索語も入力します。同じコマンドを表示中にもう一度押すと閉じます |
| Web検索に割り当てた`dupin` | Web検索のキーワードと検索語を入力した状態でメイン検索を開きます。もう一度押すと閉じます |
| 行に割り当てた`dupin` | <kbd>↩</kbd>を押したときと同じように、行をすぐ実行します |
| アプリやファイルに割り当てた`dupin` | 別名の行で<kbd>↩</kbd>を押したときと同じように開きます |
| `app`への割り当て | アプリを起動するか前面に表示します。`hide_if_frontmost = true`なら、すでに前面の場合は隠します |
| `command`への割り当て | CLIなどのシェルコマンドをバックグラウンドで実行します |
| `script`への割り当て | 引数を指定して[スクリプトコマンド](./scripts.md#hotkeys)を実行します |

その他のキー操作は[キー操作](../usage.md#keys)を参照してください。

## 注意点

- macOSではキーの組み合わせを受け取れるアプリは1つだけです。先にほかのアプリで[ホットキーを解放](#freeing-the-hotkey)してください。既定の⌘SpaceはSpotlightが使っています。
- 各ショートカットは、パネルや選択用のショートカット、ほかの割り当てと重複できません。競合、利用できないコマンド、無効なスクリプト設定は設定画面とパネルに表示します。
- 機能が無効、該当名の有効な拡張機能がない、キーワードに該当するWeb検索がない、**System Command Automation**が必要、またはビルドに含まれていないなどの理由でコマンドを使えない場合、その割り当てをスキップし、対象を示す通知を出します。ほかの設定は適用します。機能、拡張機能、設定を有効にすれば、再起動せずに使えるようになります。
- Restart、Shut Down、Log Out、Empty Trashはショートカットから直接実行しません。メイン検索にその行を表示し、通常どおり<kbd>↩</kbd>を押すと確認します。最初に確認を求める、または一覧や画面を開く拡張機能の行も同様に、行のタイトルを入力した状態でパッケージのコマンドを表示します。
- 拡張機能の行はショートカットを押した時点で検索します。パッケージがその行を提供しなくなっていれば、その時点で通知します。
- 拡張機能に許可していない範囲やAccessibilityなどのアクセスが必要な場合、そのパッケージのコマンドを開き、結果の上に許可要求を表示します。許可すると、ショートカットを押してから2分以内なら行を実行します。**Deny**を選ぶと実行しません。
- シェルコマンドは同時に最大4つまで実行できます。
- 設定の変更は自動で再読み込みします。

## 設定

```toml
hotkey = "cmd+space" # cmd、alt、ctrl、shiftなどの修飾キーを + でキーにつなぎます
```

`hotkey`を空にすると、パネルのショートカットを無効にします。ほかのショートカットは、それぞれ`[bindings."<キーの組み合わせ>"]`テーブルで追加します。

| `target` | キー | 意味 |
| --- | --- | --- |
| `"dupin"` | `command`、任意で`query` | [別名](./keywords.md#aliases)の転送先と同じ形式、または`<command>/<row>`形式の[行](#rows)。`query`はコマンドやWeb検索の検索欄に入力します |
| `"app"` | `bundle_id`、任意で`hide_if_frontmost` | macOSのBundle IDでアプリを指定します。`hide_if_frontmost`の既定値は`false`です |
| `"command"` | `command` | シェルコマンド |
| `"script"` | `script`、任意で`args` | 実行ファイル名（拡張子を含む）で[スクリプト](./scripts.md#hotkeys)を指定し、引数の配列を渡します |

```toml
[bindings."cmd+shift+v"]
target = "dupin"
command = "clipboard" # ⇧⌘Vでクリップボード履歴を開きます

[bindings."alt+cmd+d"]
target = "dupin"
command = "dictionary"
query = "serendipity" # 任意。コマンドの検索欄に入力します

[bindings."alt+cmd+s"]
target = "dupin"
command = "system/sleep" # ⌥⌘SでMacをスリープします

[bindings."ctrl+alt+q"]
target = "dupin"
command = "running-apps/com.apple.Safari" # パッケージ名とIDで拡張機能の行を指定します

[bindings."alt+cmd+y"]
target = "dupin"
command = "web:yt" # YouTube検索を開き、検索語を入力できる状態にします

[bindings."ctrl+alt+c"]
target = "app"
bundle_id = "com.apple.calculator"
hide_if_frontmost = true # 任意。既定値はfalseです

[bindings."alt+cmd+g"]
target = "command"
command = "say 'Back to work'"

[bindings."alt+cmd+t"]
target = "script"
script = "echo-message.sh"
args = ["Hello from Dupin"]
```

設定 → キーワードでは、コマンド、Web検索、別名を設定したアプリとファイル、システム操作へのDupin割り当てを記録できます（[キーワード › 設定](./keywords.md#settings)を参照）。

### 行

| `command` | 実行するもの |
| --- | --- |
| `system/<row>` | [システム操作](./system-commands.md)：`sleep`、`lock-screen`、`sleep-displays`、`toggle-dark-mode`、`restart`、`shut-down`、`log-out`、`empty-trash`、`restart-dupin`、`update-dupin` |
| `<package>/<row>` | 拡張機能の`items()`カタログがその`id`で登録する行。例：`running-apps/com.apple.Safari`はSafariを終了します。[起動中のアプリ](./running-apps.md)を参照してください |

システム操作の行名は、タイトルを小文字にし、空白をハイフンに置き換えたものです。拡張機能の行IDは、[`items()`](./extension-api.md#itemsctx)が返す`id`です。`search`だけを持つパッケージには割り当てられる行がありません。クリップボード履歴やカレンダー予定など、組み込みコマンドの行には割り当てられません。

> [!TIP]
> Dupinのコマンドでパネルを開く場合は、シェルコマンドではなく`dupin`の割り当てを使ってください。たとえば`dupin open --query 'clip '`を実行すると、押すたびにシェルとCLIを起動し、4つの実行枠の1つを使います。

<details>
<summary>Dupinへの割り当て</summary>

プロセスを起動せず、すぐにコマンドを表示します。パネルにそのコマンドが表示された状態でもう一度押すと、パネルのホットキーと同じように閉じます。

コマンド名には小文字、数字、ハイフンを使います。スラッシュ以降の行IDは1行で1～256バイト、検索語は1行で最大1024バイトです。条件を満たさないと`config.toml`は無効になります。行、アプリ、ファイルに`query`を指定すると、キーの組み合わせを示すエラーが出て設定を適用しません。

</details>

<details>
<summary>シェルコマンド</summary>

Dupinはホームディレクトリーを作業場所として、`$SHELL -lc`でコマンドをバックグラウンド実行します。`$SHELL`がない場合は`/bin/zsh`を使います。標準入力は閉じます。成功時は何も表示せず、失敗時はエラーまたは終了コードと、標準エラーの末尾最大4行を通知します。同時に実行できるコマンドは最大4つです。

コマンドは終了するか、Dupinを終了／再起動するまで動きます。自動更新によって実行中にDupinが再起動する場合があります。4枠すべてを使用中の場合は、コマンドの終了を待つか、Dupinを終了して開き直すと枠を空けられます。バックグラウンドジョブはシェル終了後も動き続けることがあり、その場合は実行枠が空きます。Dupinの終了後も標準エラーに書き込む必要があるジョブでは、出力先を変更してください。

</details>

<details>
<summary>Home Manager</summary>

`programs.dupin.settings.bindings`に割り当てを宣言します。

```nix
programs.dupin.settings.bindings."cmd+shift+v" = {
  target = "dupin";
  command = "clipboard";
};
```

`bindings`は読み取り専用の`config.toml`に設定されるため、設定 → キーワードの記録欄はロックされ、**Managed by Nix**と表示します。スクリプトが存在しない、使えない、または引数が無効な場合、その割り当てをスキップして残りを適用します。スクリプトや割り当てを修正すると自動で使えるようになります。

</details>

## ホットキーを解放する

macOSではキーの組み合わせを受け取れるアプリは1つだけなので、先にほかのアプリでDupinのホットキーを解放してください。既定の⌘Spaceを使うには、次の操作をします。

1. Spotlightのショートカットを無効にします：システム設定 → キーボード → キーボードショートカット… → Spotlight →「Spotlight検索を表示」のチェックを外します。
2. Raycast（設定 → 一般 → Raycast Hotkey）やAlfredなど、⌘Spaceを使うランチャーから同じ組み合わせを外します。

⌃SpaceはmacOSの「前の入力ソースを選択」ショートカットです（システム設定 → キーボード → キーボードショートカット… → 入力ソース）。使う前にここで解放してください。

<details>
<summary>ホットキーが使用中の場合</summary>

ホットキーを登録できない場合、Dupinは黙って失敗せず、次のように知らせます。

- 原因を標準エラーと`~/Library/Logs/Dupin/dupin.log`に書き込みます。Console.appでログを確認できます。
- 同梱アプリとして実行中なら通知を表示します。
- ほかにウィンドウがないため、パネルにメッセージを表示します。

macOSのショートカット（Spotlightなど）がそのキーを使っている場合は、どのショートカットが原因かも表示します。登録自体は成功しても、先にキーを受け取ることがあります。

RaycastやAlfredのように、排他登録を使わずにキーを確保する別アプリは検出できません。macOSは両方の登録を受け付けますが、キーを届ける先は1つだけです。そのため、上記の手順2が必要です。

</details>
