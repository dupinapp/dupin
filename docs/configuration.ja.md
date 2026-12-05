# 設定

Dupin は `~/.config/dupin/config.toml` を読み込みます。`XDG_CONFIG_HOME` が設定されている場合は `$XDG_CONFIG_HOME/dupin/config.toml` を使います。すべてのキーは省略できます。Settings（パネルで ⌘,）と `dupin config set` は変更をファイルに保存し、Dupin は実行中もファイルを再読み込みします。Settings → General → Advanced → Configuration からファイルまたはフォルダーを開けます。

```toml
display = "mouse" # "mouse"、"main"、"active" のいずれか
position = "center" # "center"、"top"、"bottom" のいずれか
rows = "auto" # "auto"、または3から16までの数
input_source = "ascii" # "ascii"、"keep"、または入力ソース識別子
up_key = "" # リストで ↑ として使うキーの組み合わせ。例："ctrl+p"。空欄なら無効
down_key = "" # リストで ↓ として使うキーの組み合わせ。例："ctrl+n"。空欄なら無効
```

| キー           | 初期値     | 値                                                                                                                                                                                        |
| -------------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `display`      | `"mouse"`  | `"mouse"`（マウスポインター）、`"main"`（メインディスプレイ）、`"active"`（フォーカス中のウィンドウ）。Settings → General → Display                                                       |
| `position`     | `"center"` | `"center"` はディスプレイ中央、`"top"` は上部寄り、`"bottom"` は下部寄りに入力欄を表示し、その上に検索結果を並べます。Settings → General → Position                                       |
| `rows`         | `"auto"`   | `"auto"` はディスプレイの空き領域に合わせます。`3` から `16` の数を指定すると、リストがスクロールする前にその行数を表示します。[行数](#rows)を参照してください。Settings → General → Rows |
| `input_source` | `"ascii"`  | `"ascii"`、`"keep"`、または `"com.apple.keylayout.ABC"` のような入力ソース識別子。[入力ソース](#input-source)を参照してください                                                           |
| `up_key`       | `""`       | リスト内で <kbd>↑</kbd> として使うキーの組み合わせです。`hotkey` と同じ形式で指定します。[上下移動キー](#up-and-down-keys)を参照してください。Settings → General → Up key                 |
| `down_key`     | `""`       | リスト内で <kbd>↓</kbd> として使うキーの組み合わせです。Settings → General → Down key                                                                                                     |

パネルを表示している間に `position` を変更した場合は、次にパネルを開いたときに反映されます。

`position = "bottom"` にすると、fzf や Telescope と同じようにパネルを配置します。入力欄は、`"top"` の場合にディスプレイ上端から離れる距離と同じだけ下端から離れた位置に表示され、検索結果は入力欄から上向きに並びます。一致度の高い項目が入力欄の隣に表示されます。検索結果が変わってもパネルの下端は動きません。<kbd>↑</kbd> で一つ上の行、つまり次の検索結果へ移動し、<kbd>↓</kbd> で入力欄に近づきます。⌘K のアクションや選択画面も同じ順序になります。ヒントや通知は入力欄の隣に、フォルダー選択画面の「<kbd>↩</kbd> Choose folder」のようなフッターは上部に表示されます。フォームやカードは入力欄の上に、上から下へ表示します。パネルは下端から伸縮するため、入力欄の位置は変わりません。

### 上下移動キー

矢印キーのないキーボードでは `up_key` と `down_key` を設定すると、検索結果、⌘K のアクション、選択画面で <kbd>↑</kbd> と <kbd>↓</kbd> の代わりになるキーの組み合わせを追加できます。`position = "bottom"` の場合も、矢印キーと同じように動作します。矢印キーも引き続き使えます。Settings は `hotkey` と同様にキーの位置を記録するため、<kbd>⌃N</kbd> をどのキーボードレイアウトでも同じキーとして使えます。

リスト用のキーには、ファンクションキー以外の場合 <kbd>⌃</kbd> または <kbd>⌥</kbd> が必要です。また、パネルや検索欄がすでに使うキーは指定できません。対象は矢印、<kbd>Home</kbd>、<kbd>End</kbd>、<kbd>Page Up</kbd>、<kbd>Page Down</kbd>、<kbd>↩</kbd>、<kbd>⎋</kbd>、<kbd>⇥</kbd>、<kbd>Space</kbd>、修飾キーと組み合わせた <kbd>⌫</kbd> と <kbd>⌦</kbd>、すべての <kbd>⌘</kbd> キー、検索結果のアクションを表示する <kbd>⌃K</kbd>、入力欄を編集する <kbd>⌃A</kbd>、<kbd>⌃E</kbd>、<kbd>⌃B</kbd>、<kbd>⌃F</kbd>、<kbd>⌃D</kbd>、<kbd>⌃H</kbd> です。ホットキー、キー割り当て、もう一方のリスト用キーと同じ組み合わせも使えません。Settings は該当するキーを示して拒否します。`config.toml` に指定した場合はファイルが無効になります。多くのキーボードでは <kbd>⌃P</kbd> と <kbd>⌃N</kbd> が使いやすい組み合わせです。

フォームやスクリプト引数の入力欄では、そのキーの組み合わせを入力用に使います。

各機能で使えるキーは、それぞれのページに記載しています。[機能ごとの設定](#feature-configuration)を参照してください。

> [!TIP]
> 設定ファイルにエラーがある場合も、Dupin は読み取れる設定（起動時）または直前の設定（再読み込み時）で動作を続けます。エラーは Settings と次にパネルを開いたときに表示されます。

<details>
<summary>エラーと再読み込み</summary>

Dupin が認識しないキー（新しいバージョンで追加されたキーなど）がどの階層にあっても、エラーとして報告して無視します。起動時と再読み込み時にはファイルの残りを適用します。Settings は変更を保存するときも、そのキーとファイルの残りを保持します。起動時にそれ以外の解析エラーがある場合は、問題を報告し、読み取れない項目に初期値を使います。無効なトップレベルのキーまたはテーブルだけを初期値に戻し、残りは適用します。修正するまでファイルは無効なままで、その間 Settings は保存しません。再読み込み時に同じエラーがあるか、新しいホットキーを利用できない場合は、直前の設定を保持します。エラーは Settings と次にパネルを開いたときに表示されます。再読み込みだけでパネルを開くことはありません。ファイルを修正するとエラー表示が消えます。

Dupin は、アトミックな置き換えやシンボリックリンクの参照先の変更を含め、実行中に設定ファイルの変更を再読み込みします。

</details>

<details>
<summary>Settings の保存方法</summary>

書き込み可能な `config.toml` を使う場合、Settings と `dupin config set` は変更をファイルに反映します。変更された値のキーだけを更新し、そのキーを含むテーブル（またはファイル末尾の新しいテーブル）に追加します。解除したキー割り当てやエイリアスは、該当する行ごと削除します。Dupin が認識しないキーは元の位置に保持します。値を変更しないキーは、初期値が明示されていても、記述したとおりに残します。そのため、設定をすべて初期値に戻しても、テーブル内のキーや未知のキーが残っていればテーブルは保持されます。何も残らない場合だけテーブルを削除します。ウェブ検索など、未知のキーを含む項目自体を削除すると、そのキーも削除されます。種類別のアクションのようなテーブルの配列には、項目を区別する名前がありません。変更がなければそのまま残し、変更があれば新しく書き込みます。変更した配列項目に未知のキーが含まれている場合は、対象の配列とキー名を示して保存を中止し、何も書き込みません。その変更は `config.toml` で行ってください。ほかの方法で未知のキーが失われる場合も、保存を中止して何も書き込みません。書き直す配列の内部を除き、コメント、キーの順序、空行、インラインテーブルは維持します。シンボリックリンクの場合は参照先に書き込み、リンクを保ちます。

保存時には最新の設定に編集したキーを反映し、無関係な外部変更を保持します。同じキーが外部で別の値に変更されている場合、または未知の項目以外に解析エラーがある場合は、問題を報告してどちらのファイルも変更しません。最後の元ファイル確認からアトミックな置き換えまでの間にエディターが書き込んだ変更は、上書きされる可能性があります。

</details>

<details>
<summary>読み取り専用の config.toml</summary>

`config.toml` が読み取り専用の場合、Dupin は[暗号化ストレージ](./features/storage.md)にトップレベルのキーごとに保存します。すべての Mac で共有するキーは `settings` namespace に、ホットキーや表示位置などの残りのキーは `settings-local` に保存します。場所は `~/Library/Application Support/Dupin/storage` です。`XDG_DATA_HOME` が設定されている場合は `$XDG_DATA_HOME/dupin/storage` を使います。

- `config.toml` に明示されたキーは固定され、優先されます。それ以外のトップレベルのキーは、保存値があればそれを使い、なければ初期値を使います。
- `[theme]` のようなテーブルは、トップレベルのキー1つとして扱います。
- たとえば Keychain にあるストレージキーが使えず、保存した設定を読み込めない場合は初期値を使い、Settings に理由を表示します。再び読み込めるようになるまでは保存しません。`config.toml` 自体は通常の TOML のままです。
- 後から基底の設定に overlay と同じキーが追加されると、次回の保存時に重複する値を削除して通知します。
- 基底の設定ファイルが書き込み可能な場合、`config.toml` だけを使います。

</details>

<details>
<summary>ディスプレイと権限</summary>

フォーカス中のウィンドウ（`display = "active"`）には、既存のアクセシビリティ許可を使います。許可がない場合やフォーカス中のウィンドウが見つからない場合は、通知を表示してメインディスプレイにパネルを開きます。許可がない場合は通知の **Set Up Accessibility** を選び、許可を求めるかアクセシビリティ設定を開いてください。

Calendar 検索や Paste snippets を有効にする、初めて Selection hotkey を設定する、Settings で Contacts などの拡張機能を有効にする場合は、必要に応じて macOS の許可を求めます。起動、Settings を開く操作、`config.toml` の編集では、許可の状態だけを読み取ります。機能を使う前に Settings → Permissions から許可を求めることもできます。[権限](./features/permissions.md)を参照してください。

</details>

## 行数

`rows = "auto"` の場合、ディスプレイにある入力欄の横の空き領域を使って検索結果を表示します。ディスプレイが高いほど、スクロールを始める前に多くの行を表示できます。最低416ポイント分（`row_height` の初期値なら8行）、最大832ポイント分を表示します。`row_height` を小さくすると、同じ領域に表示する行数が増えます。

`rows = 10` のように数を指定すると、行を表示できる高さのあるすべてのディスプレイで、その行数を表示します。高さが足りない場合は画面からはみ出さないよう、表示できる分だけ表示します。ただし、後述する上下配置を除き、最低3行は表示します。高さのあるディスプレイに移ると、指定した行数に戻ります。パネルを開くたびに、表示先のディスプレイを測定します。

`position = "top"` または `"bottom"` の場合、入力欄はパネルを開いた位置に固定され、パネルが画面に表示できる範囲を超えて広がることはありません。入力欄の上下に最低限の行数を表示できない高さのディスプレイでは、表示できる行を丸ごと表示します。`"auto"` は416ポイント分、行数指定時は3行分が目安ですが、少なくとも1行は表示します。通知によって使える領域がさらに狭くなると、残りの領域内でスクロールします。フォームやカードが収まらない場合は、入力欄から離れた部分を切り取ります。中央配置のパネルでは行数を保ち、ディスプレイ内に収まるよう移動する場合があります。

Settings → General → Rows では、パネルを開いたディスプレイに合わせた行数を提案します。入力欄の上下でリストを表示できる領域の4分の3を、現在の `row_height` に基づく整数行に換算します。最小3、最大16です。パネルの周囲には画面が見える領域を残します。提案は `position` と `row_height` に合わせて変わり、別のディスプレイで次にパネルを開いたときに更新されます。**Use N** を選ぶと、提案された `rows` に設定します。N は提案された行数です。メニューから **Auto** を選ぶと自動調整に戻ります。

## 入力ソース

Alfred の「Force Keyboard」と同じように、Dupin はパネルが表示されている間に入力ソースを切り替え、パネルを閉じると元に戻します。日本語などの入力メソッドが変換中の文字を検索欄に残さないようにするためです。

| 値        | 動作                                                                                                                                                                     |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `"ascii"` | すでに ASCII を入力できる入力ソースなら変更しません。そうでなければ、最近使ったものの中から ASCII を入力できるソース（ABC または入力メソッドのローマ字モード）を選びます |
| 識別子    | 指定した入力ソースに切り替えます                                                                                                                                         |
| `"keep"`  | 入力ソースを変更しません                                                                                                                                                 |

## Nix

flake の home-manager モジュールは Dupin をインストールし、`settings` から `config.toml` を書き込みます。

```nix
{
  imports = [ inputs.dupin.homeManagerModules.default ];

  programs.dupin = {
    enable = true;
    settings = {
      hotkey = "alt+space";
      position = "top";
    };
    launchd.enable = true; # ログイン時に起動
  };
}
```

`settings` に指定したキーは Settings で **Managed by Nix** と表示されます。その他のキーの変更はローカルに保存されます。拡張機能は `extensions` と `bundledExtensions` で宣言できます。詳しくは[拡張機能 › Nix での宣言](./features/extensions.md#declaring-them-with-nix)を参照してください。

<details>
<summary>Nix 管理のキーを変更する</summary>

`settings` を指定すると、`config.toml` は Nix store 内のファイルへのリンクになります。固定されたキーを変更するには、Nix の値を編集して新しい generation を有効にします。Settings から管理するには、Nix の設定からキーを削除して新しい generation を有効にします。

`extensions` では拡張機能のパッケージと権限を宣言します。`bundledExtensions` では Dupin に同梱される拡張機能を有効・無効にし、スコープを拒否します。

</details>

### バイナリーキャッシュ

CI はこの flake 独自の lock ファイルからビルドしたアプリを [ryoppippi.cachix.org](https://ryoppippi.cachix.org) に push します。Nix は Dupin をコンパイルする代わりに、そこからダウンロードします。`nix profile install` は flake からキャッシュを利用します。すべての flake で信頼する場合は、たとえば nix-darwin の Nix 設定に追加してください。

```nix
nix.settings = {
  extra-substituters = [ "https://ryoppippi.cachix.org" ];
  extra-trusted-public-keys = [
    "ryoppippi.cachix.org-1:b2LbtWNvJeL/qb1B6TYOMK+apaCps4SCbzlPRfSQIms="
  ];
};
```

このモジュールは既定で、この flake の `packages.<system>.dupin` をインストールします。キャッシュにあるのはそのビルドだけです。`inputs.dupin.inputs.nixpkgs.follows` を設定すると、指定した nixpkgs で Dupin をビルドするため、キャッシュを利用できません。

## 機能ごとの設定

- [応用設定](./features/advanced.md)：`[advanced]` でソース、フィルター、種類を組み替えます
- [外観](./features/appearance.md)
- [計算機](./features/calculator.md#configuration)
- [カレンダー](./features/calendar.md#configuration)
- [クリップボード履歴](./features/clipboard.md#configuration)
- [辞書](./features/dictionary.md#configuration)
- [拡張機能](./features/extensions.md#turning-them-on)
- [ファイルの順位付け](./features/files.md#file-ranking)
- [ホットキー](./features/hotkeys.md#configuration)
- [キーワードとエイリアス](./features/keywords.md#aliases)
- [ログイン時に起動](./features/settings.md#launch-at-login)
- [最近使った項目](./features/recent-items.md#configuration)
- [スクリプトコマンド](./features/scripts.md#configuration)
- [選択したテキストの検索](./features/selected-text.md#configuration)
- [スニペット](./features/snippets.md#configuration)
- [同期](./features/sync.md#configuration)：`[sync]` と、この Mac の同期先フォルダー
- [システムコマンド](./features/system-commands.md#configuration)
- [テレメトリー](./features/telemetry.md#configuration)：`telemetry` と、1日1回送信する匿名の使用状況 ping
- [アップデート](./features/updates.md#configuration)
- [ウェブ検索](./features/web-searches.md#configuration)
