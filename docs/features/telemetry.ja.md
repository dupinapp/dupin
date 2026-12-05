# 利用状況の送信

Dupinの公式リリース版は、1日に1回、匿名の小さな利用状況データを送信します。プロジェクトでは利用者数、macOSのバージョン、リリースがどれくらい早く使われ始めるかを確認できます。Dupinが説明を表示した後に有効になります。検索、起動、設定の内容は送信せず、スイッチ1つで無効にできます。

## すべて公開されています

内容をこのページだけで信頼する必要はありません。すべて公開されています。

- **クライアントのソース**：何をいつ送信するかは[`crates/dupin/src/telemetry.rs`](https://github.com/dupinapp/dupin/blob/main/crates/dupin/src/telemetry.rs)で確認できます。
- **サーバーのソース**：受信処理は同じリポジトリーの[`telemetry/`](https://github.com/dupinapp/dupin/tree/main/telemetry)にある小さなCloudflare Workerです。検証・保存の内容を確認できます。
- **公開統計**：[利用状況ダッシュボード](https://telemetry.dupin.app/)と[JSONエンドポイント](https://telemetry.dupin.app/v1/stats)で日ごとの集計を公開します。どちらも匿名IDは表示しません。
- **送信データの定義**：送るデータはRustの[`Ping`](https://github.com/dupinapp/dupin/blob/main/crates/dupin-telemetry/src/lib.rs)型で定義します。受信側の検証スキーマはこの定義から生成し、両者に違いがあるとCIで失敗します。そのため、記載のない項目をDupinが追加で送ることはできません。
- **ビルド**：リリース版は公開されているGitHub Actionsの[パッケージ作成ワークフロー](https://github.com/dupinapp/dupin/blob/main/.github/workflows/package.yml)でビルド、署名、公証を行います。開発者のMac上では作成しません。

## 送信するデータ

公式リリース版は、UTCで1日に最大1回、`https://telemetry.dupin.app/v1/ping`へ次のJSONを送ります。

```json
{
	"event": "dupin_daily_active",
	"anonymousId": "4fd4c40cb4140e0e8952ceb2b3502e07",
	"version": "0.4.0",
	"channel": "stable",
	"os": "macos 26",
	"arch": "aarch64"
}
```

| 項目 | 意味 |
| --- | --- |
| `event` | 常に`dupin_daily_active`です |
| `anonymousId` | Mac上で生成するランダムな128ビット値です。ハードウェアなどの情報から作らず、[暗号化ストレージ](./storage.md)に保存します |
| `version` | Dupinのバージョンです |
| `channel` | `stable`または`nightly`です |
| `os` | `macos`とmacOSのメジャーバージョンです |
| `arch` | CPUアーキテクチャーです |

送信するのは以上です。入力・検索した内容、開いたアプリ・ファイル・検索結果、拡張機能、スニペット、クリップボード、設定、ホットキー、Mac内のパスや名前は送りません。

送信はバックグラウンドスレッドで行います。パネル表示中やキー入力時には送りません。制限時間は10秒です。遅延または失敗したリクエストは破棄し、再試行しません。次の送信は翌日です。

## 保存するデータ

受信側は、上記6項目だけをCloudflare Analytics Engineのデータセットに書き込みます。IPアドレス、ヘッダー、リクエストのメタデータは保存せず、Workers Logsも無効です。Cloudflareは通信処理のため送信元IPアドレスを扱います。永続的なランダムIDにより、同じインストール環境を複数日にわたって数えられます。したがって、これは仮名化した測定データであり、追跡不能なデータではありません。

- **個別の送信データ**はAnalytics Engineの3か月の保存期間後に削除します。アカウント権限を持つメンテナーは照会できます。
- **日ごとの合計**は1日1回計算して保持します。その日のインストール数、直近7日と30日の数、プラットフォーム・バージョン・チャンネル別の数です。匿名IDは含みません。

## 公開ダッシュボード

[ダッシュボード](https://telemetry.dupin.app/)では、直近90日分までのUTC日ごと、週ごと、月ごとのアクティブなインストール数と、プラットフォーム・バージョン・チャンネル別の内訳を表示します。保存済みの日ごとの集計だけを読み取るため、閲覧しても個別データの読み取りや利用者数の加算は行いません。第三者のスクリプトやページ分析機能も読み込みません。

アクティブなインストール数は、対象期間に確認されたランダムIDの数です。人を確認した数ではありません。Macを複数台使う場合や、送信を無効にした後で再度有効にした場合は複数回として数えます。送信を無効にした環境、リクエストのブロック、送信失敗は少なく数えられます。内訳は日ごとに多い20グループを表示します。合計は00:15 UTC以降に生成され、データのない日は空欄になります。

## 初回の案内

Dupinが案内を表示する前にデータを送ることはありません。

- 初回起動時は、設定のウェルカム画面に**Anonymous usage ping**の行を表示します。送信内容の説明、**Details**（このページ）、無効にするスイッチがあります。
- 利用状況データの送信機能が追加される前からDupinを使っていた場合は、次にパネルを開いたときに一度だけ案内を表示します。

案内を表示した起動中は送信しないため、最初の送信前に無効にできます。次回以降は1日に最大1回送信します。

## 送信を無効にする

次のいずれかで無効にできます。起動中のDupinにはすぐ反映されます。

- **設定 → 一般 → 詳細 → Anonymous usage ping**：スイッチをオフにします。
- `config.toml`に設定します。

  ```toml
  telemetry = false
  ```

  Home Managerでは`programs.dupin.settings.telemetry = false;`を設定します。設定画面ではNixが管理する値として表示します。

- Dupinの起動中にターミナルで実行します。

  ```sh
  dupin telemetry disable
  dupin telemetry enable
  dupin telemetry status # または dupin telemetry。JSON形式は --json を追加します
  ```

  Settingsと同じ`telemetry`設定を変更します。`status`ではこのDupinが送信するかどうか、送信しない場合は理由を確認できます。

- Dupinの環境変数に`DUPIN_TELEMETRY_DISABLED=1`または`DO_NOT_TRACK=1`を設定します。空、`0`、`false`以外の値は無効化として扱います。設定画面ではスイッチをオフにし、無効化した環境変数を表示します。

設定をオフにすると保存済みの匿名IDを削除します。後で再び有効にすると、新しいインストールとして扱います。保存状態を読み取れない場合は送信しません。`telemetry`はMacごとの設定であり、[同期](./sync.md)の対象にはなりません。

## 送信しないビルド

収集サーバーのアドレスを組み込み、Developer IDで署名するのはリリースワークフローで作るビルドだけです（`nix build .#dupin-release`）。次のビルドにはアドレスがなく、何も送りません。

- Nixパッケージ（`nix build .#dupin`、`nix profile install`、Home Managerモジュール）。
- `cargo run`と`cargo build`。
- `just package`で自分で作成し、アドホック署名したアプリ。アドレスは含みますが、[アップデーター](./updates.md)と同様にDeveloper ID署名も確認します。

このようなビルドでは、設定画面の項目に「このビルドからは送信されません」と表示します。

## 設定

| キー | 既定値 | 意味 |
| --- | --- | --- |
| `telemetry` | `true` | 公式リリース版が匿名の利用状況データを1日に1回送るかどうか。ほかのビルドは送信しません |

| 環境変数 | 動作 |
| --- | --- |
| `DUPIN_TELEMETRY_DISABLED` | 空、`0`、`false`以外の値で送信を無効にします |
| `DO_NOT_TRACK` | `DO_NOT_TRACK`の慣例に従い、同じように無効にします |
