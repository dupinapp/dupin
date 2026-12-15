# キーワード

メイン検索の先頭にキーワードを入力してSpaceを押すと、コマンド専用の検索に切り替わります。

## 開き方

キーワードを入力して<kbd>Space</kbd>を押すか、`?`だけを入力すると一覧を表示します。

| キーワード                 | 開くもの                                                  |
| -------------------------- | --------------------------------------------------------- |
| `cal`                      | [Calendar](./calendar.ja.md)                              |
| `define`、`d`              | [Dictionary](./dictionary.ja.md)                          |
| `in`                       | [ファイルの内容](./files.ja.md)                           |
| `clip`                     | [クリップボード履歴](./clipboard.ja.md)                   |
| `snip`                     | [スニペット](./snippets.ja.md)                            |
| `emoji`                    | [絵文字と記号](./emoji.ja.md)                             |
| `snap`                     | [スナップショット](./snapshots.ja.md)                     |
| `help`                     | Dupinのリンク一覧                                         |
| 拡張機能のキーワード       | その[拡張機能](./extensions.ja.md)                        |
| `g`、`gh`などWeb検索の別名 | 続けて入力した検索語を使う[Web検索](./web-searches.ja.md) |
| 空の検索で<kbd>Space</kbd> | [ファイル検索](./files.ja.md)                             |

## 表示内容

