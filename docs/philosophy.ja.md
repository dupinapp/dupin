# 設計方針

**基本に立ち返る。**

**ランチャーはデスクトップへの入り口です。デスクトップの代わりではありません。**

作者の考える Dupin は、Alfred が本来目指していたものです。検索に特化したシンプルで拡張可能なランチャーであり、拡張機能はエージェントも作成できます。

Dupin の形は LaunchBar、Quicksilver、Alfred、Spotlight、Raycast と、それらを作った人たちから影響を受けています（[名前の由来](./name.md)を参照）。ソース、フィルター、種類を組み合わせるモデルは、Shougo Matsushita さんの [unite.vim](https://github.com/Shougo/unite.vim)、[denite.nvim](https://github.com/Shougo/denite.nvim)、[ddu.vim](https://github.com/Shougo/ddu.vim) から受け継いでいます（[Shougoism](https://zenn.dev/shougo/articles/vimconf-2024)）。ありがとうございます。

<DesignChoices>

- **入り口であり、代わりではありません。** ランチャーからデスクトップへ進みます。作業を行う場所はデスクトップです。
- **パネルは一時的なものです。** 表示し、操作して、閉じます。残しておきたいものはウィンドウに置きます。
- **どこでも同じキーを使います。** 一度覚えれば、すべての検索や拡張機能で同じように使えます。
- **拡張機能はエージェントも作れます。** ランチャー本体に持たせる必要のない機能は、ユーザーやエージェントが作れる拡張機能にします。

</DesignChoices>

## 基本に立ち返る

<span class="japanese-quote" lang="ja">温故知新</span>：古きをたずね、新しいことを知る。ホットキーを押し、数文字入力して <kbd>↩</kbd> を押します。あとは短い[キーワード](./features/keywords.md)と <kbd>Space</kbd> から使えます。<kbd>?</kbd> ですべてのキーワードを表示します。操作方法はこれだけで、今後も変わりません。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/basics-dark.webp" />
<img alt="cal と入力して Space を押すと今後の予定が表示されます。空の検索欄で ⌫ を押すと戻り、? を押すとすべてのキーワードが表示されます。" src="images/philosophy/basics-light.webp" width="680" />
</picture>

<details>
<summary>Alfred の操作感と Dupin の学習方法</summary>

Dupin は Alfred に慣れた人が使いやすい操作を初期状態で引き継ぎます。空の検索欄で <kbd>Space</kbd> を押すとファイル検索に入り、`in` の後に <kbd>Space</kbd> を押すとファイル内を検索します（[ファイル](./features/files.md)、[Dupin の使い方](./usage.md#keys)）。検索語から直接モードを切り替えられるため、追加のショートカットを覚えたり設定したりする必要はありません。作者が Alfred で特に気に入っていた点のひとつです。`~/` または `/` で始まるパスを入力すると、Alfred と同じように、指定された最も深いフォルダーを[表示](./features/folder-browsing.md)します。Spotlight が索引化していない場所でも、知っているパスからすぐにたどれます。

LaunchBar や Alfred と同様に、選んだ項目を学習します。検索語ごとに開いた結果を覚えておき、同じ検索をしたとき、同じくらい一致する結果の中で先に表示します。過去の検索語の短い形でも、その結果を上位にします。選択履歴は時間とともに影響が小さくなるため、古い使い方から新しい使い方へ自然に移ります。

また、Firefox のアドレスバーと同じ期間区分を使い、どの項目をどれくらいの頻度で開いたかを、最近使ったものほど重くして記録します。この仕組みは [`history.rs`](../crates/dupin-core/src/history.rs) にあります。どちらの履歴も、単語の途中に一致する結果を、単語の先頭に一致する結果より上にすることはありません。いつも同じ数文字で目的の項目にたどり着き、使うほど速く操作できるようになります。順位付けの詳細は[アプリ](./features/apps.md)に記載しています。

</details>

## 入り口であり、代わりではない

理想的なランチャーは、使うときだけ現れます。呼び出し、数文字を入力し、<kbd>↩</kbd> を押して、閉じます。ランチャー自体の操作に時間を取らせる機能は、本体に加えません。

<div class="doc-pair">

<LauncherLoop>

ホットキーを押し、数文字入力して、↩。それで完了です。

</LauncherLoop>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/doorway-dark.webp" />
<img alt="ma と入力すると Maps が先頭に表示され、そのまま ↩ で開けます。" src="images/philosophy/doorway-light.webp" width="680" />
</picture>

</div>

## パネルは一時的なもの

パネルから作業を始め、ウィンドウに引き継ぎます。<kbd>⇧⌘S</kbd> で保存した[スナップショット](./features/snapshots.md)は、Dupin のウィンドウにある Snapshots ページで後から読めます。スクリプトの出力は[Script Output ウィンドウ](./features/scripts.md#output-and-cancellation)に表示されます。

速さには2つの側面があります。ひとつは、作業を始めるまでの速さです。これはランチャーの役割です。もうひとつは、作業の途中で席を離れ、戻ってきたり、複数の作業を並行して進めたりする効率です。それを支えるのがデスクトップのウィンドウです。作業を保持し、複数のウィンドウを並べ、一時中断して後から再開し、作業ごとの文脈を分けておけます。表示されてすぐ消えるパネルには向かないため、Dupin はその役割を担いません。作業を始めたら、あとはウィンドウに引き継ぎます。パネルは検索して操作する、短い一度きりの作業のために作っています。

<div class="doc-pair">

<PanelHandoff>

パネルから作業を始め、ウィンドウに引き継ぎます。保存した結果は Dupin の Snapshots ページに残り、スクリプトの出力は Script Output ウィンドウに表示されます。

</PanelHandoff>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/snapshots-page-dark.png" />
<img alt="Settings → Snapshots。左側に保存済みスナップショットが並び、右側に選択した辞書項目が表示されています。" src="images/philosophy/snapshots-page-light.png" width="680" />
</picture>

</div>

## どこでも同じキーを使う

どの検索や拡張機能でも、<kbd>↩</kbd> で開き、<kbd>⌘↩</kbd> で代替アクションを実行します。<kbd>→</kbd> または <kbd>⌘K</kbd> でアクションを表示し、空の検索欄で <kbd>⌫</kbd> を押すと戻ります（[キー操作](./usage.md#keys)）。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/same-keys-dark.webp" />
<img alt="⌘K で Maps のアクションを表示します。⎋ を押した後、計算機で 12*3 を計算し、⌘K でそのアクションも表示します。" src="images/philosophy/same-keys-light.webp" width="680" />
</picture>

<details>
<summary>オブジェクト、アクション、種類</summary>

Dupin はすべての拡張機能のビューを自分で描画します。拡張機能が独自の操作部品を追加することはできず、一度覚えた操作をどの拡張機能でも使えます。

Quicksilver のオブジェクトとアクションの考え方は、Dupin の kind に引き継がれています。各行はテキスト、URL、ファイル、アプリのいずれかで、kind によって実行できるアクションが決まります。ファイルでは <kbd>⌘K</kbd> で Open with…、Move to…、Send to… などの[操作](./features/file-actions.md)を表示します。[`[advanced]`](./features/advanced.md#kind-actions) を使うと、スクリプト、URL、拡張機能から、kind ごとの行に独自のアクションを追加できます。[`[aliases]`](./features/keywords.md#aliases) では、コマンド、アプリ、ウェブ検索、ファイル用の短縮語を設定できます。

</details>

## Dupin 本体に追加しない機能

これがランチャー本体に持たせる機能の範囲です。次の機能は、拡張機能プラットフォームを使って[拡張機能](./features/extensions.md)として作れます。

- メモ作成
- パネル内の AI チャット
- チーム機能や共同作業機能
- 状態を保持するアプリのようなダッシュボードなど、パネルを開いたままにする必要があるビュー
- エディターのファイル選択画面のように、ディスク全体を fuzzy 検索する機能。入力したパスを開く[フォルダー表示](./features/folder-browsing.md)とは異なります。

## ルールに基づいて高速に

Dupin は機能の多さではなく、目的から結果にたどり着くまでの短さで競います。CI ではその両方を計測します。目的の結果を先頭に出すまでに必要なキー入力数（[検索品質](./development.md#search-quality)）と、キー入力後に結果を表示するまでの時間（[キー入力の遅延](./development.md#keypress-latency)）です。

<div class="doc-pair">

<LatencyFigure>

メイン検索では、キーを押してから結果を含む最初の frame を表示するまで95パーセンタイルで3 ms未満です。アプリの変更ごとに CI で計測しています。

</LatencyFigure>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/keystrokes-dark.webp" />
<img alt="c、a、l と一文字ずつ入力すると、検索結果が絞り込まれ、Calendar が先頭に表示されます。" src="images/philosophy/keystrokes-light.webp" width="680" />
</picture>

</div>

<details>
<summary>計測方法</summary>

Dupin は Dock アイコンなしでバックグラウンドに常駐します。そのため、ホットキーを押すとすぐにパネルが表示されます。

アプリに変更があるたび、CI でキー入力から検索結果を含む最初の frame が表示されるまでの時間を計測します。最近の計測では、メイン検索は95パーセンタイルで3 ms未満、すべての検索が3.5 ms未満です。pull request の値は `main` と比較して報告します。共有 runner のノイズは実際の多くの変更より大きいため、この比較だけで merge を止めることはありません。置き換えたネイティブ機能より遅い同梱拡張機能や、ネイティブ機能のない領域で予算を超える拡張機能は、merge の対象になりません。

</details>

## エージェントも作れる拡張機能

[拡張機能](./features/extensions.md)は TypeScript または JavaScript のパッケージです。プレーンテキストなので、ユーザーやエージェントが作成でき、fixture を使ったテストやコマンドラインからの描画もできます。この動画では、`dupin ext render --record` で Notes の fixture を再生しています（[テストと描画](./features/extensions.md#testing-and-rendering)）。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/extensions/notes-dark.webp" />
<img alt="Notes の例。note と Space を入力すると New note が表示されます。⌘K と Return でフォームを開き、タイトル、メモ、Pinned、ラベルを入力します。⌘Return で保存すると Groceries が一覧に残ります。" src="images/extensions/notes-light.webp" width="680" />
</picture>

<details>
<summary>テキスト中心にする理由</summary>

作者の経験では、Alfred の workflow は手作業で作るのが難しいものでした。[Workflow Editor](https://www.alfredapp.com/help/workflows/) のキャンバスに項目を配置して接続します。plist として保存され、プログラムから生成することもできますが、読み書きしやすいテキストとして作る仕組みではありません（[Workflow Configuration](https://www.alfredapp.com/help/workflows/workflow-configuration/)）。Dupin の拡張機能をテキスト中心にしているのはそのためです。

拡張機能の manifest は `package.json` にあります。`dupin ext test` と `dupin ext render` で fixture を使って確認できます。計算機、カレンダー、クリップボード履歴、辞書などの[同梱拡張機能](./features/extensions.md#bundled-extensions)も同じ方法で作られており、取り出して変更できます。Dupin に最初から入れるのは、ランチャーに標準で期待される機能だけです。Processes、Repositories、Window Management などは、リポジトリからインストールできる[サンプル拡張機能](./features/extensions.md#example-extensions)として提供します。

</details>

<details>
<summary>ストアはなく、sandbox で実行</summary>

Dupin が拡張機能のビューを描画します。拡張機能は QuickJS-ng を使う sandbox 内の helper process で動くため、自分でファイルにアクセスできません。必要な機能（特定のウェブサイトやユーザーが選んだフォルダーなど）を宣言し、ユーザーはそれぞれを個別に許可します。許可はいつでも取り消せます（[追加の許可を求める](./features/extension-permissions.md#asking-for-more)）。

ストアはありません。パッケージは Git からインストールし、コミットで固定します（[インストールと更新](./features/extensions.md#installing-and-updating)）。他の人が作った拡張機能を探すには、`dupin ext search` を使います。GitHub で [`dupin-extension` topic](https://github.com/topics/dupin-extension) が付いたリポジトリを一覧表示します。拡張機能の権限を broker が管理し、レビューでは安全性を保証しないため、未レビューであることも表示します（[パッケージを探す](./features/extension-distribution.md#finding-packages)）。

</details>

## AI エージェントの時代

AI は、ツールを使うときではなく、ツールを作るときに活用します。エージェントが一度ツールを作れば、あとはキーワード1つですぐに呼び出せます。モデルの応答を待ったり、毎回 token を消費したりせず、いつも同じ速さと結果を得られます。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/running-apps/list-dark.png" />
<img alt="quit と Space を入力すると、Safari（Active）、Notes、Music（Hidden）、Preview、Finder が bundle ID とともに一覧表示されます。" src="images/running-apps/list-light.png" width="680" />
</picture>

[Running Apps](./features/running-apps.md) は、fixture から描画したツールの一例です。プレーンな TypeScript で実行中のアプリを一覧表示し、隠すか終了できます。内部に AI モデルはありません。

**AI 時代のランチャーは、AI を組み込んだランチャーではありません。AI が拡張できる、人のためのランチャーです。**

<details>
<summary>人とエージェント、それぞれの使い方</summary>

エージェントはプレーンな TypeScript で拡張機能を作り、`dupin ext test`、`dupin ext render`、または `dupin mcp --workspace` の MCP `ext_*` ツールから確認できます（[テストと描画](./features/extension-testing.md#testing-and-rendering)、[MCP](./features/mcp.md)）。拡張機能自体がネットワークを必要としなければ、結果はオフラインでも動作します。AI でツールを作る柔軟さと、使うときの速さ・予測しやすさを両立できます。拡張機能は許可された機能だけを使う sandbox で実行するため、エージェントが作成したコードも日常的に使えます（[拡張機能の権限](./features/extension-permissions.md)）。

目的が決まっているなら、モデルに説明して返答を待つより数文字入力するほうが速く済みます。目的が曖昧だったり、手順が多かったりする場合にエージェントが役立ちます。Dupin は人の直接操作をできるだけ速くし、エージェントには `dupin … --json` ([CLI](./features/cli.md)) と MCP という専用の窓口を用意します。両方の操作を1つに押し込みません。双方向に連携でき、最後の選択はユーザーが行います。順位付き候補からすぐ選ぶのが最速なので、MCP の `pick` ではエージェントがパネルに候補を表示し、ユーザーが数文字入力して <kbd>↩</kbd> を押します。

</details>

## データの保存先

アカウントは不要です。Dupin が保存するものはすべて Mac 上で[暗号化](./features/storage.md)します。[同期](./features/sync.md)を有効にすると、すでに使っている同期フォルダーを通じて Mac 間でデータを共有します。

Dupin は Apple silicon 搭載 Mac の macOS 向けです。
