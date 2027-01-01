# よくある質問

簡単な回答と、詳しい説明があるページを紹介します。

## はじめに

<details>
<summary>Dupin とは何ですか？</summary>

Mac 用の軽量で、いつでも使えるランチャーです。ホットキーを押し、文字やキーワードを入力して ↩ を押します。[Dupin の使い方](./usage.ja.md)と[設計方針](./philosophy.ja.md)を参照してください。

</details>

<details>
<summary>どの Mac と macOS で動作しますか？</summary>

macOS 14 以降を搭載した Apple silicon Mac で動作します。[ダウンロードページ](https://dupin.app/download/)を参照してください。

</details>

<details>
<summary>Windows 版や Linux 版はありますか？</summary>

ありません。Dupin は macOS 専用です。Linux への移植は保留中で、Windows は対象外です（[同期の設計](./design/sync.ja.md)）。

</details>

<details>
<summary>インストールとアップデートの方法を教えてください。</summary>

Homebrew cask からインストールするか、Nix でビルドしてください。[ダウンロードページ](https://dupin.app/download/)からどちらも利用できます。リリースビルドは自動更新に対応しています。メイン検索の **Update Dupin** からすぐに確認できます（[アップデート](./features/updates.ja.md)）。Nix ビルドは Nix で更新します。

</details>

<details>
<summary>アンインストールするには？</summary>

インストール時と同じ方法でアプリを削除してください。設定、暗号化データ、Keychain の鍵は残ります。これらを削除すると、データは復元できません（[アンインストール](./uninstall.ja.md)）。

</details>

<details>
<summary><kbd>⌘</kbd><kbd>Space</kbd> を押しても Dupin が開かないのはなぜですか？</summary>

macOS は1つのキー操作を1つのアプリだけに送ります。Spotlight やほかのランチャーに割り当てられている場合は、先にその割り当てを解除してください。[ホットキーを使えるようにする](./features/hotkeys.ja.md#ホットキーを解放する)に手順があります。Dupin はパネルとログに、使用中のホットキーを表示します。

</details>

<details>
<summary>すべてのキーワードを見るには？</summary>

パネルで <kbd>?</kbd> と入力します。[キーワード](./features/keywords.ja.md)に一覧があります。

</details>

<details>
<summary>独自のショートカットやエイリアスを追加できますか？</summary>

できます。`config.toml` の `[aliases]` で、コマンド、アプリ、ウェブ検索、ファイルの短縮語を作れます。グローバルショートカットを使うと、どのアプリからもコマンドを開けます（[エイリアス](./features/keywords.ja.md#別名)、[ショートカット](./features/keywords.ja.md#ショートカット)）。

</details>

## プライバシーとデータ

<details>
<summary>Dupin はデータを送信しますか？</summary>

公式リリースは1日1回、ランダム ID、バージョン、チャンネル、macOS のメジャーバージョン、CPU アーキテクチャを含む匿名 ping を送信します。検索内容や開いた項目は送信しません。Settings または `telemetry = false` で無効にできます。Nix ビルドとソースからのビルドは送信しません（[テレメトリー](./features/telemetry.ja.md)）。

</details>

<details>
<summary>データはどこに保存され、暗号化されていますか？</summary>

アカウントは不要です。Mac 上で、Keychain に保存した鍵を使ってデータを暗号化します（[暗号化ストレージ](./features/storage.ja.md)）。

</details>

<details>
<summary>Mac 間で同期できますか？</summary>

できます。iCloud Drive など、別のツールで同期しているフォルダーを使います。Dupin のサーバーは使わず、エンドツーエンドで暗号化します。現在は使用履歴も同期します（[同期](./features/sync.ja.md)）。

</details>

<details>
<summary>macOS のどの権限が、いつ求められますか？</summary>

アクセシビリティ、Bluetooth、カレンダー、連絡先、ほかのアプリへの Paste が必要な機能を有効にするか、使用するときだけ求めます。Dupin の起動、Settings の表示、設定の再読み込みでは求めません（[権限](./features/permissions.ja.md)）。

</details>

## 拡張機能

<details>
<summary>拡張機能を作るには？</summary>

拡張機能は TypeScript または JavaScript のパッケージです。`dupin ext new` で作成し、`dupin ext test` と `dupin ext snap` で確認します（[拡張機能の開発とテスト](./features/extension-testing.ja.md)、[拡張機能](./features/extensions.ja.md)）。

</details>

<details>
<summary>AI エージェントでも作成できますか？</summary>

できます。拡張機能はプレーンテキストで記述できるため、エージェントが作成してテストできます。`dupin mcp --workspace DIR` を使うと、エージェントは `DIR` 内のパッケージに対して check、run、test、snapshot の各ツールを利用できます（[MCP サーバー](./features/mcp.ja.md#拡張機能ツール)、[MCP 経由のテスト](./features/extension-testing.ja.md#mcp-経由で使う)）。

</details>

<details>
<summary>拡張機能は安全ですか？</summary>

拡張機能は sandbox 内の helper process で実行されます。単独でファイルを開く、ネットワークに接続する、プログラムを起動することはできません。宣言し、ユーザーが許可した機能だけを使えます。許可は取り消せますが、信頼できる拡張機能だけをインストールしてください（[拡張機能のセキュリティモデル](./features/extension-permissions.ja.md#セキュリティモデル)）。

</details>

<details>
<summary>拡張機能ストアはありますか？拡張機能を探すには？</summary>

ストアはありません。拡張機能は Git からインストールします。`dupin ext search` では、GitHub で [`dupin-extension` topic](https://github.com/topics/dupin-extension) が付いた公開リポジトリを一覧表示します。確認済みではないことも表示します（[パッケージを探す](./features/extension-distribution.ja.md#パッケージを探す)）。

</details>

<details>
<summary>拡張機能で npm パッケージを使えますか？</summary>

使えます。`dupin ext new <dir> --bundle` でパッケージを作成し、`bun add` で依存パッケージを追加します。`dupin ext build .` は Rolldown を使い、依存関係を1つの module にまとめます。ひな形の workflow は、`main` への push でソースに変更があった場合に再ビルドし、module を commit します。`fs` などの Node 組み込み機能は使えません。これらを import する依存パッケージはビルドに失敗します。[`examples/extensions/change-case`](../examples/extensions/change-case)が該当するパッケージです（[bundle のビルド](./features/extension-distribution.ja.md#バンドルの作成)）。

</details>

## 比較

<details>
<summary>Dupin と Alfred の違いは何ですか？</summary>

Dupin は Alfred の、キーワードと Space を使って機能にアクセスする方法を引き継いでいます。拡張機能はプレーンテキストなので、ユーザーだけでなくエージェントも作成できます（[設計方針](./philosophy.ja.md)）。

</details>

<details>
<summary>Dupin と Raycast の違いは何ですか？</summary>

Dupin はランチャーとして、デスクトップへの入り口であることを大切にしています。プログラムを実行する場所にはならず、小さな拡張機能で機能を増やします。拡張機能はプレーンな TypeScript で記述し、Dupin が描画します。Git からインストールします（[設計方針](./philosophy.ja.md)）。

</details>

<details>
<summary>AI や Spotlight が進化すると、ランチャーは不要になりますか？</summary>

macOS のランチャーは進化を続けており、多くの人に適しています。Dupin は、キーワードから予測可能な方法で機能にアクセスし、拡張できる操作を求める人向けです。目的が決まっているなら、説明するより数キーで操作するほうが速く済みます。AI によって変わるのはツールの作り方であり、ツールを使いたいかどうかではありません。エージェントに拡張機能を一度作ってもらえば、モデルを使わずに実行できます（[設計方針](./philosophy.ja.md)）。

</details>

## プロジェクト

<details>
<summary>Dupin はオープンソースですか？</summary>

はい。[GPL-3.0-or-later](https://github.com/dupinapp/dupin/blob/main/LICENSE) で公開しています。貢献には [CLA](https://github.com/dupinapp/dupin/blob/main/CLA.md) が適用されます（[貢献方法](https://github.com/dupinapp/dupin/blob/main/CONTRIBUTING.md)）。

</details>

<details>
<summary>どれくらい速いですか？</summary>

アプリ検索では、キー入力ごとに結果を表示するまでの時間が、CI の計測で95パーセンタイル3 ms未満です（[ルールに基づく高速化](./philosophy.ja.md#ルールに基づいて高速に)、[キー入力の遅延](./development.ja.md#キー押下遅延)）。

</details>

<details>
<summary>Dupin という名前の由来は？</summary>

Poe の探偵 C. Auguste Dupin に由来します。Sherlock、Watson、Alfred につながる名前の起点です（[名前の由来](./name.ja.md)）。

</details>

<details>
<summary>バグ報告や質問はどこに投稿できますか？</summary>

[GitHub Issues](https://github.com/dupinapp/dupin/issues) に投稿してください。

</details>
