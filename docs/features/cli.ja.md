# コマンドライン

Dupin.app に含まれる `dupin` バイナリーは、コマンドラインからも使えます。Homebrew の cask、Nix パッケージ、home-manager モジュールでは `PATH` に追加されます。直接ダウンロードした場合は、たとえば `ln -s /Applications/Dupin.app/Contents/MacOS/dupin ~/.local/bin/dupin` のようにリンクを作成してください。

ターミナル、シェルスクリプト、AI エージェントなど、Dupin の外部から操作するためのコマンドです。パネルを開く、選択を求める、スナップショットを読む、設定を変更するといった操作ができます。[拡張機能](./extensions.ja.md)は Dupin の内部でサンドボックス実行され、パネルのキーワードに応答する別の仕組みです。

<WaysIn>

Dupin を使う方法は3つあります。パネルから操作する方法、Dupin の内部でサンドボックス実行する拡張機能、`dupin` と `dupin mcp` を使って外部から操作するスクリプトやエージェントです。

</WaysIn>

## パネル

Dupin が起動している状態で `dupin open --query 'Safari'` を実行すると、結果を選択せずにパネルを表示します。パネルが表示されてから最初の0.5秒間は Enter を無視するため、別のアプリ向けのキー操作で検索結果を誤って選ぶことはありません。

`printf 'red\nblue\n' | dupin pick` は一時的な選択画面を開きます。Enter を押すと元の値を出力し、Esc を押すと失敗として終了します。構造化された値を扱うときは、JSON 配列を `dupin pick --input-json` に渡します。オブジェクト内のパスやアクション名などの値も、そのままデータとして表示します。選択画面の利用は検索履歴に追加されません。

`dupin snapshots list --json` は保存済みスナップショットのメタデータを出力します。`dupin snapshots open [--id ID]` は Settings の Snapshots ページを開き、`dupin snapshots close` はそのページが表示されている場合に Settings を閉じます。詳しくは[スナップショット](./snapshots.ja.md#スナップショット)を参照してください。

## 設定

`dupin config get --json` は現在の設定を返します。コピーを `base.json` として保存し、もう一方を編集してから `dupin config set base.json desired.json --json` を実行します。`base.json` と比較することで、外部で行われた変更との競合を検出します。変更は設定サービスを通じて適用されます。管理対象または読み取り専用のファイルも扱い、ネイティブショートカットも検証します。成功したという応答は、再照合が完了した後に返ります。成功時は JSON 値、失敗時は `error` オブジェクトを出力します。

`dupin telemetry status`、`dupin telemetry enable`、`dupin telemetry disable` で、起動中の Dupin が[匿名の使用状況 ping](./telemetry.ja.md#送信を無効にする)を送るかどうかを確認・変更できます。

`dupin --help`、`dupin --version`、`dupin --licenses`（Dupin.app に含まれるサードパーティーのライセンス表示）は、アプリや設定を変更しません。

`dupin mcp` は、設定の読み取りや検証など同じ操作を Model Context Protocol 経由でエージェントに提供します。詳しくは[MCP サーバー](./mcp.ja.md)を参照してください。

## ヘッドレス実行

Dupin が起動していなくても、次のコマンドを実行できます。

```sh
printf '%s' '{"kind":"text","title":"Hello","subtitle":"Headless fixture"}' > /tmp/dupin-view.json
dupin render /tmp/dupin-view.json /tmp/dupin-view.png --json
dupin ext check examples/extensions/word-count-js --json
dupin ext run examples/extensions/word-count-js --query 'two words' --json
```

`dupin ext check DIR` と `dupin ext run DIR --query QUERY` は、ランチャーと同じように拡張機能フォルダーを読み込み、結果を出力します。失敗すると0以外の終了コードを返し、エラーコード、ファイル、項目、修正方法を示します。`dupin ext test DIR` はフォルダーのフィクスチャを再現します。`dupin ext render DIR FIXTURE OUTPUT.png` は、フィクスチャのパネルを描画します（[テストと描画](./extensions.ja.md#テストと描画)）。これらのコマンドは指定したフォルダー単体を対象にします。ランチャーは設定フォルダーから[拡張機能](./extensions.ja.md)を読み込みます。ヘッドレス描画では、指定したテキスト、詳細、ペア表示を描画します。アクションは実行せず、設定、履歴、アプリケーションプロバイダーも読み込みません。

## 制御ソケット

ローカル制御には、長さを付けた JSON を使います。接続ごとに対応するリクエストと応答を1つずつ処理し、フレームの上限は512 KiB、同時接続は最大8件、リクエストの期限は5分です。ソケットは `XDG_RUNTIME_DIR` 内の所有者専用 Dupin フォルダーにあります。macOS ではシェルの `TMPDIR` と関係なく、ユーザーごとのシステム一時フォルダーを使います。起動中のインスタンスは置き換えません。待受けプロセスがいない所有者専用ソケットは、再起動時に復旧します。選択画面や Settings の競合時は Busy を返します。接続が切れると、保留中の選択画面をキャンセルします。
