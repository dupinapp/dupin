# MCPサーバー

`dupin mcp`は標準入出力を使って[Model Context Protocol](https://modelcontextprotocol.io)を提供します。Claude CodeなどのエージェントがDupinの設定を読み、パネルを操作できます。[コマンドライン](./cli.md)と同様、Dupinの外から操作します。[拡張機能](./extensions.md)はDupinの内部で動きます。

<WaysIn>

利用方法は3つあります。パネルを自分で使う、サンドボックス内で拡張機能を動かす、`dupin`や`dupin mcp`を使ってスクリプトやエージェントから外部操作する方法です。

</WaysIn>

## 開き方

エージェントのMCPサーバーに`dupin mcp`を追加します（[設定](#configuration)を参照）。エージェントが起動します。

## 表示内容

- MCPサーバー自体には画面がありません。Dupinにチャットやモデル機能はなく、エージェントから呼び出すツールを提供します。
- エージェントが開いたときや、値の選択を求めたときにパネルを表示します。

## 操作

| キー／操作                                       | 内容                                                                                 |
| ------------------------------------------------ | ------------------------------------------------------------------------------------ |
| `read_config`、`validate_config`                 | ランチャーを開かずに設定ファイルを返す、または検証します                             |
| `get_active_config`                              | ランチャーが適用中の設定値を返します                                                 |
| `open_panel`                                     | パネルを開き、任意で検索語を入力します                                               |
| `pick`                                           | パネルに`values`を表示して選択を待ちます                                             |
| `pick`上で<kbd>↩</kbd>／<kbd>Esc</kbd>           | 選択した値を返すか、閉じて「Cancelled」を返します                                    |
| `list_snapshots`、`read_snapshot`                | 保存済み[スナップショット](./snapshots.md)を一覧表示するか、内容を読み取ります       |
| `open_snapshot`                                  | 設定のSnapshotsページを開きます                                                      |
| `ext_check`、`ext_run`、`ext_test`、`ext_render` | 拡張機能パッケージを操作します。[拡張機能ツール](#extension-tools)を参照してください |

パネル内のほかのキーは[キー操作](../usage.md#keys)を参照してください。

<details>
<summary>各ツールの詳細</summary>

| ツール              | 内容                                                                                               |
| ------------------- | -------------------------------------------------------------------------------------------------- |
| `read_config`       | 2つの設定ファイルと、読み取り専用`config.toml`の`lockedKeys`を返します。ランチャー不要です         |
| `validate_config`   | ホットキーを含む`config.toml`全体をDupinと同じ方法で検証し、何も書き込みません。ランチャー不要です |
| `get_active_config` | ランチャーが適用した値を、`dupin config get`と同じ形式で返します                                   |
| `open_panel`        | `dupin open --query`と同じようにパネルを開き、任意で検索語を入力します                             |
| `pick`              | 1～1000個のJSON値を表示し、最大5分間選択を待ちます。`dupin pick`と同じです                         |
| `list_snapshots`    | 保存済みスナップショットのメタデータを新しい順で返します。`dupin snapshots list --json`と同じです  |
| `read_snapshot`     | `id`を受け取り、Snapshotsページに表示する保存内容を返します                                        |
| `open_snapshot`     | `dupin snapshots open [--id]`と同じように設定のSnapshotsページを開き、指定時はそのIDを選びます     |

`read_config`はトップレベルにベース設定の`path`、`exists`、`readOnly`、TOMLの`source`を返します。`overlay`には、読み取り専用ベースに対して設定画面が保存した内容を含みます。暗号化ストレージまたは保持中のランチャーから読んだ`exists`とTOMLの`source`、ベースが読み取り専用なら`true`となる`active`があります。書き込み可能なベースでは`lockedKeys`は空です。読み取り専用ベースのTOML構文が無効な場合は`null`です。

`validate_config`は成功時に`{"valid": true, "config": {...}}`で値を返し、失敗時は`{"valid": false, "problem": "line 2, column 1: ..."}`を返します。Dupinが認識しないキーも問題として扱います。ただし、読み込み時には無視するため、ほかに問題がない場合にだけ報告します。

`pick`は選択された値を変更せず、`{"value": ...}`として返します。

`list_snapshots`は`entries`（各項目に`id`、`saved_at`、`mode`、`title`、`query`）、`truncated`、ストレージの問題があればその内容を返します。`read_snapshot`は同じメタデータと`views`を返します。各表示項目はSnapshotsページの結果行とテキストで、`text`（`title`、`subtitle`）、`detail`（`title`、`body`）、`pair`（`source`、`result`）のいずれかです。応答に収まらない場合は収まる分までを返し、`truncated`を`true`にして、残りの数を`omitted_views`に入れます。再開状態は返しません。`open_snapshot`は`{"shown": true}`を返します。存在しないIDは`NotFound: snapshot`です。

スナップショットの読み取りでは、入力内容や検索結果を含む保存内容が接続先のエージェントへ渡ります。ツールは読み取り専用で、保存、削除、再開はせず、保存済み操作も実行しません。

</details>

## 注意点

- `get_active_config`、`open_panel`、`pick`、スナップショットツールには、常駐ランチャーが必要です。
- 設定の書き込み、スクリプトの実行、ファイルを開く操作はありません（[#34](https://github.com/dupinapp/dupin/issues/34)）。

<details>
<summary>補足</summary>

- サーバーはウィンドウを開きません。エージェントは別の場所で動きます。
- 手動で試すには`dupin mcp`を実行し、標準入力へJSON-RPCを送ります。
- 設定の書き込み、スクリプトの実行、ファイルを開く操作はDupin外に影響するため、実行前にパネルで確認します。
- `open_panel`はアプリをアクティブにしません。パネルを表示してから0.5秒間は<kbd>↩</kbd>で操作できません。
- エージェントのセッションごとに`dupin mcp`プロセスを起動します。

</details>

## 設定

プロジェクトの`.mcp.json`にDupinを追加します。

```json
{
	"mcpServers": {
		"dupin": { "command": "/Applications/Dupin.app/Contents/MacOS/dupin", "args": ["mcp"] }
	}
}
```

| 引数              | 既定値 | 意味                                                                  |
| ----------------- | ------ | --------------------------------------------------------------------- |
| `--workspace DIR` | なし   | `DIR`内のパッケージ用に[拡張機能ツール](#extension-tools)も提供します |

<details>
<summary>Nix、Claude Code、仕組み</summary>

NixパッケージやHome Managerモジュールでは`dupin`が`PATH`にあるため、`"command": "dupin"`も使えます。Claude Codeのすべてのプロジェクトに登録する場合は、次を実行します。

```sh
claude mcp add --scope user dupin -- dupin mcp
```

このサーバーは[`dupin`コマンド](./cli.md)と同じローカル制御ソケットを使う軽量クライアントです。ウィンドウを開かず、独自の状態も保持しません。エージェントのセッションごとに`dupin mcp`プロセスを起動します。

</details>

## 拡張機能ツール

`--workspace DIR`を指定して起動すると、そのフォルダー内のパッケージ向けに`ext_check`、`ext_run`、`ext_test`、`ext_render`を提供します。エージェントはランチャーを使わずにパッケージを作成・確認できます。`ext_render`はパネルをPNGに描画し、上記のスナップショットツールは保存済み結果を読み取ります。[テストと描画](./extension-testing.md#testing-and-rendering)を参照してください。

<details>
<summary>ツール、引数、設定例</summary>

```json
{
	"mcpServers": {
		"dupin": {
			"command": "dupin",
			"args": ["mcp", "--workspace", "extensions-src"]
		}
	}
}
```

| ツール       | 引数                         | 内容                                                                                                                                                |
| ------------ | ---------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ext_check`  | `package`                    | `dupin ext check`と同様に読み込みとコンパイルを行い、`id`、`name`、`version`、`keyword`を返します                                                   |
| `ext_run`    | `package`、`query`           | `dupin ext run --json`と同じように検索を実行します。ホストへの要求は`unavailable`として失敗します                                                   |
| `ext_test`   | `package`                    | `dupin ext test --json`と同じようにfixtureを再生してレポートを返します。fixtureは書き換えません                                                     |
| `ext_render` | `package`、`fixture`、`step` | fixtureのstep後にパネルを描画します。画像コンテンツとしてPNGと`step`、`width`、`height`、`scale`を返します。`fixture`はパッケージからの相対パスです |

`package`はworkspaceからの相対フォルダーです。`--workspace`がない場合はツールを表示せず、呼び出しも未知のツールとして扱います。

</details>

<details>
<summary>セキュリティの詳細</summary>

`..`、絶対パス、シンボリックリンクを使ってworkspace外を指す`package`パスは拒否します。ツールはビルド済みパッケージを使い、ビルド、パッケージマネージャー、スクリプトを実行せず、workspaceにも書き込みません。拡張機能コードはサンドボックス内のホストだけで動きます。ホストへの要求はfixtureの内容で返すか、応答しません。Dupinで許可したアクセス範囲は適用せず、macOSへのアクセスも要求しません。失敗時はJSON形式の診断（`code`、`file`、`field`、位置、`hint`）をツールエラーとして返します。

</details>

## エラー

ツールが失敗すると`isError: true`と理由を返し、エージェントが修正できるようにします。プロトコルの誤りはJSON-RPCエラーです。

<details>
<summary>ツールの失敗とJSON-RPCコード</summary>

| 失敗                                                         | 理由                      |
| ------------------------------------------------------------ | ------------------------- |
| Dupinが起動していない状態でランチャーのツールを呼び出す      | `Dupin is not running`    |
| 不明なIDで`read_snapshot`または`open_snapshot`を呼び出す     | `NotFound: snapshot`      |
| スナップショット読み込み中にスナップショットツールを呼び出す | `Busy: snapshots loading` |
| ユーザーが`pick`を閉じる                                     | `Cancelled`               |
| 受け付けない引数                                             | 問題の内容                |

| コード   | 対象                                            |
| -------- | ----------------------------------------------- |
| `-32700` | 無効なJSON                                      |
| `-32600` | 不正な要求、バッチ、または512 KiB超のメッセージ |
| `-32601` | 不明なメソッド                                  |
| `-32602` | 不明なツール、または不正な`tools/call`引数      |

</details>

<details>
<summary>同時実行とキャンセル</summary>

ツール呼び出しは並行して動くため、ユーザーの選択を待つ`pick`がほかの要求を止めることはありません。呼び出しをキャンセルすると（`notifications/cancelled`）、選択画面を閉じて応答を返しません。クライアントが標準入力を閉じた場合も、選択待ちの画面を閉じます。

</details>

## プロトコル

メッセージはJSON-RPC 2.0形式で、標準入力と標準出力に1行ずつ送ります。標準出力にはそれ以外を書き込みません。

<details>
<summary>メソッドとバージョン</summary>

`initialize`、`ping`、`tools/list`、`tools/call`を実装し、`notifications/initialized`と`notifications/cancelled`を受け付けます。`initialize`では、クライアントのプロトコルバージョンが2025-11-25、2025-06-18、2025-03-26、2024-11-05のいずれかならそのバージョンで応答し、それ以外は2025-11-25で応答します。

</details>
