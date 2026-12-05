# `http` 機能

`dupin-extension-http` は、[拡張機能プラットフォームの設計](./design/extension-platform.md#capabilities-and-consent)にある拡張機能の `http` 機能をホスト側で実装します。ゲストの `http.fetch` は[broker bridge](./capability-broker.md#the-broker-bridge)経由で呼び出されます。bridge は許可が指定する1つの origin に範囲を限定し、レスポンスを2 MiBまでに制限します。許可を求めたり保存したりせず、どの拡張機能からのリクエストかも把握しません。同意、許可の取り消し、結果の受け渡しは broker が担当します。

## 拡張機能が宣言する内容

拡張機能は `package.json` の `dupin` キーに、HTTPS origin と各 origin で使う method を記述します。

```json
"capabilities": {
	"http": [
		{ "origin": "https://api.github.com", "methods": ["GET"] },
		{ "origin": "https://example.com:8443", "methods": ["GET", "POST"] }
	]
}
```

`HttpScope::from_manifest` が配列を読み込みます。origin は `https://host` と任意の port だけで構成します。path、query、ユーザー情報、ほかの scheme は指定できません。method は `GET`、`HEAD`、`POST`、`PUT`、`PATCH`、`DELETE`、`OPTIONS` です。未知のキーはエラーになります。broker はユーザーが許可した scope を渡します。許可範囲は宣言より狭い場合があります。

## fetch でできること

broker は worker thread で `HttpService::fetch(request, &scope, &cancel)` を呼び出します。`Response` または `HttpError` を返します。ゲストに渡すエラー object の `code()` は安定した値です。

| 確認項目          | ルール                                                                                                                                                                                                                                                                                                                                                        |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Scope             | 解決や送信を始める前に、リクエストの origin と method が許可された項目に完全一致する必要があります。不一致の場合は `out-of-scope` です                                                                                                                                                                                                                        |
| URL               | 絶対形式の ASCII `https` URL だけを許可します。ユーザー情報、バックスラッシュ、空白、末尾のドット、`127.1` や `0x7f.0.0.1` などの省略形式の数値ホストは拒否します。Dupin が検査したホストと curl が接続するホストを一致させるためです。不正な場合は `invalid-request` です                                                                                    |
| リダイレクト      | 最大5回まで許可し、各移動先を使用する method で scope と照合します。不一致は `redirect-out-of-scope` です。303 と、POST 後の301または302では、body を付けずに GET に切り替えます。別 origin へのリダイレクトではゲストの `Authorization` と `Cookie` を削除します                                                                                             |
| アドレス          | 各 hop の host 名を Dupin が解決し、すべてのアドレスが公開アドレスであることを確認します。loopback、private、carrier-grade NAT、link-local（cloud metadata を含む）、multicast、予約済みアドレス、それらを埋め込んだ IPv6 は拒否し、`blocked-address` を返します。curl は検査済みアドレスだけに接続するため、2回目の DNS 応答で接続先が変わることはありません |
| Private network   | 将来 LAN サービス向けの許可を追加するとき、`PrivateNetworks::Allow` は RFC 1918、carrier-grade NAT、IPv6 unique local address を許可します。loopback と link-local は引き続き拒否します                                                                                                                                                                       |
| 環境由来の状態    | Cookie、保存済み認証情報、`.curlrc`、`.netrc`、proxy 設定、環境変数をリクエストに引き継ぎません。User-Agent は Dupin の値です                                                                                                                                                                                                                                 |
| リクエスト header | 有効な token 名と、改行を含まず8 KiB以下の値を持つ header を最大64個送れます。`Host`、`Content-Length`、`Transfer-Encoding`、`Connection`、`Expect`、`Upgrade`、`TE`、`Trailer`、`Keep-Alive`、`Proxy-*` は transport が管理します。`User-Agent` は Dupin が設定します                                                                                        |
| レスポンス header | 名前を小文字にします。`Set-Cookie`、`Set-Cookie2`、hop-by-hop header を削除し、trailer は破棄します                                                                                                                                                                                                                                                           |
| キャンセル        | `CancelToken` をキャンセルすると、約20 ms以内に通信を停止して `cancelled` を返します。その後に完了しても結果を届けません                                                                                                                                                                                                                                      |

| 上限                       | 初期値 |
| -------------------------- | ------ |
| リダイレクトを含む合計時間 | 30秒   |
| 接続                       | 10秒   |
| リクエスト body            | 1 MiB  |
| レスポンス header          | 32 KiB |
| レスポンス body            | 8 MiB  |

broker は `Limits` を使って各上限を下げられます。body は stream として読み込み、上限を超えた時点で停止します（`headers-too-large`、`response-too-large`、`timeout`）。上限を超えるデータは buffer に保持しません。

`Response` には `status`、最終的な `url`、`redirected`、`headers`、body のバイト列が含まれます。`text()` は UTF-8 に変換し、`json()` は host 側で `serde_json` の nesting limit 内で JSON を解析します。ゲストは自分の heap 上でバイト列を解析せず、値を受け取ります。4xx や5xxの status はエラーではなくレスポンスです。

## 通信方式

Dupin は為替レートと更新の取得に `/usr/bin/curl` を使うため、この機能でも同じものを使います。バイナリーに TLS stack、HTTP client、証明書ストアを追加しません。各 hop では curl process を1つ起動し、`--disable`（`.curlrc` を無効化）、空の環境変数（proxy 変数なし）、`--proto =https`、リダイレクトを自動追跡しない設定、`--noproxy '*'`、`--globoff`、検査済みアドレスを固定する `--resolve` を指定します。

`--disable` 以外のオプションはすべて pipe 経由で curl に config file として渡します。リクエスト header と URL が process の引数一覧に表示され、同じユーザーのほかの process から読める状態になることを防ぐためです。curl はレスポンス header を専用 pipe に、body だけを stdout に書き込みます。chunked encoding の trailer が body に混ざらないようにします。Dupin は上限を適用するため status line と header を自分で解析し、trailer を破棄します。信頼する証明書はシステムのものです。

## テスト

テストでは loopback 上の通常の HTTP server に接続します。loopback と `http` origin にアクセスできるのは、固定 resolver も受け取る `#[cfg(test)]` の constructor 経由だけです。配布する service にはその機能はありません。
