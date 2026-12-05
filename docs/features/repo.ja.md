# リポジトリ

Mac 上の Git リポジトリを一覧表示し、エディター、ターミナル、Finder、またはウェブページで開く[サンプル拡張機能](./extensions.md#example-extensions)です。Dupin には同梱されていません。[`examples/extensions/repo`](../../examples/extensions/repo) からインストールしてください。

## インストール

```sh
git clone https://github.com/dupinapp/dupin
dupin ext install ./dupin/examples/extensions/repo
```

次に Settings → Extensions で拡張機能フォルダーと **Repositories** を有効にし、求められたフォルダーとプログラムを許可します。`repo` と入力して <kbd>Space</kbd> を押し、リポジトリ名の一部を入力してください。例：`ccusage`、`ryoppippi/ccusage`

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/repo/list-dark.png" />
<img alt="入力前の Repositories 一覧に dupin、ccusage、notes、scratch が表示されています。dupin が選択され、feat/repo ブランチが2コミット先行していること、変更が2件あること、パス、リモート、最新コミットが表示されています。" src="../images/repo/list-light.png" width="680" />
</picture>

## 動作

- `ghq list` の結果と、`~/ghq`、`~/src`、`~/Developer`、`~/Projects` の中にある `.git` フォルダーをすべて表示します。最新のコミットが先頭です。Git の状態を取得したリポジトリには、ブランチ、upstream との差、変更内容も表示します。
- <kbd>↩</kbd> でエディター、<kbd>⌘↩</kbd> でターミナルからリポジトリを開きます。<kbd>→</kbd> または <kbd>⌘K</kbd> で **Reveal in Finder**、**Open on GitHub**、**Copy Path**、**Copy Remote URL** を表示します。
- 入力中に Git コマンドは実行しません。Dupin は拡張機能から受け取った一覧を検索します。拡張機能は5分ごとに一覧を更新し、そのたびに一部のリポジトリの Git 状態を読み取ります。
- Settings → Extensions でエディター、ターミナル、フォルダー、検索する深さを設定します。フォルダーとプログラムは個別に許可します。どれかを許可しなくても、拡張機能は動作します。スコープと実装方法は[パッケージの README](../../examples/extensions/repo/README.md)を参照してください。

> [!TIP]
> `ghq` を使っている場合は、[エイリアス](./keywords.md#aliases)を追加すると `ghq` と <kbd>Space</kbd> で起動できます。`repo` と同じ機能です。
>
> ```toml
> [aliases]
> ghq = "repo"
> ```
