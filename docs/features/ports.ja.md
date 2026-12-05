# ポート

プロセスが待ち受けているポートと、そのポートを使うプロセスを一覧表示する[サンプル拡張機能](./extensions.md#example-extensions)です。ウェブサーバーのポートをブラウザーで開いたり、指定したプロセスを停止したりできます。Dupin には同梱されていません。[`examples/extensions/port`](../../examples/extensions/port) からインストールしてください。

## インストール

```sh
git clone https://github.com/dupinapp/dupin
dupin ext install ./dupin/examples/extensions/port
```

次に Settings → Extensions で拡張機能フォルダーと **Ports** を有効にします。`port` と入力して <kbd>Space</kbd> を押し、ポート番号、プログラム名、または PID を入力してください。例：`port 3000`、`port node`

## 動作

- ポートとプロセスごとに1行表示します。ポート、プログラム、PID、待ち受けているアドレスを、直近2秒以内に `lsof` が取得した情報から表示します。macOS では `lsof` が自分のプロセスのソケットだけを表示します。
- <kbd>↩</kbd> で `http://localhost:<port>` の TCP ポートを開きます。<kbd>→</kbd> または <kbd>⌘K</kbd> で **Copy Address**、**Copy Port**、確認後に終了する **Terminate** を表示します。`SIGTERM` を送る前に、PID が引き続き同じプログラムを実行していることを確認します。launchd と Dupin にはシグナルを送りません。
- 拡張機能が `lsof`、`ps`、`kill` を初めて実行するとき、それぞれを許可するよう求めます。各プロファイルと実装方法は[パッケージの README](../../examples/extensions/port/README.md)を参照してください。

同梱されていた頃の Ports には、PID を入力した状態で Processes を開く **Show Process** アクションがありました。別のパッケージのコマンドを呼び出せるのは同梱パッケージだけなので、このサンプルには含めていません。
