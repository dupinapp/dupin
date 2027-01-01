# 拡張機能

拡張機能自体は何も到達しません。必要なホスト サービスを `package.json` の `dupin` キーの `capabilities` で宣言し、パネルまたは [設定] → [拡張機能] で各スコープを許可します。

```json
"capabilities": {
	"http": [{ "origin": "https://api.github.com", "methods": ["GET"] }],
	"storage": { "quotaBytes": 1048576 }
}
```

| 能力                               | スコープ名                                     | 入力している間        | あなたが選択したアクションが必要です | macOS へのアクセス |
| ---------------------------------- | ---------------------------------------------- | --------------------- | ------------------------------------ | ------------------ |
| [`http`](#http)                    | `http:<origin>`                                | ゲットして向かう      | その他の方法                         |                    |
| [`files`](#files)                  | `files:<name>`                                 | 閲覧、リスト化        |                                      |                    |
| [`exec`](#exec)                    | `exec:<name>`, `script:<name>`                 | `background` profiles | 他のプログラムを実行する             |                    |
| [`storage`](#storage)              | `storage`, `storage:sync`                      | すべて                |                                      |                    |
| [`dictionary`](#dictionary)        | `dictionary`                                   | ルックアップ          |                                      |                    |
| [`calculator`](#calculator)        | `calculator`                                   | 評価中                |                                      |                    |
| [`snippets`](#snippets)            | `snippets`                                     |                       | スニペットの変更                     |                    |
| [`calendar`](#calendar)            | `calendar`                                     | 読書イベント          |                                      | カレンダー         |
| [`reminders`](#reminders)          | `reminders:read`, `reminders:complete`         | 読む                  | 一つ完成                             | リマインダー       |
| [`contacts`](#contacts)            | `contacts:read`                                | 読む                  |                                      | 連絡先             |
| [`windows`](#windows)              | `windows:read`, `windows:arrange`              | 読む                  | ウィンドウの移動                     | アクセシビリティ   |
| [`context`](#context)              | `context:frontmost`, `context:document`        | 読む                  |                                      |                    |
| [`apps`](#apps)                    | `apps:read`, `apps:control`                    | 読む                  | 隠れる、辞める                       |                    |
| [`audio`](#audio)                  | `audio:read`, `audio:control`                  | 読む                  | 選択、音量、ミュート                 |                    |
| [`bluetooth`](#bluetooth)          | `bluetooth:read`, `bluetooth:connect`          | 読む                  | 接続、切断                           | ブルートゥース     |
| [`clipboard`](#clipboard)          | `clipboard:read`, `:write`, `:watch`, `:paste` | 見てる                | 読む、書く、貼り付ける               | はい               |
| [`rows`, `query`](#rows-and-query) | `rows:<kind>`, `query`                         | フィルター            | 親切な行動                           |                    |

<details>
<summary>宣言されたすべての機能</summary>

```json
"capabilities": {
	"http": [{ "origin": "https://api.github.com", "methods": ["GET"] }],
	"files": { "notes": { "kind": "directory", "access": ["read", "list"] } },
	"exec": { "git-status": { "program": "/usr/bin/git", "args": ["-C", "{path}", "status"], "output": true, "background": true }, "@script:open-in-zed": {} },
	"storage": { "quotaBytes": 1048576, "retentionDays": 30 },
	"clipboard": ["read", "write", "watch", "paste"],
	"dictionary": ["lookup"],
	"calculator": ["evaluate"],
	"snippets": ["write"],
	"calendar": { "access": ["read"], "pastDays": 0, "futureDays": 30 },
	"contacts": ["read"],
	"windows": ["read", "arrange"],
	"context": ["frontmost", "document"],
	"apps": ["read", "control"],
	"audio": ["read", "control"],
	"bluetooth": ["read", "connect"],
	"reminders": { "access": ["read", "complete"], "completedDays": 7 },
	"rows": { "app": ["title"], "file": ["path"] },
	"query": ["read"]
}
```

クリップボードがバックグラウンドで実行されるのを監視します。 `windows:read` はディスプレイとフォーカスされたウィンドウをカバーします。 `storage` は、入力中にすべての作業を読み取り、書き込み、削除します。クリップボードの読み取りと監視には、Dupin が他のアプリからペーストできるようにするために macOS が必要です。貼り付けにはアクセシビリティが必要です。

</details>

## さらに質問する

Dupin はすべてのリクエストを宣言、許可されたバージョン、および選択と照合してチェックします。

- 宣言は拡張機能が取得できる最大のものです。その中の各項目は、それ自体で許可するスコープです。
- 機能を宣言する拡張機能が始まり、各スコープは次のように 1 回尋ねます: **Allow _Name_ to …?**、**Allow** および **Deny**。
- 範囲を拡大するアップデートで再度質問します。

[Permission](./permissions.ja.md#拡張機能) および [Capability Broker](../capability-broker.ja.md) には完全なルールがあります。

<details>
<summary>ルール全文</summary>

- ** 拡張子が取得できるのは宣言だけです。** 不正な形式、不明な点、または範囲外のものは、`dupin.capabilities.http[0].origin` などのフィールドに名前を付ける診断でパッケージを拒否します。
- **各項目は、単独で許可するスコープです**: 1 つの起点、1 つの名前付きフォルダ、1 つのプロファイル。その名前 (例: `http:https://api.github.com`、`files:notes`、`exec:git-status`、`script:open-in-zed`、`storage`、`clipboard:read`、`dictionary`、`calculator`、`snippets`、`calendar`、`contacts:read`、 `windows:arrange`、`context:document`、`rows:file`、または `query` は、設定および許可ファイルでエラーと呼ばれるものです。
- **始まります。** 機能を宣言する拡張機能が始まります。オフ時の最初のリクエストは `disabled` で失敗し、パネルは失敗の代わりに **Turn on _Name_?** を表示します。 <kbd>↩</kbd>でオンになります。これをオンにしても何も許可されません。
- **各scopeは個別に一度確認します。** 未決定scopeのrequestは `needs-consent` で失敗し、拡張機能の行の上に **Allow _Name_ to …?** を表示します。<kbd>↩</kbd>で**Allow**、<kbd>⌘K</kbd>で**Deny**を選べます。macOS accessが必要な場合は<kbd>↩</kbd>に**Request Access**を表示します。pathを選ぶfiles／exec scopeは<kbd>↩</kbd>でSettingsを開きます。キー操作の一覧は下の[パネルでの回答](#answering-in-the-panel)を参照してください。
- **リクエストは通話とともに終了します。** 応答、失敗、キャンセル、または時間切れによって通話が終了しても実行中のリクエストは、何も尋ねず、何も保存せず、何も実行せず、内線が見たことのない質問は取り消されます。
- **選択肢はバージョンに属します。** `package.json`または任意のモジュールへの変更は、別のリビジョンです。範囲を広げないことを宣言したものは選択を保持し、範囲を広げるものは再度尋ね、削除したものはそれを忘れます。

</details>

<details>
<summary>パネルでの回答</summary>

| 行                                                                              | <kbd>↩</kbd>                      | <kbd>⌘↩</kbd>  | <kbd>⌘K</kbd> also lists |
| ------------------------------------------------------------------------------- | --------------------------------- | -------------- | ------------------------ |
| **_Name_ をオンにしますか?**                                                    | **オンにする**                    | **設定を開く** |                          |
| **_Name_ に…を許可しますか?**                                                   | **許可する**                      | **設定を開く** | **拒否**                 |
| **パスを選択したファイルまたは実行スコープに対して、_Name_ に …?** を許可します | **設定を開く**                    |                | **拒否**                 |
| **macOS が Dupin にアクセスを許可していない場合、_Name_ に …?** を許可します    | **アクセスをリクエスト**          | **設定を開く** | **拒否**                 |
| **_Name_ さんが失敗しました**                                                   | **設定を開く**                    |                |                          |
| **_Name_ は実行中にアクセスが変更されたため失敗しました**                       | 何もない;もう一度入力してください |                |                          |

設定で許可するまでスコープが取り消されるため、**拒否**は<kbd>↩</kbd>または<kbd>⌘↩</kbd>には設定されません。キーワードに内線番号の質問が表示されている間、その **failed** 行は非表示になります。失敗はまだログに記録されています。

</details>

<details>
<summary>許可、拒否、取り消し</summary>

[設定] → [内線番号] では、待機中のリクエストを持つ内線番号が **待機中**としてマークされます。これを選択すると、パネルと同じリクエストと、それが許可されているかどうか (**Allow**、**Revoke**、**Request Access**) とともに宣言されているすべてのスコープが表示されます。拡張子が指定していないファイル、フォルダー、またはプログラムのファイルまたは実行スコープは、[設定] から選択して許可されます。パネルで **許可** または **オンにする** を選択すると、検索が再度実行されるため、入力しなくても内線番号の行または次の質問が表示されます。アクションを再度実行することはありません。設定で許可しても何も実行されません。拡張機能を再度使用してください。 **拒否**は、設定で許可するまでスコープを取り消します。

スコープの取り消しや拡張機能のオフはすぐに有効になります。実行中のリクエストは終了しますが、その結果は削除され、クエリの行も一緒に削除され、再度許可しても元に戻りません。

</details>

<details>
<summary>選択したアクションが必要なもの</summary>

入力中、拡張機能は、GET および HEAD、ファイル、辞書、電卓、カレンダー、リマインダー、連絡先、ディスプレイとフォーカスされたウィンドウ、使用していたアプリとファイル、独自の `storage`、含まれる書き込み、およびバックグラウンドでの実行をプロファイルで許可したプログラムなど、読み取りを許可した内容を使用する場合があります。他の HTTP メソッド、他のプログラムやスクリプト、クリップボードからの読み取り、書き込み、貼り付け、ウィンドウの移動、リマインダーの入力、スニペットの変更には、選択したアクションが必要です。 Dupin は、拡張子ではなく、クエリ、イベント、またはあなたのアクションのどれであるかを示します。

</details>

<details>
<summary>macOS アクセス</summary>

カレンダー、リマインダー、連絡先、クリップボードの読み取りや閲覧、貼り付け、Windows、Bluetooth デバイスにも macOS アクセスが必要です。 Dupin は、起動時、設定を開いたとき、リロード時、拡張機能の実行中など、macOS 自体に質問することはありません。出荷時にバンドルされた拡張機能をオンにすると、その機能がオンになり、その許可に必要なものが要求されます。他の拡張機能をオンにしても、尋ねられることはありません。それを必要とするリクエストは、`needs-consent` および `permission` が設定されていると失敗し、パネルまたは設定で **アクセスのリクエスト** が macOS に一度要求されます。

</details>

## エラー

失敗したリクエストは、`needs-consent`、`needs-activation`、`out-of-scope` など、拡張子が `code` で分岐できる `DupinError` で拒否されます。

```js
if (error instanceof DupinError && error.code === 'needs-consent')
	return { type: 'toast', text: `Allow ${error.description} first` };
```

<details>
<summary>すべてのコードと例</summary>

`scope`、`description`、および `permission` は、どのような同意が欠けているかを示します。

```js
import { clipboard, DupinError } from 'dupin';

export const actions = {
	async paste() {
		try {
			return { type: 'toast', text: (await clipboard.readText()) ?? 'Nothing to paste' };
		} catch (error) {
			if (error instanceof DupinError && error.code === 'needs-consent') {
				return { type: 'toast', text: `Allow ${error.description} first` };
			}
			throw error;
		}
	},
};
```

| `code`             | 意味                                                                                                                                                    |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `needs-consent`    | スコープを許可していないか、アップデートによりスコープが拡大されたか、または macOS が要求されていません。デュパンは要求を示します。                     |
| `needs-activation` | これを実行できるのは、選択したアクションのみです。                                                                                                      |
| `disabled`         | 拡張機能がオフになっています。                                                                                                                          |
| `revoked`          | スコープが取り消されたか、リクエストの実行中にそのアクセスが変更され、結果が削除されました。                                                            |
| `denied`           | 宣言された構成はスコープを拒否します。                                                                                                                  |
| `os-denied`        | macOS がアクセスを拒否または制限します。システム設定 → プライバシーとセキュリティで変更します。                                                         |
| `undeclared`       | パッケージは、リストされていないオリジンなどのスコープを宣言しません。                                                                                  |
| `out-of-scope`     | 要求は宣言を超えています。別のメソッド、ファイル アクセス、より広いカレンダー ウィンドウ、またはすべてのディスプレイからのウィンドウ フレームなどです。 |
| `quota-exceeded`   | ストレージへの書き込みは、宣言されたクォータを超えてしまいます。                                                                                        |
| `invalid`          | 引数の形式が正しくないか、範囲外です。                                                                                                                  |
| `too-many-calls`   | 16 を超えるリクエストが一度に待機するか、1 つの呼び出しで 256 を超えるリクエストが行われます。                                                          |
| `too-large`        | リクエストまたはその結果が Dupin のパス (出力 2 MiB、戻り 4 MiB) より大きい。                                                                           |
| `unavailable`      | No service answers here, as in `dupin ext run`, or this build has none for the capability yet.                                                          |
| サービスのコード   | Such as `not-found`, `timeout`, `blocked-address` or `failed`, with the service's message.                                                              |

リクエストは呼び出しの期限に対してカウントされます。入力時間は 2 秒、アクションの場合は 30 秒です。

</details>

<a id="http"></a>

## HTTP

`"http": [{ "origin": "https://api.github.com", "methods": ["GET"] }]` は、最大 32 の HTTPS オリジンをそれぞれメソッドとともに宣言します。 `http.fetch(url, { method, headers, body })` がそれらを呼び出します。

```js
const response = await http.fetch(
	`https://api.github.com/search/repositories?q=${encodeURIComponent(query)}`,
);
```

<details>
<summary>対応、制限および例</summary>

`http.fetch` は、`ok`、`status`、`url`、`redirected`、`headers`（小文字の名前、Cookie なし）、`truncated`、`text()`、`json()` を含む応答を返します。

```js
import { http } from 'dupin';

export async function search(query) {
	const response = await http.fetch(
		`https://api.github.com/search/repositories?q=${encodeURIComponent(query)}`,
		{
			headers: { accept: 'application/vnd.github+json' },
		},
	);
	if (!response.ok) throw new Error(`GitHub returned ${response.status}`);
	const { items } = await response.json();
	return items.slice(0, 10).map((repo) => ({ title: repo.full_name, url: repo.html_url }));
}
```

| 限界               | 価値                    |
| ------------------ | ----------------------- |
| リクエストヘッダー | 64                      |
| リクエストボディ   | 1 MiB                   |
| 応答               | 2 MiB, then `truncated` |

Dupin は Cookie や独自の資格情報を送信せず、許可の発信元にのみ接続し、許可内でのみリダイレクトに従い、プライベート アドレスや予約済みアドレスを拒否します。

</details>

<a id="files"></a>

## ファイル

`"files": { "notes": { "kind": "directory", "access": ["read", "list"] } }` は名前付きスコープを宣言します。スコープで `path` という名前が付いている場合を除き、設定で許可するときにファイルまたはフォルダを選択します。

| 関数                          | 返品                                                |
| ----------------------------- | --------------------------------------------------- |
| `files.list(scope, path?)`    | Entries with `name`, `kind`, `size` and a `handle`  |
| `files.readText(scope, path)` | ファイルのテキスト                                  |
| `files.read(scope, path)`     | The text, its `size` and whether it was `truncated` |
| `files.root(scope)`           | ファイルまたはフォルダーの絶対パス                  |

<details>
<summary>名前、パスおよび例</summary>

ファイルスコープの名前は、小文字、数字、`-` および `_` です。パスは `/` のスコープに対して相対的であり、[ファイル機能](../extension-capabilities.ja.md#files) でパスがどのようにチェックされるかを説明します。

`"path": "~/src"` はフォルダまたはファイルに絶対またはホーム フォルダの下の名前を付けるため、スコープを許可すると、選択せずにそこにバインドされ、同意が表示されます: **Allow _Name_ to list thefolder ~/src?** そのようなスコープを決定しておらず、フォルダがこの Mac 上に存在しない場合、リクエストは `not-found` で失敗し、何も尋ねないため、拡張機能は可能性のあるいくつかのフォルダに名前を付けて質問することができます。あなたのことだけ。 `files.root(scope)` はスコープの許可を必要とし、スコープがバインドされている場所を返すため、拡張機能は Reveal などの Dupin のアクションや独自のプログラムにリストされているものに名前を付けることができます。

```js
import { files } from 'dupin';

export async function search(query) {
	const notes = await files.list('notes');
	return notes
		.filter((entry) => entry.kind === 'file' && entry.name.includes(query))
		.map((entry) => ({ title: entry.name }));
}
```

</details>

<a id="exec"></a>

## 実行

`"exec"` は、それぞれが引数テンプレートである名前付きプロファイルを宣言するか、[スクリプト コマンド](./scripts.ja.md). `exec.run(profile, inputs)` は、プロファイルで `background` が宣言されていない限り、アクション内でのみ 1 つを実行します。プロファイルで `program` という名前が付けられていない限り、許可するときにプログラムを選択することになります。

<details>
<summary>プロフィール、結果および例</summary>

各プロファイルの `{input}` プレースホルダーには 1 行のテキストが入ります。スクリプトを選択する必要はありません。 `output: true` は stdout と stderr の受信を要求し、`sshAgent: true` はプログラムにあなたの `SSH_AUTH_SOCK` を渡し、`ssh` がエージェントのキーを使用できるようにします。拡張機能はソケットやキーを決して認識しません。 `exec.run` は `code`、`signal`、`timedOut` を返し、出力が許可されている場合は `stdout`、`stderr`、および `truncated` を返します。コマンドは、それを実行した呼び出しが開始される前にタイムアウトするため、遅いコマンドは `timedOut` で終了し、呼び出しは続行されます。

| プロフィールフィールド | 意味                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `args`                 | 必須。引数のテンプレート。                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `output`               | stdout と stderr を受信するように要求します。                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `program`              | The program's absolute path, such as `/usr/bin/git`. Allowing the profile binds it to that program without a pick, and consent names it. Leave it out for a program that each Mac installs somewhere else, such as one from Homebrew or Nix, so you pick it when you allow the profile: an app has no `PATH` of yours to find it on, and the profile runs with `PATH=/usr/bin:/bin:/usr/sbin:/sbin`. The bundled [Repositories](./repo.ja.md) asks for ghq this way. |
| `background`           | The profile may run while you type, in `items` and in event handlers, not only in an action you chose. Consent says so: **…, even while you type and without an action you chose**. Declaring it later is a wider scope, which asks again.                                                                                                                                                                                                                           |
| `outputBytes`          | With `output`, the most of each stream it receives: 1 byte to 1 MiB, 64 KiB without it. Declaring more later asks again.                                                                                                                                                                                                                                                                                                                                             |
| `sshAgent`             | Hands the program your `SSH_AUTH_SOCK`, so `ssh` can use your agent's keys; the extension never sees the socket or the keys.                                                                                                                                                                                                                                                                                                                                         |

```js
import { exec } from 'dupin';

export const actions = {
	async status({ path }) {
		const result = await exec.run('git-status', { path });
		return {
			type: 'toast',
			text: result.code === 0 ? result.stdout.trim() || 'Clean' : `git exited ${result.code}`,
		};
	},
};
```

プログラムとスクリプトは、[実行機能](../extension-capabilities.ja.md#exec)で説明されているように、シェルを使用せずに独自のアクセス権で実行されます。同意は、プログラムとすべての引数を引用符で囲んで完全に示します。プロファイルは選択しなくても実行されるため、`git status` などの読み取りプロファイルに対してのみ `background` を宣言します。引数には制御文字や非表示の書式設定文字を含めることはできません。これにより、同意が表示される内容が非表示になったり、順序が変更されたりする可能性があります。

</details>

<a id="storage"></a>

## ストレージ

`"storage": { "quotaBytes": 1048576, "retentionDays": 30 }` は、パッケージに独自の暗号化されたストア、つまり、保持する BLOB (画像などのバイト文字列) を含む JSON のレコードを与えます。

```js
const record = await storage.put({ title: 'Cover' }, { blobs: [thumbnail] });
const { records, next } = await storage.list({ limit: 20 });
```

> [!NOTE]
> `storage`を取り消してもデータは保持されるため、再度許可するとデータが見つかります。 `dupin ext remove`で削除します。

`"sync": true` の場合、パッケージは `storage:sync` も要求します。これにより、保存されている内容が暗号化されて [sync](./sync.ja.md) フォルダと他の Mac にコピーされます。

<details>
<summary>同期しています</summary>

`"storage": { "quotaBytes": …, "sync": true }` を宣言するパッケージは `storage:sync` も要求します。これは、「保存されているものを暗号化して同期フォルダと他の Mac にコピーする」と示されています。 [sync](./sync.ja.md)がオンになっている間、Mac 上で許可されます。その名前空間はボールト キーの下に封印され、パッケージの Git ソースと名前から取得した名前でキーの後の書き込みが優先されるため、2 台の Mac 上の同じパッケージがレコードを共有します。

これは各 Mac に個別に付与されます。フォルダーからコピーされたパッケージ、Nix で宣言されたパッケージ、またはバンドルされたパッケージには、別の Mac と共有される名前がなく、ストレージが同期されることはありません。これを取り消すか、同期をオフにすると、パッケージがここに保存されている内容が保持され、同期がすぐに停止されます。そのファイルは、同期する他の Mac に引き継がれると、フォルダーから残ります。

</details>

<details>
<summary>関数と宣言</summary>

許可すると、入力中、アクション中、イベント ハンドラー内で機能します。

| 関数                        | する                                                                                                                                            |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `put(data, { blobs, key })` | Stores a record and returns it: `{ id, createdAt, data, blobs: [{ handle, size }] }`. With `key`, it replaces the record stored under that key. |
| `get(id)`                   | The record, or `undefined`.                                                                                                                     |
| `list({ before, limit })`   | Up to `limit` records (50 by default, 200 at most) older than `before`, newest first, and `next` to pass as `before` for the following page.    |
| `readBlob(handle)`          | The blob's bytes as a `Uint8Array`, while a record still carries it.                                                                            |
| `delete(id)`, `clear()`     | 1 つのレコード、またはすべてのレコードを削除します。 BLOB は、それを保持する最後のレコードに付属します。                                        |
| `usage()`                   | `{ entries, bytes, quotaBytes, retentionDays }`.                                                                                                |

| 宣言            | 範囲      | 意味                                                                       |
| --------------- | --------- | -------------------------------------------------------------------------- |
| `quotaBytes`    | 最大64MiB | パッケージに保存できるレコードは最大でも 10,000 件です。                   |
| `retentionDays` | 1～3,650  | これより古いレコードは削除されます。これがないと、削除されるまで残ります。 |
| `sync`          | `true`    | Also asks for `storage:sync`; see Syncing it above.                        |

```js
import { storage } from 'dupin';

const thumbnail = new Uint8Array([0x89, 0x50, 0x4e, 0x47]);
const record = await storage.put({ title: 'Cover' }, { blobs: [thumbnail] });
const { records, next } = await storage.list({ limit: 20 });
const bytes = await storage.readBlob(record.blobs[0].handle);
```

</details>

<details>
<summary>レコードと BLOB</summary>

- Blob は、型付き配列、`ArrayBuffer`、または最新の [クリップボード変更](./extension-api.ja.md#イベント)の `blob` トークンです。
- A `key`は最大256バイトです。その下に保存されているレコードは置き換えられ、その ID とリストは最新のものとして維持されます。
- A `list` ページも、JSON の 2 MiB より前で終了します。
- レコード ID と BLOB ハンドルは不透明な文字列です。 ID はランダムであるため、レコードがいつ保存されたかによって並べ替えられることはありません。 `list` がその命令を出します。
- 2 回保存された同じ BLOB は 1 回保持され、1 回カウントされます。
- 書き込み、読み取り、削除にはすべて許可が必要です。あなたが選択したアクションは必要ありません。

</details>

<details>
<summary>限界</summary>

レコードの JSON と拡張機能が送信する BLOB は合わせて最大 1 MiB で、最大 16 個の BLOB です。大きいものは `too-large` で失敗します。トークンによって保存されるクリップボード イメージは最大 32 MiB まで追加される可能性がありますが、`readBlob` が拡張子に渡すのは最大 4 MiB です。パッケージには、合計で最大 10,000 件のレコードと `quotaBytes` が保存されます。適合しない `put` は `quota-exceeded` で失敗し、何も削除されません。 Dupin はルームのチェックと書き込みを 1 つのステップで行うため、同時に行われた書き込みが同時にクォータを通過することはできません。クォータまたは保存期間を下げる更新では、適合しなくなった最も古いレコードが削除されます。

</details>

<details>
<summary>どこに存在し、いつ削除されるか</summary>

各パッケージには独自の [`dupin-storage`](./storage.ja.md) 名前空間があり、パッケージ ID とインストール元のハッシュによって名前が付けられます。そのため、パッケージは他のデータ、ネイティブ機能のデータ、またはコピーしたバンドル パッケージのデータを読み取りません。すべてはキーチェーン内のデータキーで封印されます。

設定またはパネルで `storage` を取り消すと、すべてのリクエストが一度に停止され、パッケージに保存されている内容が保持されるため、再度許可するとそれが見つかります。 「設定」→「拡張機能」のスコープの横に「1」「データの削除」「2」が表示されます。 `dupin ext remove` はパッケージのデータを削除し、実行中の Dupin にデータが開いているかどうかを尋ねます。名前空間はパッケージ名の後に続くため、インストールされていない名前の `dupin ext install` は、その名前の以前のパッケージが残した内容も削除し、そのデータが削除できない間はインストールされません。

</details>

<a id="dictionary"></a>

## 辞書

`"dictionary": ["lookup"]` を使用すると、入力中に [辞書 ](./dictionary.ja.md) の設定でオンになっている辞書で用語を検索できます。 macOS の許可は必要ありません。

<details>
<summary>検索によって返される内容</summary>

`dictionary.lookup(term)` は最大 200 文字の用語を取り、最大 8 つのエントリを返します。各エントリは辞書が記述したとおり (`text`)、バンドルされた辞書が示すようにレイアウトされ (`markdown`、項目の `detail` に対応)、構造として次のようになります。

```json
{
	"headword": "run",
	"dictionary": null,
	"pronunciation": "rʌn",
	"text": "run | rʌn | verb (runs, running; past ran; past participle run) 1 [no object] move on foot faster than walking: she ran to the station. • (of a machine) operate: the engine runs on diesel. ORIGIN Old English rinnan.",
	"markdown": "### Verb\n\n\\(runs\\, running\\; past ran\\; past participle run\\)\n\n1. \\[no object\\] move on foot faster than walking: *she ran to the station\\.*\n   - \\(of a machine\\) operate: *the engine runs on diesel\\.*\n\n## Origin\n\nOld English rinnan\\.",
	"groups": [
		{
			"partOfSpeech": "Verb",
			"note": "(runs, running; past ran; past participle run)",
			"senses": [
				{
					"definition": "[no object] move on foot faster than walking",
					"examples": ["she ran to the station"],
					"senses": [
						{
							"definition": "(of a machine) operate",
							"examples": ["the engine runs on diesel."],
							"senses": []
						}
					]
				}
			]
		}
	],
	"sections": [{ "title": "Origin", "text": "Old English rinnan." }],
	"truncated": false
}
```

レイアウトが認識しないテキストは、センスの `definition` またはグループの `note` およびマークダウンに段落として残るため、何も失われません。エントリは、最大 16 KiB の `text`、32 KiB の `markdown`、32 のグループ、それぞれ 16 の例と 1 レベルのサブセンスを含む 64 のセンス、および 16 のセクションを保持し、各構造化テキストは 4 KiB にカットされます。 `truncated` は、何かがカットされたかどうかを示します。 macOS では、エントリがどの辞書から来たのかを示さないため、`dictionary` は `null` になります。

</details>

<a id="calculator"></a>

## 電卓

`"calculator": ["evaluate"]` を使用すると、バンドルされている [Calculator](./calculator.ja.md) が使用する電卓を使用して入力している間に、拡張機能が計算を行うことができます。 macOS の許可は必要なく、Dupin の外部には何も届きません。

```js
const answer = await calculator.evaluate('5 km to mi'); // { result: 'approx. 3.1068559612 mi', … }
```

<details>
<summary>答えと拒否内容</summary>

```js
const answer = await calculator.evaluate('5 km to mi');
// { result: 'approx. 3.1068559612 mi', number: '3.1068559612',
//   parts: [{ kind: 'ident', text: 'approx. ' }, { kind: 'number', text: '3.1068559612' }, { kind: 'ident', text: ' mi' }] }
```

`calculator.evaluate(expression)` は 1 行に最大 512 バイトを使用し、50 ミリ秒以内に応答します。応答しない場合は `null` になります。 `parts` は、数字、`ident` (単位と通貨、その横にスペース)、その他の順序で答えます。

空の式、長い式、または改行または別の制御文字を含む式は、何も処理される前に `invalid` で失敗します。バランスが取れていない括弧、またはネストの深さが 17 を超えている括弧、文字、数字、スペース、`+ - − * × / ÷ ∕ ^ % ! . , _ °`、括弧および `$ € £ ¥ ₺` 以外の文字、エラー、または 256 バイトを超える応答については、`null` と応答します。

</details>

<details>
<summary>通貨</summary>

設定 → 検索で[通貨換算](#currency)が有効な場合、Dupinが取得する欧州中央銀行の参照レートを通貨単位として使えます。この計算結果には `exchange` が含まれます。

| `exchange`                                  | 手段                                                                                                   |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `{ status: 'ok', date, stale, currencies }` | レートの日付、Dupin が過去 12 時間以内にレートを更新できなかったかどうか、およびレートが保有する通貨。 |
| `{ status: 'unavailable' }`                 | Dupin にはまだ金利がありません。                                                                       |
| `{ status: 'missing', currency }`           | 銀行はその通貨を引用していません。                                                                     |

最後の 2 つのどちらでも、`result` はプレースホルダー レートで計算されたため、表示されません。

</details>

<a id="snippets"></a>

## スニペット

`"snippets": ["write"]` では、選択したアクションまたは送信したフォームからのみ、Dupin に保存した [スニペット](./snippets.ja.md) を `snippets.save` および `snippets.delete` で変更できます。それらを読み取ることも、`config.toml` にタッチすることもできません。

<details>
<summary>機能、確認および同意</summary>

検索、表示、またはイベント ハンドラーを試行すると、`needs-activation` で失敗します。

```js
export const actions = {
	async save(values, ctx) {
		const problems = await snippets.save(values, { replaces: ctx.state?.keyword ?? null });
		if (Object.keys(problems).length > 0) return { type: 'fieldErrors', errors: { ...problems } };
		return { type: 'pop', toast: 'Saved' };
	},
};
```

| 関数                                                   | する                                                                                                                                            |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `snippets.save({ keyword, name, text }, { replaces })` | Stores a snippet in place of the stored one keyed `replaces`, or as a new one without it; resolves to what is wrong by field, `{}` once stored. |
| `snippets.delete(keyword)`                             | 保存されたスニペットを削除し、スニペットがあったかどうかを解決します。                                                                          |

Dupin がスニペット用に出荷するパッケージには、その設定としてスニペットが渡されますが、他のパッケージには渡されません。出荷されたパッケージには最初からスコープが含まれています。他のパッケージには、その編集コピーが含まれており、同意行 ** に記載されているように、Dupin** に保存したスニペットを追加、変更、削除するよう求められます。

Dupin は、[Snippets](./snippets.ja.md#設定) の説明どおりにスニペットをチェックします。ストレージまたは `config.toml` に他のスニペットにないキーワード、名前またはなし、テキスト、および Dupin の制限です。保存されたスニペットを指定しない `replaces` は `keyword` では拒否されるため、パッケージは `config.toml` スニペットを保存されたスニペットとして編集できません。チェックを行う前に、1 KiB を超えるキーワード、名前、または `replaces`、128 KiB を超えるテキスト、または間違ったタイプのフィールドは `invalid` で失敗します。

</details>

<a id="calendar"></a>

## カレンダー

`"calendar": { "access": ["read"], "pastDays": 1, "futureDays": 30 }` は、今日を基準に指定した日数のイベントを `calendar.events({ from, to, query, limit, order })` で読み取ります。macOS Calendarへのアクセスが必要で、[Request Access](#macos-access)から要求できます。

```js
const events = await calendar.events({ from: now, to: tomorrow });
```

<details>
<summary>オプションと例</summary>

同梱の[カレンダー検索](./calendar.ja.md)はこのように書かれています。

```js
import { calendar } from 'dupin';

export async function search() {
	const now = new Date();
	const tomorrow = new Date(now.getTime() + 864e5);
	const events = await calendar.events({ from: now, to: tomorrow });
	return events.map((event) => ({
		title: event.title,
		subtitle: `${event.start} · ${event.calendar.name}`,
	}));
}
```

| `calendar.events` option | 価値                                                                                                                                                  |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `from`, `to`             | A `Date`, an ISO 8601 string or JavaScript milliseconds; `to` is exclusive. Wider than the declared days is `out-of-scope`, not quietly narrowed.     |
| `query`                  | 最大 200 文字: タイトルまたは場所にすべての単語が含まれるイベントのみ (順序や大文字小文字は関係ありません)。                                          |
| `limit`                  | イベントは最大 500 件、デフォルトでは 100 件です。                                                                                                    |
| `order`                  | Earliest start first, the limit keeping the earliest; `order: 'latest'` for latest first, keeping the latest, as a read of past events wants.         |
| `joinable`               | `true` for only the timed events with a `meeting`, the one whose start is nearest `from` first, picked before the limit applies, in place of `order`. |

`query` を指定すると、検索では一致する内線番号のみが送信されます。

</details>

<details>
<summary>イベント</summary>

`start` および `end` は UTC の ISO 8601 です。

```json
{
	"id": "7F3C…:1795431600000",
	"title": "Design review",
	"start": "2026-11-24T10:00:00.000Z",
	"end": "2026-11-24T11:00:00.000Z",
	"allDay": false,
	"calendar": { "name": "Work", "color": "#1badf8" },
	"location": "Meeting room",
	"url": null,
	"link": "ical://ekevent/20261124T100000Z/7F3C…?method=show&options=more",
	"meeting": { "provider": "Google Meet", "join": "held://12" },
	"labels": {
		"day": "Tuesday 24 November",
		"time": "10:00 – 11:00",
		"dates": "24 Nov, 10:00 – 11:00"
	}
}
```

- `id` は、定期的なイベントの 1 つの発生に名前を付けます。
- `color` は、sRGB でのカレンダーの色です。
- タイトルは 1 行で最大 512 バイトなので、そのまま行の `title` に収まります。場所と名前は 1 KiB にカットされます。
- `url` は、カレンダーにイベント自体のリンクがある場合、そのリンクです。
- `link`は、カレンダー内の発生を示します。行の`url`または`search`の[`open`アクション](./extension-api.ja.md#アクション)、またはそれを読み取るビューとして指定します。返された呼び出しで読み取られなかったリンク、または `items()` カタログ内のリンクは、`invalid-url` で応答に失敗します。
- `meeting` はイベントのビデオ会議情報、または `null` です。DupinはイベントのURL、場所、メモからGoogle Meet、Zoom、Microsoft Teams、FaceTime、Webexのリンクを検出します。会議メモやリンクはextensionには渡しません。Dupinはquery照合前に `title`、`url`、`location` からリンクを抽出します。`provider`はサービス名、`join`は[検出したリンク](#calendar)です。`open`を指定すると、ユーザーが選んだときにDupinがリンクを開きます。抽出対象は各サービスの公式ドメインのみです。それ以外のリンクや、リンクの隣に書かれたpasscodeはCalendarに残ります。
- ゲストには`Intl`がないため、`labels`にはこのMacのロケールとタイムゾーンが書き込むイベントの日付が含まれます。`day`平日と開始日、`time`その時間のみ、または1日以内の場合は`All day`、それ以外の場合は`null`、および`dates` その日付と時刻には、今年でない場合は年が表示されます。

</details>

<a id="reminders"></a>

## リマインダー

`"reminders": { "access": ["read", "complete"], "completedDays": 7 }` では、まだ完了していないリマインダーと、今日および `completedDays` - 1 日前に完了したリマインダーを `reminders.list({ query, completedDays, limit })` で読み上げ、選択したアクションから完了したリマインダーを `reminders.complete(id)` でマークできます。 `completedDays` を使用しないと、既読のリマインダーは完了しません。どちらも macOS リマインダーへのアクセスを必要としますが、これを要求するのは「5」「アクセスのリクエスト」 -6「」のみです。 [リマインダーの例](../../examples/extensions/reminders)はこのように書かれています。

```js
const open = await reminders.list(); // not yet completed, soonest due first
const found = await reminders.complete(open[0].id); // true, or false when no reminder has that ID
```

<details>
<summary>オプション、順序、アクションが必要なもの</summary>

| `reminders.list` option | 価値                                                                                                                                 |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `query`                 | 最大 200 文字: タイトルまたはリストにすべての単語が含まれるリマインダーのみ (順序や大文字小文字は関係ありません)。                   |
| `completedDays`         | Also those completed today and the days before it, up to the declared `completedDays`; more is `out-of-scope`, not quietly narrowed. |
| `limit`                 | リマインダーは最大 500 件で、これがデフォルトでもあります。                                                                          |

まだ完了していないリマインダーが最初に表示され、期限が最も早いものが最初に表示され、優先順位に従って同時に期限が設定されたものと、その後に期限のないリマインダーが表示されます。次に完了したもの、最後に完了したものが最初になります。入力中にリストが実行される場合があります。 `reminders.complete(id)` には、選択したアクションが必要です。すでに完了したものについても `true` に解決され、リマインダーにその ID がない場合は `false` に解決され、それ以外は何も返されないため、完了によって `read` が許可する以上の読み取りが行われることはありません。どのような ID が与えられても、カレンダー イベントを変更することはありません。

</details>

<details>
<summary>リマインダー</summary>

日付は ISO 8601 (UTC) です。

```json
{
	"id": "5E3B9C1A-4F2D-4C1B-9E7A-2B6D8F0C1A3E",
	"title": "Send the invoice",
	"list": { "name": "Work", "color": "#007aff" },
	"due": {
		"at": "2026-11-23T17:00:00.000Z",
		"allDay": false,
		"labels": { "day": "Monday 23 November", "time": "17:00", "date": "23 Nov, 17:00" }
	},
	"priority": "medium",
	"completed": null,
	"link": "x-apple-reminderkit://REMCDReminder/5E3B9C1A-4F2D-4C1B-9E7A-2B6D8F0C1A3E"
}
```

- `id` は、`reminders.complete` のリマインダー用のこの Mac の ID です。アカウントを完全に同期すると変更される可能性があるため、保存せずにもう一度読んでください。
- `due`は期限なしの`null`です。期限が設定されていないリマインダーには、`allDay` が設定されており、`at` はその日の開始日であり、`time` ラベルはありません。
  リマインダーに示されているように、- `priority`は、`high`、`medium`、`low`または`null`です。 Dupin はリマインダーのフラグを使用できません。
- `color` は、sRGB でのリストの色です。タイトルは 1 行で最大 512 バイトになります。リスト名は 1 KiB にカットされます。
- `link` はリマインダーにリマインダーを表示します。これを、`search` の [`open` アクション](./extension-api.ja.md#アクション)、または独自の読み取りによって返されたビューとして与えます。カレンダーイベントのリンクに関しては、返された呼び出しの 1 つが読み取られない場合、または `items()` カタログ内の 1 つが応答に失敗し、`invalid-url` が返されます。
- ゲストには`Intl`がないため、`labels`はこのMacのロケールとタイムゾーンで書き込まれる期限になります。`day`は平日と日付、`time`は時刻のみまたは`null`、`date`は日付と任意の時刻で、それぞれ今年でない場合は年が付きます。

</details>

<a id="contacts"></a>

## 連絡先

`"contacts": ["read"]` を使用すると、内線番号が `contacts.list({ after, offset, limit })` および `contacts.get(id)` を使用して連絡先の名前、組織、電子メール アドレス、電話番号を読み取ることができます。連絡先には書き込まれません。また、macOS の連絡先アクセスも必要です。これは、**アクセスを要求**するか、バンドルされている [連絡先](./contacts.ja.md)が要求します。 macOS が要求されるまで、読み取りは `needs-consent` で失敗します。

```js
const { contacts: people, next } = await contacts.list({ limit: 200 });
const person = await contacts.get(people[0].id); // the same contact, or null
```

<details>
<summary>機能、連絡先およびそのリンク</summary>

| 関数                                      | 返品                                                                                                                                                                                                                          |
| ----------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `contacts.list({ after, offset, limit })` | `{ contacts, next }`: up to `limit` contacts (200 by default, 500 at most) in the order Contacts lists them, from the first or where the last page's `next` says, and `next` (`{ after, offset }`), or `null` after the last. |
| `contacts.get(id)`                        | The contact with `id`, or `null` when no contact has it. An `id` that isn't 1–128 bytes of letters, digits, `-`, `_`, `.` and `:` fails with `invalid`.                                                                       |

連絡先は、連絡先が並べ替え順に表示する統合カードです。名前、組織、住所、番号が含まれていないカード、またはその識別子をリンクに含めることができないカードは除外され、ページは 256 KiB のテキストを保持すると早期に停止するため、保持できるテキストが `limit` 未満になる場合があります。 `next` は常に次のページの開始位置です。ページは連絡先 `next.after` 名の直後に開始され、それまでにどこにいても、リストの読み取り中に同期インまたは同期アウトする連絡先は何も移動しません。その連絡先がなくなった場合は、元の場所から始まります。呼び出し時間が経過すると、読み取りは停止し、失敗します。

```json
{
	"id": "410FE041-5C4E-48DA-B4DE-04C15EA3DBAC:ABPerson",
	"name": "Ada Lovelace",
	"organization": "Analytical Engines",
	"emails": [{ "label": "home", "address": "ada@example.com", "url": "mailto:ada@example.com" }],
	"phones": [
		{
			"label": "mobile",
			"number": "+44 20 7946 0000",
			"url": "tel:+442079460000",
			"facetime": "facetime:+442079460000"
		}
	],
	"link": "addressbook://410FE041-5C4E-48DA-B4DE-04C15EA3DBAC:ABPerson"
}
```

- `id` は連絡先自身のもので、最大 128 バイトであり、カードが存在する間は同じままです。
- `name` は最大 512 バイトの 1 行です。連絡先が記入するフルネーム、または組織、最初の住所、または最初の番号のないカードの場合です。 `organization`は256バイトまでの1行、名前の場合は`null`です。
- 各接点には最大 16 の `emails` と 16 の `phones` があります。 `home` や `mobile` などの `label` は、この Mac の言語で記述される最大 64 バイトの 1 行、または `null` です。
  アドレス上の - `url` は `mailto:` であり、アドレスはエンコードされているため、件名、本文、または別の受信者を追加できません。単一のプレーン アドレスではなく、ドメイン内に `@`、ドットが含まれ、スペースまたは `,;:<>()[]\"` が含まれず、最大 254 バイトのアドレスは除外されます。
  番号の - `url` は `tel:` であり、先頭の `+` は保持され、区切り文字は削除され、内線番号または一時停止（`x`、`ext`、`,`、`;`、`#`、 `*`) カットオフ時。 `facetime`は`facetime:`と同じ数字です。文字が含まれる番号、または 3 桁未満の番号は省略されます。
- `link`は、連絡先内の連絡先を示します。
- 行の`url`または`search`の[`open`アクション](./extension-api.ja.md#アクション)として`link`、`url`または`facetime`を指定します。または、独自の読み取りによってそれが返されました。返されたコールで読み取られなかったリンクは `invalid-url` で応答に失敗し、`items()` カタログ内のリンクも同様に失敗します。Dupin は発信したコールを超えて保持します。代わりに、バンドルされた [Contacts](./contacts.ja.md) が行うように、ビューからリンクを開きます。
- システム設定で Dupin の連絡先へのアクセスをオフにすると、読み取りは `os-denied` で失敗します。

</details>

<a id="windows"></a>

## Windows

`"windows": ["read", "arrange"]` は、拡張機能がディスプレイとフォーカスされているウィンドウ (`windows.displays()`、`windows.focused()`) を読み取り、移動 (`windows.setFrame(frame)`) できるようにします。どちらも macOS アクセシビリティへのアクセスが必要です。 [ウィンドウ管理](./window-management.ja.md)の例はこのように書かれています。

<details>
<summary>関数、フレームおよび例</summary>

各種類のアクセスは個別に宣言されます。どちらも、パネルが開いたときに前面にあったアプリのフォーカスされたウィンドウで動作し、アクセシビリティ アクセスは **アクセス要求** によってのみ要求されるか、バンドルされた拡張機能をオンにすることによって要求されます。

```ts
import { windows } from 'dupin';
import type { Actions } from 'dupin';

export const actions: Actions = {
	async leftHalf() {
		const [display] = await windows.displays();
		const { x, y, width, height } = display.visibleFrame;
		await windows.setFrame({ x, y, width: Math.round(width / 2), height });
	},
};
```

| アクセス  | 関数                                        | する                                                                                                                                                         |
| --------- | ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `read`    | `windows.displays()`                        | Every display, the primary one first, as `{ frame, visibleFrame, scale }`; `visibleFrame` leaves out the menu bar and the Dock, `scale` is pixels per point. |
| `read`    | `windows.focused()`                         | `{ frame, app: { name, bundleId } }`, or `null` when that app has no window or Dupin itself was in front; the displays are read either way.                  |
| `arrange` | `windows.setFrame({ x, y, width, height })` | アクションを選択すると、そのウィンドウの移動とサイズ変更が行われ、アプリによって制限される可能性があるフレームに解決されます。                               |

フレームはポイント単位で、ディスプレイごとに 1 つのスペースにあります。原点はプライマリ ディスプレイの左上隅で、`y` は下に向かって成長します。拡張機能はウィンドウがどこに行くかを計算します。デュパンはそれを読んで動かすだけです。

すべてのディスプレイからはみ出すフレームは `out-of-scope` で、有限ではないフレーム、原点から 1,000,000 ポイントを超えて始まるフレーム、または幅と高さが 0 ～ 100,000 ポイントを超えていないフレームは `invalid` です。

</details>

<a id="context"></a>

## コンテキスト

`"context": ["frontmost", "document"]` は、パネルが開いたときにどこにいたかを拡張機能に読み取ります。`context.frontmost()` は前面にあったアプリ、`context.document()` はフォーカスされたウィンドウに表示されていたファイルです。それぞれが独自のスコープであるため、パッケージは、どのファイルを開いたのかを確認しなくても、エディターを使用していたことを知ることができます。

```js
const app = await context.frontmost(); // { name: "Zed", bundleId: "dev.zed.Zed", pid: 501 } or null
const document = await context.document(); // { path: "/Users/me/dupin/README.md" } or null
```

<details>
<summary>それぞれが返す内容と null の場合</summary>

| アクセス    | 関数                  | 返品                                                                                                                            |
| ----------- | --------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `frontmost` | `context.frontmost()` | `{ name, bundleId, pid }` of the app in front when the panel opened, or `null` when Dupin itself was; `bundleId` may be `null`. |
| `document`  | `context.document()`  | `{ path }`, the absolute path of the local file that app's focused window showed, or `null`.                                    |

Dupin は、パネルが開いたときにアプリをメモし、その後パッケージが最初に要求したときにドキュメントを 1 回読み取ります。そのため、パネルが再び開くまですべての答えが保持され、入力が他のアプリで待機することはありません。どちらも選択したアクションを必要とせず、macOS に何も要求しません。

- ドキュメントは、TextEdit、Xcode、Preview などのエディターと同様に、アプリ自体がアクセシビリティを通じてレポートするものです。端末やブラウザなど、ローカル ファイル以外のものについて何も報告しないアプリの場合は `null` ですが、Dupin にはアクセシビリティが許可されていません。 Dupin は、ウィンドウ管理や選択されたテキストなどの別の機能がすでにアクセス権を持っている場合にのみそのアクセス権を使用し、このためにアクセス権を要求することはありません。
- 選択ホットキー](./selected-text.ja.md)を使用して Dupin を開いたときに、選択したテキストがクエリとしてパッケージに到達するため、その機能はありません。

パッケージでは、開いているファイルを保持しているプロジェクトなど、ユーザーがいた場所に属するものを最初に置くことができます。

```js
import { context } from 'dupin';

export async function search() {
	const document = await context.document().catch(() => null);
	return document ? [{ title: document.path.split('/').at(-1), subtitle: document.path }] : [];
}
```

</details>

<a id="apps"></a>

## アプリ

`"apps": ["read", "control"]` を使用すると、拡張機能で現在実行中のアプリを一覧表示し、そのアプリを非表示にしたり、終了したり、強制終了したりできます。 Dock 内に場所があるアプリのみがリストされ、バックグラウンド アプリや Dupin 自体はリストに表示されず、リクエストはリストに保持されているアプリにのみ到達します。

```js
const running = await apps.running(); // [{ name: "Safari", bundleId: "com.apple.Safari", pid: 321, path: "/Applications/Safari.app", active: true, hidden: false }, …]
const outcome = await apps.quit({ path: '/Applications/Safari.app' }); // { app, done: true } or null
```

<details>
<summary>それぞれが返すものとアクションが必要なもの</summary>

| アクセス  | 関数                                                      | 返品                                                                                                              |
| --------- | --------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `read`    | `apps.running()`                                          | `{ name, bundleId, pid, path, active, hidden }` for each app; `bundleId` and `path` may be `null`.                |
| `control` | `apps.hide(app)`, `apps.quit(app)`, `apps.forceQuit(app)` | `{ app, done }`, or `null` when no listed app matches. `app` is `{ pid }` or `{ path }`, as an app row's path is. |

入力中にリストが実行される場合があります。非表示にして終了するには、選択したアクションが必要です。 `quit` は Dock の Quit と同様にアプリに要求し、`forceQuit` は強制終了ウィンドウと同様にアプリを停止します。その後、Dupin は終了するまで最大 2 秒待ちますが、保存するかどうかを尋ねるアプリの場合のように、終了しない場合は `done` は `false` になります。オートメーションやその他の macOS アクセスは必要ありません。 `/Applications/Safari.app` のように、パスはバンドルへのリンクである場合があります。

</details>

<a id="audio"></a>

## オーディオ

`"audio": ["read", "control"]` を使用すると、拡張機能で Mac のサウンド出力と入力を一覧表示し、デフォルトのものを選択したり、出力の音量やミュートを変更したりできます。サウンド設定にはデフォルトにできるデバイスのみがリストされ、非表示のデバイスは表示されず、変更はリストにその方向が保持されているデバイスにのみ適用されます。

```js
const { outputs, inputs } = await audio.devices(); // { outputs: [{ id: "BuiltInSpeakerDevice", name: "MacBook Pro Speakers", transport: "built-in", default: true, volume: 0.5, muted: false }, …], inputs: […] }
const device = await audio.setDefault({ direction: 'output', id: outputs[1].id }); // the device, now the default
```

<details>
<summary>それぞれが返すものとアクションが必要なもの</summary>

| アクセス  | 関数                                                               | 返品                                                                                           |
| --------- | ------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------- |
| `read`    | `audio.devices()`                                                  | `{ outputs, inputs }`, each up to 64 `{ id, name, transport, default, volume, muted }`.        |
| `control` | `audio.setDefault({ direction, id })`                              | The device as it is after the change. `direction` is `output` or `input`.                      |
| `control` | `audio.setVolume({ id, volume })`, `audio.setMuted({ id, muted })` | The output as it is after the change, since macOS may round a volume. `volume` is from 0 to 1. |

`id` はデバイスの CoreAudio UID で、起動および再接続後も同じままです。 Bluetooth デバイスの UID にはそのハードウェア アドレスが含まれているため、`audio:read` は、Bluetooth アクセス `bluetooth:read` が必要とすることなく、そのアドレスを内線にも渡します。 `transport`は、`built-in`、`bluetooth`、`usb`、`airplay`、`hdmi`、`displayport`、`thunderbolt`、`firewire`、`pci`、`virtual`、`aggregate`、 `continuity` (Continuity を介した iPhone) または `other`。 `volume` と `muted` は入力の場合は `null` となり、HDMI 経由のディスプレイの場合のように、その制御がない出力の場合は `null` になります。 `volume` はメニュー バーのスライダーで設定されるもので、チャンネル間のバランスが保たれます。

入力中にリストが実行される場合があります。デバイスの選択、音量またはミュートの変更には、選択したアクションが必要です。リストにその方向が保持されていないデバイスは `not-found` で失敗し、それ以降に接続されていないデバイスは同様に失敗し、0 ～ 1 以外のボリュームは `invalid` で、そのコントロールのない出力は `unsupported` で失敗します。どちらのスコープも macOS アクセスを必要としません。

<a id="bluetooth"></a>

## Bluetooth

`"bluetooth": ["read", "connect"]` を使用すると、拡張機能は Mac のペアリングされた Bluetooth デバイスを一覧表示し、接続または切断できます。ペアリングされたデバイスのみがリストされ、リクエストはリストに保持されているデバイスにのみ到達するため、内線番号は新しいデバイスをペアリングしたり、近くのデバイスに到達したりすることはできません。このリストは、ペアリングされた Bluetooth クラシック デバイスを保持する IOBluetooth から取得されるため、システム設定でペアリングされた Bluetooth Low Energy 専用デバイスがリストに表示されない可能性があります。

```js
const devices = await bluetooth.devices(); // [{ name: "AirPods Pro", address: "AA:BB:CC:DD:EE:FF", connected: false, kind: "headphones" }, …]
const outcome = await bluetooth.connect({ address: 'AA:BB:CC:DD:EE:FF' }); // { device, done: true } or null
```

<details>
<summary>それぞれが返すものとアクションが必要なもの</summary>

| アクセス  | 関数                                                        | 返品                                                                                                                                                                                                                                                    |
| --------- | ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `read`    | `bluetooth.devices()`                                       | `{ name, address, connected, kind }` for each device. `name` is the address when the device has none; `kind` is `computer`, `phone`, `headphones`, `speaker`, `audio`, `keyboard`, `mouse`, `trackpad`, `gamepad`, `wearable`, `peripheral` or `other`. |
| `connect` | `bluetooth.connect(device)`, `bluetooth.disconnect(device)` | `{ device, done }`, with `device` as it is after the attempt, or `null` when no paired device has the address. `device` is `{ address }`, or a device `devices()` listed.                                                                               |

入力中にリストが実行される場合があります。接続と切断には選択したアクションが必要です。デバイスが要求どおりに終了しなかった場合、範囲外または電源がオフになっているデバイス、または低エネルギーリンク macOS が自動的に開いたままになっている iPhone、iPad、Mac、または Apple Watch の場合、`done` は `false` になります。 macOS は変更の報告が遅れる可能性があるため、それぞれが macOS が復帰してからデバイスが接続済みまたは切断済みとして表示されるまで最大数秒待機します。どちらの場合もアドレスは 6 進数オクテットで、間に `:` または `-` があり、`:` で大文字に戻ります。どちらも macOS Bluetooth アクセスが必要ですが、Dupin は [アクセスのリクエスト] を選択した場合にのみ要求します。

</details>

<a id="clipboard"></a>

## クリップボード

詳細は[クリップボードの設定](./clipboard.ja.md#設定)と[Capability brokerが保持するリンク](../capability-broker.ja.md#保持リンク)を参照してください。

`"clipboard": ["read", "write", "watch", "paste"]` は、各種類のアクセスを個別に宣言します。

| アクセス | 許可します                                                                       |
| -------- | -------------------------------------------------------------------------------- |
| `read`   | `clipboard.read()` and `clipboard.readText()`, in an action you chose.           |
| `write`  | `clipboard.writeText(text)` and `clipboard.write(copy)`, in an action you chose. |
| `paste`  | A row's [`paste` action](./extension-api.ja.md#アクション).                      |
| `watch`  | [`events.clipboard`](./extension-api.ja.md#イベント), for each new copy.         |

<details>
<summary>各アクセスの機能</summary>

| アクセス | 何が許可されるのか                                                                                                                                                                                         |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `read`   | `clipboard.read()` returns the current copy when you choose an action, or `null` when the clipboard is empty or the copy is one Dupin never reads; `clipboard.readText()` returns its text, if it is text. |
| `write`  | `clipboard.writeText(text)` puts up to 1 MiB of text on the clipboard when you choose an action. `clipboard.write(copy)` also takes a stored image or files a watch handed over.                           |
| `paste`  | A row's `paste` action puts its text in the app in front of Dupin when you choose it.                                                                                                                      |
| `watch`  | `events.clipboard` receives each new copy, without your choosing anything.                                                                                                                                 |

閲覧と視聴には、Dupin が他のアプリから質問せずにペーストできるように macOS が必要です (**常に許可**)。貼り付けにはアクセシビリティへのアクセスが必要です。書き込みには macOS の許可は必要ありません。

- `clipboard.write(copy)` は、ブロブのハンドルによって保存されている PNG、JPEG、TIFF、HEIC、HEIF、GIF、WebP または SVG 画像である `{ type: "image", blob }` を取得するか、または、まだ存在しているハンドルを使用して時計がパッケージを渡したファイル `{ type: "files", files: [{ path, handle }] }` を取得します。他のファイルの場合は `out-of-scope` で失敗します。
- 画像の場合、`clipboard.write`はフォーマット署名（またはSVGルート）と32 MiBのサイズ制限をチェックします。これはフォーマット検出のみであり、バイトが有効なイメージを形成していることをデコードしたり証明したりするものではありません。 Dupin はサムネイルを表示するときに画像をデコードします。無効な画像データが正常にコピーされても、他の場所では表示できない可能性があります。
- ペーストするには、Dupin が ⌘V を押します。これには、macOS アクセシビリティへのアクセスが必要です。両方が許可されるまで、これを選択するとテキストがコピーされ、理由が表示され、パネルと設定にリクエストが残ります。拡張機能のコードは決して貼り付けられません。アクションはデータであり、`clipboard:paste` は Dupin にそれを実行させるだけです。
- Dupin 独自のクリップボード モニタは監視された変更を配信するため、拡張機能はポーリングを行わず、監視の数に関係なく各コピーを 1 回読み取ります。一度に最大で 16 回実行できます。履歴の保持は、拡張機能の独自の `storage` までです。

</details>

<details>
<summary>コピーが保持する内容とどのコピーがスキップされるか</summary>

コピーは、クリップボード履歴が保持する形式で、次の優先順位で読み取られます。

1. `{ "type": "files", "files": [{ "path", "name", "folder", "size", "kind" }] }`
2. `{ "type": "url", "url" }`
3. `{ "type": "text", "text" }`
4. 画像は PNG に変換され、最長辺が 4096 ピクセルに拡大縮小されます。`{ "type": "image", "mediaType": "image/png", "width", "height", "data": "<base64>" }`、読み取りの場合は最大 2 MiB、監視の場合は `[clipboard] max_image_bytes` になります。

ファイルは記述されますが、決して読み取られることはなく、Finder がファイル名をテキストとして読み取ることもありません。クリップボード履歴と同様に、パスワード マネージャーが非表示、一時的、または自動生成とマークするスキップ コピー、[除外アプリ 0 クリップボード履歴が無視するコピー、変更された場合の次のコピーからのコピー、および 1 より長いテキストのコピーを読み取り、監視します。 Dupin はコンテンツを読み取る前に、これらのマーカーとアプリをチェックします。どのアプリがコピーを作成したかは、Dupin のクリップボード モニターがその時点で最前面にあるアプリによってコピーが検出されたかどうかだけがわかります。そのため、アプリは除外されますが、クリップボード サービスの開始前、または読み取り前の 0.5 秒以内に作成されたコピーについては、読み取りでは `null` が返されます。

</details>

<a id="rows-and-query"></a>

## 行とクエリ

`rows` と `query` は、Dupin が見つけた行 (フィールドが宣言されている `rows:app`、`rows:file` など) とユーザーが入力したものを、パッケージの [フィルタと種類のアクション](./advanced.ja.md#拡張機能)が参照できるもの] です。 `query` は、バンドルされた計算機がメイン検索で認識するものでもあります。

## セキュリティモデル

拡張コードはサンドボックス化されたヘルパー プロセスで実行されますが、ファイルを開いたり、ネットワークを使用したり、他のプロセスに接続したり、プログラムを起動したりすることはできません。到達するものはすべて上記の機能を経由します。信頼できる拡張機能のみをインストールしてください。

<details>
<summary>拡張ホストの制限方法</summary>

Dupin は拡張コード自体を解析、コンパイル、実行することはありません。 TypeScript の型の消去は、ホストのコンパイルの一部です。拡張ホストは、`--extension-host` で実行される Dupin 独自の実行可能ファイルです。バンドルされた拡張機能は最初のクエリで開始される 1 つのホストを共有し、他のすべての拡張機能は独自のホストを取得するため、別の拡張機能のクエリが実行される場所でサードパーティの拡張機能のコードが実行されることはありません。各パッケージは、そのコンパイル専用に開始されたホストでコンパイルされます。

拡張コードに触れる前に、ホストはデフォルトの拒否 macOS サンドボックスで自身を制限します。ファイルを開いたり一覧表示したり、ネットワークを使用したり、他のプロセスやシステム サービスに接続したり、プログラムを起動したりすることはできません。リソース制限により、新しいファイル、子プロセス、またはコア ダンプは許可されません。 Dupin は [limits](./extension-api.ja.md#制限) 内の各パッケージのファイルを読み取り、そのテキストをプライベート ソケット経由で送信します。そのホストは、クエリと同じ期限、制限、ウォッチドッグの下でそれらをコンパイルし、準備ができた時点からカウントされ、バイトコードまたは診断を返して終了します。コンパイルは別の拡張機能のクエリを待つことはなく、あるパッケージが破壊したホストが別の拡張機能をコンパイルすることはありません。 Dupin はバイトコードを不透明なバイトとして保持し、ファイルの内容が変更されないままそれを再利用し、クエリごとに送り返すため、ホストが拡張機能フォルダーを読み取ることはなく、パッケージが独自のバイトコードを提供することはありません。デュパンはすべての答えを提示する前にもう一度チェックします。ホストは開始時のタイムゾーンを維持するため、`Date` は現地時間を報告します。

サンドボックスには、QuickJS-ng の欠陥を通じてエンジンを突破する拡張機能が含まれています。ホストは、クエリの対象となる拡張機能のアクセス許可を使用して各クエリのリクエストに応答します。そのため、拡張機能フォルダーの拡張機能がアクセス許可を共有することはありません。そのような拡張機能は、独自のアクセス許可のみにアクセスできます。 Dupin が要求していないものを送信するホストは停止されます。

</details>

<details>
<summary>ウォッチドッグ</summary>

エンジンは、期限を過ぎて実行されたりキャンセルされたクエリを停止しますが、非常に長い文字列に対する `indexOf` などのいくつかの組み込み操作は中断できず、エンジンのヒープ制限はプロセス全体を制限しません。したがって、デュパンはホストを外側から監視します。コンパイルまたはクエリが期限を 150 ミリ秒過ぎて実行されるとホストを停止し、150 ミリ秒間のキャンセルやメモリ許容量を超えて増加した場合は無視し、クエリを待機しているホストが機能せず、増加もしていないかを毎秒チェックします。これは、送信者が送信しなかったコードのみが可能であるためです。ホストが停止すると、クエリは「_Name_ failed」行になります。次のクエリは新しいホストを開始します。各ホストは一度に 1 つのクエリを実行します。他のものは境界付きキューで待機し、入力によって置き換えられるクエリはキューから残ります。 Dupin が終了し、クエリなしで 2 分間経過すると、ホストは終了します。Dupin が保持していたバイトコードは次のホストに送信されるため、再起動しても何も再コンパイルされません。

</details>

<details>
<summary>その他のプラットフォーム</summary>

サンドボックスは macOS にのみ存在します。他のプラットフォームでは、ホストは拡張機能のコンパイルまたは実行を拒否し、設定には各 JavaScript 拡張機能が `sandbox-unavailable` で失敗するものとしてリストされます。 Linux には、まず独自の制限が必要です。 Dupin 自体がすでに別のサンドボックス内で実行されている場合、ホストは同じ理由で拒否します。

</details>
