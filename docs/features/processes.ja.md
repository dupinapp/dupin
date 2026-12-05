# プロセス

Mac で実行中のプロセスを一覧表示する[サンプル拡張機能](./extensions.md#example-extensions)です。一覧を表示している間は最新の状態を保ち、指定したプロセスを停止できます。Dupin には同梱されていません。[`examples/extensions/proc`](../../examples/extensions/proc) からインストールしてください。

## インストール

```sh
git clone https://github.com/dupinapp/dupin
dupin ext install ./dupin/examples/extensions/proc
```

次に Settings → Extensions で拡張機能フォルダーと **Processes** を有効にします。`proc` と入力して <kbd>Space</kbd> を押し、プロセス名または PID を入力してください。例：`proc node`、`proc 4242`

## 動作

- プロセスごとに1行表示します。名前、PID、ユーザー、コマンドライン、CPU 使用率、メモリ使用量を、直近2秒以内に `ps` が取得した情報から表示します。パネルに一覧が表示されている間は2秒ごとに更新します。入力は更新を待ちません。
- <kbd>↩</kbd> で、コマンドライン全体と作業フォルダーを表示するページを開きます。<kbd>→</kbd> または <kbd>⌘K</kbd> で **Copy PID**、**Reveal in Finder**、**Open Activity Monitor**、**Terminate**（`SIGTERM`）、**Force Quit**（`SIGKILL`）を表示します。終了シグナルを送る前に確認を求めます。
- **Terminate** と **Force Quit** は自分のプロセスにだけ表示します。launchd と Dupin は対象外です。シグナルを送る前に、PID が一覧に表示されたプログラムをまだ実行していることを確認します。
- 拡張機能が `ps`、`lsof`、`kill`、`open` を初めて実行するとき、それぞれのプログラムを許可するよう求めます。各プロファイルと実装方法は[パッケージの README](../../examples/extensions/proc/README.md)を参照してください。

同梱されていた頃の Processes には、PID を入力した状態で Ports を開く **Show Open Ports** アクションがありました。別のパッケージのコマンドを呼び出せるのは同梱パッケージだけなので、このサンプルには含めていません。
