# 拡張機能の配布

拡張機能はGitリポジトリーとして共有します。ストア、ホストされた索引、公開アカウントはありません。パッケージをpushし、バージョンにタグを付け、`dupin ext search`に表示するため`dupin-extension`トピックを追加します。利用者は`dupin ext install`でインストールします。インストーラーはパッケージのコードを実行しないため、Dupinが実行するエントリーモジュールもコミットしてください。

```sh
dupin ext build .                          # npm依存があるパッケージだけ
 git tag v1.0.0 && git push origin main v1.0.0
dupin ext install github:someone/my-extension   # 最新のバージョンタグを使います
```

| 手順       | ルール                                                                                                                                                                                                                                                                                    |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| エントリー | `dupin.main`をコミットします。JavaScriptや型消去可能なTypeScriptはそのまま、またはビルドしたバンドルを使います。`--bundle`のひな形はワークフローがバンドルをコミットします。[シェーダーパック](./shaders.md#sharing-shaders)にはエントリーがなく、登録した`.wgsl`ファイルをコミットします |
| バージョン | `v1.2.3`や`1.2.3`などのタグを使います。タグがなければ既定ブランチからインストールします                                                                                                                                                                                                   |
| 検索       | GitHubの`dupin-extension`トピックを使います。[`dupin ext new`](./extension-testing.md#creating-a-package)も`"keywords": ["dupin-extension"]`を作ります                                                                                                                                    |
| サイズ     | 最大1024ファイル、1ファイル4 MiB、全体で16 MiBです。[インストール時の検査](#what-an-install-checks)を参照してください                                                                                                                                                                     |

インストーラーは[拡張機能プラットフォームの設計](../design/extension-platform.md#packaging-and-distribution)に従ってパッケージを読み込みます。

## バンドルの作成

`dupin ext build <dir> [--sourcemap]`は、`source`を持つパッケージを[Rolldown](https://rolldown.rs)で単一のESモジュールにまとめ、npm依存と一緒に`dupin.main`へ出力します。`source`がないパッケージはJavaScriptまたはTypeScriptをそのまま実行できるため、ビルド不要です。`build`は内容を検査します。

npmパッケージを使う場合は`--bundle`ひな形から始めます。Rolldownのバージョンを固定し、設定ファイルと、`main`へのpushで`dist/main.js`を再ビルドしてコミットするワークフローを作成します（[パッケージひな形の`--bundle`](./extension-testing.md#creating-a-package)）。[`examples/extensions/change-case`](../../examples/extensions/change-case)は依存が1つの例です。

```sh
dupin ext new my-extension --bundle
cd my-extension
bun add some-package    # src/main.tsから読み込む
# Dupin ext build .
```

既存パッケージを変換するには、`package.json`に`"source": "src/main.ts"`を追加し、`dupin.main`を`dist/main.js`などのJavaScriptファイルへ向けます。`bun add -d rolldown`または`pnpm add -D rolldown`でRolldownを追加し、`dupin ext build .`を実行します。専用のRolldown設定は不要です。ない場合はひな形に組み込まれた設定を使います。CIで再ビルドするには、ワークフローはDupinを使わずにRolldownを実行するため、ひな形の`rolldown.config.ts`と`.github/workflows/build.yml`もコピーします。このワークフローにはBunとコミット済みの`bun.lock`が必要です。`src/`を監視し、`dist/main.js`をコミットします。pnpmなど別の構成では、インストール手順とパスを合わせてください。

Dupinはパッケージ内の`node_modules/.bin/rolldown`、または`PATH`上の`rolldown`を使います。ダウンロードはしません。どちらもない場合は、追加方法を示してビルドに失敗します。Rolldown CLIはNode.js上で動きます。

<details>
<summary>設定</summary>

ビルドにはパッケージの`rolldown.config.*`を使います。`--bundle`ひな形がこれを作成します。設定がないパッケージはDupinに組み込まれた同じ設定でバンドルします。`rolldown.config.js`と`.mjs`は拒否します。ランチャーがパッケージ内の`.js`と`.mjs`を拡張機能コードとして読み込むためです。`.ts`、`.mts`、`.cts`、`.cjs`を使ってください。`dupin ext build`が設定するのは出力ファイルと、`--sourcemap`指定時の対応する`<main>.map`だけです。

設定は`platform: "neutral"`のESモジュールを1つ生成します。動的インポートをインライン化し、別チャンクは作らず、外部インポートは`dupin`だけにします。各依存パッケージの`module`または`main`フィールドを読みます。次にランチャーと同じローダーで検査します。マニフェスト全体を検証し、バンドルをコンパイル、リンクし、トップレベルコードを実行します。

</details>

<details>
<summary>ビルドで失敗するもの</summary>

依存が`fs`、`net`、`child_process`などNode組み込みモジュール（`node:`付き、なしの両方）を`import`、`import()`、`require`で読み込むと、読み込み元のファイルを示してビルドに失敗します。ゲスト環境に組み込みモジュールはないため、Rolldownが外部インポートとして残す前に設定の解決フックが停止します。未インストールの依存など、Rolldownが解決できないインポートも同様です。ビルドまたは検査に失敗すると、変更前の`dupin.main`に戻します。

</details>

## 配布元からインストールする

`dupin ext install`には`github:`リポジトリー、Git URL、またはフォルダーを指定します。コマンドは[拡張機能](./extensions.md#installing-and-updating)を参照してください。

| 配布元                                                    | ref                                                            | 必要なもの |
| --------------------------------------------------------- | -------------------------------------------------------------- | ---------- |
| `github:owner/repo`                                       | `@tag`、`@branch`、`@<full SHA>`。省略時は最新のバージョンタグ | なし       |
| `https://`、`ssh://`、`file://` URLまたは`user@host:path` | 同上                                                           | Git        |
| `./word-count`などのフォルダー                            | なし。現在の内容をコピーします                                 | なし       |

> [!NOTE]
> URLにパスワードやトークンは含められません。インストール済み拡張機能一覧に記録されるためです。Gitの認証ヘルパーまたはSSHキーからGitへ渡してください。

<details>
<summary>refの解決方法</summary>

refを指定しない場合、最も新しいバージョンタグ（`v1.2.3`または`1.2.3`）からインストールします。プレリリースは正式版より前、`rc.10`は`rc.9`より新しいものとして扱います。バージョンタグがないリポジトリーでは既定ブランチを使います。コミットは完全なSHAで指定し、Git配布元ならブランチまたはタグに含まれるもの、`github:`配布元なら既定ブランチまたはタグに含まれるものに限ります。GitHubはforkにpushされたコミットもfork元リポジトリー経由で提供するためです。`dupin ext sync`もインストール元のブランチやタグから固定済みコミットを取得するため、別ブランチからインストールしたパッケージも復元できます。`refs/pull/1/head`のようなrefや、他者が提案したコミットは拒否します。

</details>

<details>
<summary>配布元ごとの取得方法</summary>

インストール時にパッケージのコードを実行しません。パッケージマネージャー、インストールスクリプト、ビルドもありません。`dupin ext update`と`dupin ext sync`も同じ方法で取得します。

- **`github:`** 開発者ツールは不要です。DupinはGitHub REST APIでrefのコミットを調べ、macOS付属の`/usr/bin/curl`（`~/.curlrc`は無視）でそのコミットのtarballを取得して、自分で展開します。GitHub APIから先に取得したコミットのツリーと、すべてのファイル（パス、モード、サイズ、Git blob ID）が一致する必要があります。`.gitattributes`の`export-ignore`でアーカイブから除かれるファイル、`export-subst`や改行変換で書き換えられるファイルはインストールに失敗します。「アーカイブにGit LFSオブジェクトを含める」が有効な場合も、コミット内のポインターの代わりにオブジェクトが入るため失敗します。`GITHUB_TOKEN`（なければ`GH_TOKEN`）がある場合、非公開リポジトリーの取得やGitHubの1時間あたり60リクエストを超えるためにAPIへ送信します。必須ではなく、アーカイブ配布元には送信しません。
- **Git URL**：`git`で一時リポジトリーに単一コミットを取得し、Dupin自身がファイルを読み込みます。チェックアウトしないため、フック、フィルター、Git LFS、サブモジュールは動きません。Gitがない場合はエラーを表示し、Command Line Tools未導入のMacでインストーラーだけを開く`/usr/bin/git`は実行しません。
- **フォルダー**：追加ツールは不要です。`.git`と最上位の`node_modules`は無視します。

</details>

### インストール時の検査

ファイルを配置する前に次を確認します。

- `package.json`に有効な`dupin`キーと`name`がある。
- `dupin.main`（既定は`main.js`）がパッケージ内の`.js`、`.mjs`、`.ts`、`.mts`、`.tsx`ファイルで、宣言ファイルではない。JSXのエントリーや未コミットのビルド成果物は失敗し、ビルドとコミットを促す。
- シンボリックリンク、サブモジュール、`.git`フォルダーがなく、大文字・小文字だけ異なる名前のファイルがない。
- 最大1024ファイル、1ファイル4 MiB、合計16 MiB。パスは512バイト、フォルダー階層は16段まで。64 MiBを超える取得は完了前に停止し、最上位フォルダー内の通常ファイル・フォルダー以外を含むtarballは拒否する。
- 組み込みコマンド、Web検索キーワード、拡張機能フォルダー内の別パッケージがキーワードを使っていない。
- 同名フォルダーがある場合、`dupin ext install`で同じ配布元からインストールしたものか確認する。許可情報は配布元に紐づくため、既存パッケージを削除するまで別パッケージを同じ名前でインストールできない。

<details>
<summary>配置方法</summary>

ほかの拡張機能と同じ場所にある隠しフォルダーへ書き込み、最後に名前を変更します。更新時は前のコピーと入れ替えるため、起動中のDupinは常に古い版か新しい版のどちらかを読み、途中の状態を見ません。[拡張機能フォルダー](./extensions.md#turning-them-on)が有効なら、ほかの拡張機能と同じように実行します。拡張機能を同時に変更するコマンドは順番に実行します。

</details>

## パッケージを探す

`dupin ext search [QUERY]`はGitHubの検索APIを使い、[`dupin-extension`トピック](https://github.com/topics/dupin-extension)の公開リポジトリーをstar数順に表示します。`search`の後に語を追加すると、GitHubのリポジトリー検索と同様に絞り込みます。

```sh
dupin ext search            # タグ付きリポジトリーからstar数の多い20件
dupin ext search clipboard  # "clipboard"にも一致するもの
```

一覧には所有者と名前、説明、star数、最終push日、既定ブランチの`package.json`にあるtitle、version、name、keyword、要求するアクセス範囲、インストール用の正確な`dupin ext install github:owner/repo`コマンドを表示します。`--json`では同じ一覧と`"reviewed": false`を返します。

> [!NOTE]
> 一覧は審査済みではありません。誰でもトピックを追加できます。パッケージがアクセスできる範囲は審査ではなく[アクセス許可ブローカー](./extension-permissions.md)が決めます。インストール時には許可せず、有効化するときに自分で選びます。一覧は既定ブランチを読みます。refなしのインストールは最新バージョンタグを使うため、`dupin ext install`が要求するアクセス範囲を確認してください。

<details>
<summary>セキュリティの詳細</summary>

検索だけでインストールはしません。GitHubやリポジトリーから届く情報はすべて信頼できないテキストとして扱います。制御文字、端末エスケープ、双方向・不可視の書式文字を削除し、各項目を長さ制限付きの1行にします。64 KiBを超える`package.json`は読みません。GitHubがトピックなしで表示するリポジトリーや、`dupin ext install`で受け付けない名前のリポジトリーは一覧から除外します。

検索には、`github:`インストールと同じmacOS付属のcurlを使います。GitHubはトークンなしの場合、1分に10回まで検索できます。`GITHUB_TOKEN`（なければ`GH_TOKEN`）があれば、Dupinは上限を上げるためAPIホストに送信します。値を表示することはありません。各`package.json`はトークンなしで`raw.githubusercontent.com`から読み込みます。

</details>

## インストール済み拡張機能一覧

`dupin ext install`で配置した拡張機能を、Dupinは[暗号化ストレージ](./storage.md#built-in-namespaces)に1パッケージ1レコードで固定します。`dupin ext list`で一覧表示できます。インストールできるパッケージは最大256個です。

| 名前空間           | 保存内容                                                        |
| ------------------ | --------------------------------------------------------------- |
| `extensions`       | GitHubまたはGitから取得したパッケージ                           |
| `extensions-local` | フォルダーからコピーしたパッケージ。パスは別のMacでは使えません |

```json
{
	"name": "word-count",
	"source": "github:someone/dupin-word-count",
	"ref": "v1.2.0",
	"commit": "0123456789abcdef0123456789abcdef01234567",
	"content_hash": "blake3:…",
	"installed_at": "2026-11-23T09:00:00Z",
	"version": "1.2.0",
	"keyword": "wc",
	"requested": ["http:https://api.example.com"]
}
```

`content_hash`は各ファイルのパス、実行属性、バイト列を含みます。`requested`には`dupin.capabilities`が宣言した範囲を記録します。[アクセス許可ブローカー](../capability-broker.md)と同じ名前を使います。たとえば`https://api.example.com`の`http`項目は`http:https://api.example.com`、`notes`という`files`項目は`files:notes`、`"clipboard": ["write"]`は`clipboard:write`を要求します。ブローカーが拒否する宣言があるとインストールを中止します。

> [!NOTE]
> 別のMacへの拡張機能一覧の再現は[同期](../design/sync.md#extensions)で行います。`extensions`レコードを同期し、各パッケージを固定コミットから再インストールする予定です。

<details>
<summary>暗号化する理由と書き込み元</summary>

配布元には非公開リポジトリーや自分のフォルダーが含まれるため、一覧を平文で保存しません。Dupinの起動中はDupinが一覧を保持します。`dupin ext`は制御ソケットを通じて読み書きを依頼し、Dupinが停止中ならコマンドが一覧を直接開きます。

</details>

<details>
<summary>アクセス許可と更新</summary>

一覧に許可情報は含めません。許可した範囲はブローカーが管理する`extension-grants`名前空間にあります。Dupinが更新版を読み込むと、新しい版が宣言した範囲のうち、以前より広くないものは引き継ぎます。拡張または追加された範囲は許可を待ち、削除された範囲は忘れます。`dupin ext update`は追加・削除した範囲を表示します。`dupin ext remove`や、未インストールの名前への新規インストールでも許可を削除します。同じ名前の別パッケージに許可が引き継がれることはありません。Dupin起動中はコマンドが許可の削除を依頼し、忘れた情報を保持したり書き戻したりしません。

</details>

<details>
<summary>整合性の検査</summary>

Dupinは拡張機能フォルダーを読み込むと、登録された各パッケージの内容をハッシュと照合します。ファイル変更後にだけ再計算します。ファイルが変わった、またはシンボリックリンクが追加されたパッケージはスキップし、設定 → Extensionsに**disabled**と表示します。Keychainがロックされている、別のキーで暗号化されているなどの理由で一覧を読めない場合は、すべての拡張機能を無効にし、各設定ページに理由を表示します。`dupin ext sync`でインストール済みコピーを復元できます。自分で作ったフォルダーなど、一覧にないフォルダーは検査しません。

</details>
