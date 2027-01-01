# 試験的なクエリプロトコル

これは[プラグイン提案](plugin-design.ja.md)のうち、最初に実装した部分です。#6、#7、#96 で管理しています。安定版 SDK ではありません。機能の broker、streaming、form、状態の永続化は別の作業として残っています。

`dupin-plugin-protocol` は Serde だけに依存します。[ユーザー拡張機能](./features/extensions.ja.md)は items、views、actions を返します。拡張機能ホストは JavaScript 拡張機能の行をこの上限と照合し、`dupin ext run --json` は `results` outcome として出力します。以下の message envelope は、Dupin が実行しなくなった Wasm guest の wire format です。履歴にある calculator fixture は `experiments/plugin-protocol` で Wasm memory 経由の動作を確認していました。

## メッセージ

メッセージは `version: 1` を含む UTF-8 JSON です。未知の version、field、view kind、error code は拒否します。request ID と generation は不透明な文字列です。host の最大幅の counter を表すために、author が JSON number を使う必要はありません。

リクエストには `request_id`、`generation`、`command`、`query`、`limit`、任意の version 付き不透明な `state` が含まれます。push された view のリクエストには view ID の `view` と、push 時に渡された `context` も含まれます。`view` がないのに `context` がある場合は拒否します。view 外では両方を省略します。そのため、プロトコル初版からの変更はなく、その版で作られた guest も引き続き動きます。

レスポンスは両方の照合用 tag を返し、`kind` で分類する `outcome` を含みます。

- `results`：ID 付きの item と任意の state
- `detail`：push された view 全体を表す title、body、action descriptor。`view` を含むリクエストだけがこの形式で応答できます。
- `error`：定義済み error code と表示用 message

Item は安定した ID、view、action descriptor を持ちます。view kind は `text`（title と subtitle）、`detail`（title と body）、`pair`（source と result）です。text の subtitle は空にできます。action descriptor は ID、title、`kind` で分類された `effect` を持ちます。

- `copy` は空でない `text` を持ちます。
- `open_url` は host を含み、空白や制御文字のない `http` または `https` の `url` を持ちます。
- `push` は view ID、空でない title、任意の JSON `context` を持ちます。host に同じ guest のその view を検索させます。
- `run` は最大64 byte の `action` 名と、`context` と同じ上限の任意の JSON `data` を持ちます。ユーザーが選択すると、JavaScript guest の `actions[action]` を host に呼び出させます。

これ以外の effect はありません。action に実行コード、ネイティブ UI object、任意の OS 操作を含めることはできません。`run` が呼び出せるのは guest 自身の handler だけです。また、その呼び出しをユーザーが選択したものとして記録するのは guest ではなく host です。calculator fixture は action を出力しません。

host は decode 後に request と response の対応、および結果件数を検証します。1つの response 内で item ID は一意でなければならず、同じ item 内の action ID も一意でなければなりません。plugin の識別情報は wire message の外で割り当てます。guest が指定することはできません。対応関係の検証は、shell 側のキャンセルや現在の generation の検証に代わるものではありません。

## 上限

| 値                           |             上限 |
| ---------------------------- | ---------------: |
| encode 済み request          |           16 KiB |
| encode 済み response         |          256 KiB |
| query と pair source         |          各4 KiB |
| request／response の item 数 |              500 |
| ID と command                | 各128 UTF-8 byte |
| title と action label        | 各512 UTF-8 byte |
| subtitle と error message    |          各2 KiB |
| detail body                  |           64 KiB |
| pair result                  |           16 KiB |
| item あたりの action 数      |                8 |
| copy text                    |           16 KiB |
| URL                          | 2,048 UTF-8 byte |
| encode 済み不透明 state data |  8 KiB、depth 64 |
| encode 済み view context     |  4 KiB、depth 16 |
| View ID                      |   128 UTF-8 byte |

state schema version は正の値で、意味は各機能が定義します。depth は入れ子になった array と object を数え、1つの path 上で最大64個までです。state は解析済み JSON 値を保持します。`state.data` 内の object key が重複した場合は、最後の値を使います。型が決まっているプロトコル field の重複は拒否します。string の長さは UTF-8 byte 数で測り、ID に制御文字を含めることはできません。結果数の上限が0でも有効です。calculator はこの場合、評価する前に空の結果を返します。データは黙って切り詰めず、上限を超えた場合は拒否します。

JSON decode より前に入力 byte 数を検査します。escape によって string が長くなる場合も含め、上限付き writer で encode します。error には分類と静的な field 名だけを含めます。message の内容や JSON parser の error text は返しません。