- 入力中の文字がキーワードまたはその一部なら、対応するコマンドの行を表示します。末尾にキーワードと`␣`（Space）のタグを付けます（例：**Calendar** `cal ␣`）。
- [ショートカット](#shortcuts)があるコマンドは、キーワードの後ろにタグとして表示します（例：**Clipboard** `clip ␣` `⇧⌘V`）。
- Web検索など、入力したキーワードや別名が直接開く行にもタグを付けます。
- `?`を入力すると、すべてのコマンド、Web検索、ファイル検索をキーワードや別名とともに一覧表示します。それぞれにコマンドのアイコンが付き、コマンドに入った後もチップに表示します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/keywords/typing-dark.png" />
<img alt="caを入力したパネル。最初にCalendarアプリ、その次にcal ␣タグ付きのCalendar検索コマンド、続いてCalculator、Contactsなどが表示されています。" src="../images/keywords/typing-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/keywords/list-dark.png" />
<img alt="?を入力したパネル。Calendar (cal)、Clipboard History (clip、ショートカット⇧⌘V)、Dictionary (d、define)、Dupin (help)、Emoji &amp; Symbols (emoji)、File Contents (in)、Files (Space)、Web検索などのコマンドがキーワードのタグとともに並んでいます。" src="../images/keywords/list-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/keywords/clip-dark.webp" />
<img alt="caを入力するとcalタグ付きのCalendar検索コマンドが表示されます。↓で選んでTabを押すとCalendar検索に入ります。" src="../images/keywords/clip-light.webp" width="680" />
</picture>

## 操作

| キー／操作                                     | 内容                                                                                               |
| ---------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| キーワードを入力して<kbd>Space</kbd>           | コマンドを開きます                                                                                 |
| キーワードの行で<kbd>↩</kbd>または<kbd>⇥</kbd> | キーワードとSpaceを入力したときと同じように開きます。Web検索の場合は、別名と空白を検索欄に残します |
| `?`を入力して行を選ぶ                          | 選択したコマンドを開きます                                                                         |

その他のキー操作は[キー操作](../usage.ja.md#キー操作)を参照してください。

## 注意点

- Spaceで入力するキーワードは大文字と小文字を区別します。行の検索では区別せず、<kbd>↩</kbd>または<kbd>⇥</kbd>を押すと設定どおりのキーワードを入力します。
- 検索欄が空のときの表示は変わりません。
- スニペットが1つもない場合、候補にも一覧にも表示しません。ただし、最初のスニペットを追加するために`snip`で開くことはできます（[スニペット](./snippets.ja.md#追加と編集)）。

<details>
<summary>キーワード行の順位</summary>

短い検索語でも、最適な検索結果がキーワード行に押し下げられることはありません。

- `cal`や`define`のように3文字以上のキーワードが完全一致すると、結果の先頭に表示します。
- `d`や`in`など短いキーワードは、ほかのコマンドのキーワードがその文字で始まらない場合に限り、完全一致で先頭に表示します。`gh`も`g`で始まるため、`g`は該当しません。
- `ca`や`e`などキーワードの先頭部分が一致する場合は、最初の検索結果の後に表示します。最大3コマンドで、完全一致、短いキーワードの順です。
- Web検索は別名自体が検索結果を先に表示するため、キーワード行を追加しません。

行のアイコンには、同梱拡張機能またはパッケージ独自の[`dupin.icon`](./extension-manifest.ja.md#アイコン)を使います。

</details>

## 設定

### 別名

`config.toml`の`[aliases]`では、メイン検索で入力する短縮語と転送先を対応付けます。

```toml
[aliases]
c = "calendar" # c、Spaceの順に入力するとcalと同様にCalendar検索を開きます
lookup = "dictionary"
wc = "word-count" # パッケージ名で指定する拡張機能
ff = "app:org.mozilla.firefox" # ffを入力するとFirefoxを最初に表示します
goo = "web:g" # goo rustで、g rustと同様にGoogleを検索します
dl = "file:~/Downloads" # dlを入力するとDownloadsフォルダーを最初に表示します
```

| 転送先            | 開くもの                                                                                                                                                                             |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| コマンド名        | `files`、`contents`、`calendar`、`clipboard`、`dictionary`、`snippets`、`snapshots`、または拡張機能のパッケージ名。別名とSpaceを入力すると、キーワードと同じようにコマンドを開きます |
| `app:<bundle id>` | `app:com.apple.Safari`のようなインストール済みアプリ。別名を入力すると最初の検索結果に表示し、↩で開きます                                                                            |
| `web:<keyword>`   | キーワードで指定する[Web検索](./web-searches.ja.md)。別名の後に検索語を入力でき、検索キーワードと並べて表示します                                                                    |
| `file:<path>`     | 絶対パスまたは`~/`から始まるファイルやフォルダー。別名を入力すると最初の検索結果に表示し、↩で開きます                                                                                |

`dictionary_keywords`と`snippet_keywords`は、同じコマンドに別名を追加しても従来どおり使えます。Home Managerでは`programs.dupin.settings.aliases`に別名を設定します。

<details>
<summary>別名のルール</summary>

別名はASCIIの英字、数字、アンダースコア、ハイフンを1～32文字使えます。`config.toml`には最大64個登録できます。別名または転送先の形式が正しくないと、問題のある項目を示して`config.toml`を無効にし、再読み込み後も直前の設定を維持します。

形式が正しくても転送先が見つからない別名は、通知を出して除外します。設定 → キーワードに理由が表示されます。たとえば、キーワードがすでに使われている、コマンド機能が無効、拡張機能が未導入または無効、該当するWeb検索がない、アプリやファイルが存在しない場合です。

</details>

### ショートカット

グローバルショートカットを使うと、どのアプリからでもキーワードの転送先を開けます。コマンドやWeb検索なら、その状態でパネルを開き、もう一度押すと閉じます。アプリやファイルなら開きます。[設定 → キーワード](#settings)で記録するか、[ホットキー](./hotkeys.ja.md#設定)の説明に従って、別名の転送先と同じ形式の`target = "dupin"`割り当てを書きます。

```toml
[bindings."cmd+shift+v"]
target = "dupin"
command = "clipboard"

[bindings."alt+cmd+y"]
target = "dupin"
command = "web:yt"
```

同じ`command`で`system/sleep`や`running-apps/com.apple.Safari`などの行も指定できます。ショートカットを押すと、パネルを表示せずに実行します（[ホットキー › 行](./hotkeys.ja.md#行)）。

### キーワードの割り当て順

各キーワードは、コマンド、Web検索、アプリ、ファイルのいずれか1つを開きます。Dupinは次の順に登録します。すでに使用中のキーワードは、修正すべき設定を示す通知を出してスキップします。

1. 組み込みコマンド：`in`。Calendar検索とクリップボード履歴が有効な間は`cal`と`clip`も使います。
2. `config.toml`の`dictionary_keywords`と`snippet_keywords`。
3. スナップショット用の`snap`。
4. `web_searches`で設定したWeb検索の別名、または既定の`g`、`gh`、`maps`、`yt`。
5. `[aliases]`の[別名](#aliases)。
6. 拡張機能のキーワード。同梱拡張機能を先に登録し、続けて拡張機能フォルダーの順に登録します。

そのため、別名が組み込み機能、`dictionary_keywords`、`snippet_keywords`、Web検索のキーワードを奪うことはありません。また、拡張機能のキーワードが別名を奪うこともありません。すでにこれらのいずれかが使っているキーワードを登録したパッケージは、`dupin ext install`で拒否します。

## 設定画面

設定 → キーワードでは、キーワードが開くすべてのコマンド、Web検索、アプリ、ファイルを一覧表示します。別名は控えめに表示し、各拡張機能のキーワードとシステム操作も表示します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/keywords-dark.png" />
<img alt="設定 → キーワード。各コマンドとWeb検索のキーワード、コマンドごとのショートカット記録欄（Clipboardは⇧⌘V）、別名の欄、Dictionaryとスニペットのキーワード欄が表示されています。" src="../images/settings/keywords-light.png" width="760" />
</picture>

| キー／操作                                                 | 内容                                                              |
| ---------------------------------------------------------- | ----------------------------------------------------------------- |
| 行のショートカットまたは**Record**をクリックしてキーを押す | `[bindings]`に保存します                                          |
| 記録中に<kbd>⌫</kbd>、または横の**×**                      | ショートカットを削除します                                        |
| 記録中に<kbd>Esc</kbd>                                     | キャンセルします                                                  |
| 別名の横にある**Remove**                                   | 別名を削除します                                                  |
| 別名の下にある入力欄                                       | 別名を追加します                                                  |
| 最後のカード                                               | `dictionary_keywords`と`snippet_keywords`を空白区切りで編集します |

<details>
<summary>ロックされたショートカットと拒否されるショートカット</summary>

- 各コマンド、Web検索、別名を付けたアプリやファイルには、キーワードの下にショートカット記録欄があります。システム操作の記録欄は、その下のカードにあります。
- パネル、選択用ホットキー、ほかの割り当て、またはmacOSがすでに使っている組み合わせは、使用中の設定を示して拒否します。
- Home Managerが作成したものなど、読み取り専用の`config.toml`に`bindings`が設定されている場合、記録欄をロックして理由を表示します。それ以外のキーが読み取り専用でも、ショートカットはDupin独自の設定に保存します。[設定](../configuration.ja.md)を参照してください。
- 各別名には転送先が表示されます。別名を除外した場合は、その理由も表示します。
- Home Managerが作成したものなど、読み取り専用の`config.toml`に設定した値はロック状態で表示します。

</details>
