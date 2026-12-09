# 開発

Dupin は Apple シリコン macOS のみをターゲットとしています。 [rust-overlay](https://github.com/oxalica/rust-overlay)からの Rust ツールチェーン `rust-toolchain.toml` 名を使用して Nix でビルドされます。

## ビルドして実行する

```sh
nix build .#dupin                  # result/Applications/Dupin.app
open result/Applications/Dupin.app
nix flake check                    # treefmt, clippy, tests and the app bundle
nix fmt                            # format everything (see Formatting)
```

開発シェルでは、`just` はすべてのビルドを実行します。 `just` のみにレシピがリストされています。

```sh
just build-all   # the app bundle, the debug binary and the website
just build       # nix build .#dupin
just build-debug # cargo build -p dupin
just run         # build the bundle, then open it
just package     # a signed dist/Dupin.zip; see releasing
just render      # headless renders (see Headless renders)
just docs-images # the images in docs/images (see Documentation images)
just docs-glass  # the home page's Liquid Glass clips (see Liquid Glass clips)
just footprint   # the peak-footprint budget (see Peak memory)
```

`direnv allow` (または `nix develop`) は、cargo、clippy、rustfmt、rust-analyzer、nushell、およびフォーマッタを備えたシェルを提供します。

```sh
cargo run -p dupin
cargo test --workspace
cargo clippy --workspace --all-targets --config 'build.warnings="deny"'
cargo run -p dupin-mac --example search -- in invoice # a provider from the terminal: apps, files or in
```

開発ビルドでは、ワークスペース独自のクレートのみに関する完全なデバッグ情報が保持されます。依存関係には行テーブルが含まれるため、バックトレースでもファイルと行に名前を付けます。プロファイリングするには、`cargo build -p dupin --profile profiling` を使用してビルドします。これは、完全なデバッグ情報とそのシンボルが `target/profiling/dupin` に保持されたリリース ビルドのコードです。

再構築時間とスカキャッシュの決定については、「ビルド キャッシュ](#build-caching)」を参照してください。

## CI が実行するもの

構築、テスト、測定、またはフォーマットを行うすべてのワークフロー ステップは `just` レシピを呼び出すため、同じコマンドが開発シェルからローカルで実行されます。ワークフローは、`$RUNNER_TEMP` パスやコミットなど、そのランナーに属するもののみを渡します。残りは justfile にあります。開発シェル外のジョブは、`nix profile install --inputs-from .` を使用して `just` (およびレシピで必要な場合は Nushell) をインストールします。すでに入っているジョブは `nix develop --command just …` を実行します。

| ワークフローとジョブ          | レシピ                                                                                                                                                                               |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| CI `check`                    | `just ci-check`: Rust ビルドを除くすべてのフレークチェックで                                                                                                                         |
| CI `build`                    | `just ci-build`（clippy、テスト、Hawk、アプリバンドル、その拡張機能のスコープ）、`just cache-push`（`main`上）、`just bundle-archive <out>`、`just size-measure`、`just size-report` |
| CI `extension-host`           | `just extension-host-test`                                                                                                                                                           |
| CI `search-quality`           | `just search-quality-build`、`just search-quality-measure`、`just search-quality-report`                                                                                             |
| CI `e2e-tests`                | `just e2e <Dupin.app> --record`                                                                                                                                                      |
| CI `telemetry`                | `just telemetry::test`、`just telemetry::typecheck`、`just telemetry::build`                                                                                                         |
| レイテンシ（CI の `latency`） | `just latency-build`、`just latency-measure`、`just latency-fetch-main`、`just latency-report`、`just latency-parity`                                                                |
| PRタイトル                    | `just pr-title-check <title>`                                                                                                                                                        |
| ウェブサイト                  | `just website::check` (ビルド、lint およびテスト)、`just website::deploy`                                                                                                            |
| テレメトリ                    | `just telemetry::test`、`just telemetry::typecheck`、`just telemetry::deploy`                                                                                                        |
| autofix.ci                    | `just formatter`、`just update-rune`、`just fmt`                                                                                                                                     |
| ドキュメントガラス            | `just build`、`just docs-glass`                                                                                                                                                      |
| パッケージ（安定、夜間）      | `just package-release <channel>`                                                                                                                                                     |
| テストボックス開発            | `just warm-tests`                                                                                                                                                                    |

`ci-check`、`ci-build`、および `formatter` は現在のシステム `nix eval --impure --raw --expr builtins.currentSystem` 用に構築されます。 `just system=<system> ci-check` は別のものを選択します。 `*-measure`、`*-report`、`*-fetch-main`、および `latency-parity` レシピは、指定したスクリプトに引数を渡すため、引数を指定せずに実行するとローカルのデフォルトが使用されます。ワークフロー内でインラインに維持されるのは、GitHub 自体の配管です。つまり、`changes` ジョブのパス フィルター、署名キーチェーン、リリースの公開、およびコメント ワークフローです。

## 支店ルール

`main` のルールセットは `.github/rulesets/main.json` にあり、GitHub の [rulesets API](https://docs.github.com/en/rest/repos/rules) が取得する本体です。これには、GitHub Actions からの CI `check` および `e2e` ジョブ、CLA ワークフローの `cla` ジョブ、および PR タイトル ワークフローの `pr-title` ジョブが必要であり、誰もこれをバイパスできません。プル リクエストはマージ キューを介してマージされます。自動マージ、または準備ができたら 7 マージ 8 を実行すると、4 つすべてが通過するとプル リクエストが追加され、最新の 11 にマージされたプル リクエストとその前にキューにあるプル リクエストが再度 9 と 10 を通過した後でのみ、キューはそのリクエストをスカッシュ マージします。すべてのプル リクエストでそれぞれが報告されます。`check`、`cla`、`pr-title` は常に実行され、`e2e` は散文のみが変更された場合にスキップされ、GitHub では合格としてカウントされます。キュー内では、 `cla` と `pr-title` はマージされたコードではなくプル リクエストを判断するためスキップされ、 `e2e` はキューに入れられた変更に対して同じパス フィルタに従います。とにかくすべてのジョブを実行するには、`ci:full` ラベルを追加し、CI 実行で**すべてのジョブを再実行**をプッシュまたは使用します（失敗したジョブのみを再実行すると、古い`changes`の結果が保持されます）。 `changes` ジョブは実行時にラベルを読み取ります。レポートを行わない必須チェックによってマージがブロックされるため、`paths-ignore` ではなく `e2e` の方法でパス フィルタの背後でジョブをゲートします。

GitHub は、アクション ポリシー ](https://docs.github.com/en/actions/reference/security/securely-using-pull_request_target#default-policy-for-pull_request_target) で許可されていない限り、パブリック リポジトリで `pull_request_target` をブロックします。CLA ワークフローでは、フォークからのプル リクエストに署名とコメントを記録するためにそのイベントが必要です。 `.github/actions-policies/cla.json` は、GitHub の [アクション ポリシー API](https://docs.github.com/en/rest/actions/policies) が実行する本体であり、`cla.yml` のみを許可します。これがないと `cla` は開始に失敗し、プル リクエストをマージできません。

次に、リポジトリを管理できるトークンを使用してファイルを編集します。

```sh
just repo-rules-diff   # how the live rulesets and Actions policies differ from .github; fails when they do
just repo-rules-apply  # create or update each by name; one that already matches is left alone
```

どちらも `--repo <owner>/<name>` をとり、デフォルトでは git リモートのリポジトリになります。変更がマージされた後に適用し、`just repo-rules-diff` を再度実行して一致することを確認します。

<a id="commits-and-pull-requests"></a>

## コミットとプルリクエスト

コミットの件名とプル リクエストのタイトルは [従来のコミット ](https://www.conventionalcommits.org/): `<type>(<scope>): <description>` または `<type>: <description>` で、重大な変更の場合はコロンの前にオプションの `!` が付きます。タイプは`build`、`chore`、`ci`、`docs`、`feat`、`fix`、`perf`、`refactor`、`revert`、`style`、`test`のいずれかであり、スコープは小文字です。数字とハイフン。プル リクエストはスカッシュ マージされるため、タイトルは `main` のコミットになります。 `scripts/commit-title.nu` はこれの両方に当てはまります。`commit-msg` フックは各コミットの件名をチェックし、Git がマージ、リバート、または自動スカッシュのために自身で書き込んだものをスキップします。また、PR タイトル ワークフローは、プル リクエストが開かれるか、タイトルが変更されるか、新しいコミットを取得するたびにタイトルをチェックします。

### プルリクエスト前の検証

アプリを変更する可能性のあるプル リクエスト (`.github/workflows/ci.yml` の `changes` ジョブを参照) を開く前に、[Testbox](#remote-development-with-testbox) で変更を実行し、その動作のビデオをプル リクエスト本文に挿入します。散文のみの変更は除外されます。単体テスト、Clippy、または CI に合格しても、これは置き換えられません。 [Testbox検証スキル](../.agents/skills/verify-on-testbox/SKILL.md) には手順があります。

E2E は重要な証拠です。まずそれを拡張し、E2E が到達できない、または特定できないものに対してのみ単体テストを追加し、すでに表示されているものを決して繰り返さないようにします。

<a id="remote-development-with-testbox"></a>

## Testbox を使用したリモート開発

開発シェルには Blacksmith CLI 0.7.54 が含まれています。手動で発送された
`testbox-dev.yml` ワークフローは、使い捨て Apple でネイティブ テストの依存関係をコンパイルします
シリコン ランナーは、コマンドに使用できる状態を維持します。それは告発に続く
テストボックスのセットアップでは、CI と同じ macOS ランナーと Nix セットアップを使用します。

実際の作業 (ビルド、テスト、lint、フォーマット、記録) を実行する CI ジョブは、最大のサーバーで実行されます。
OS の Blacksmith インスタンス。コメントを投稿するだけのジョブは `ubuntu-slim` を使用できます。チェックする
ジョブを追加するとき、または Blacksmith がより大きなランナーを追加するときは、https://docs.blacksmith.sh します。
macOS では、これは `blacksmith-12vcpu-macos-26` であり、同じサイズの macOS 27 ランナーではありません。
27 はコアあたりの速度が遅くなります。 1 つのコミットと 1 つのキャッシュ状態で、CI の `build` ジョブの所要時間は 9 ～ 14% 長くなりました。
macOS 27 では 26 よりも 12 vCPU が搭載されており、リリース ビルドのファット LTO ステップは 12 ～ 17% 長く、
拡張ホスト テストのビルド時間が 18 ～ 19% 長くなります。 12 個の vCPU ランナー上で、拡張機能のホスト全体が呼び出されます
(ソケット、サンドボックスヘルパー、QuickJS、ホストサービス) 27 日の p95 で 560 ～ 653 マイクロ秒かかりました
新しい macOS に移行する前に、`latency` のパリティを含めて再度測定します。

このワークフローがリポジトリのデフォルト ブランチで利用可能になったら、ボックスを開始します
テストするワークツリーのルートから:

```sh
blacksmith auth status
blacksmith --org dupinapp testbox warmup .github/workflows/testbox-dev.yml \
  --ref <pushed-branch> --job dev --idle-timeout 15
tmux='~/.nix-profile/bin/tmux -S /tmp/testbox.sock run-shell -c $PWD'
blacksmith --org dupinapp testbox run --id <id> \
  "$tmux 'nix develop --command cargo clippy --workspace --all-targets -- -D warnings'"
blacksmith --org dupinapp testbox run --id <id> \
  "$tmux 'nix develop --command cargo test --workspace'"
blacksmith --org dupinapp testbox stop --id <id>
```

コマンドは、`PATH` 上の Nix を使用せずに SSH 経由で到着するか、画面録画によりランナーが許可されます。
イメージが仕事を与えてくれる。 `run-shell` は、ジョブが開始した tmux サーバーでジョブを実行します。
環境と許可を取得し、終了ステータスを返します。

CLI は `origin` からリポジトリを検索します。このリポジトリには `dupinapp/dupin` という名前を付ける必要があります。古いものと一緒に
`x-ryoppippi/dupin` URL、ウォームアップは拒否されます。各エージェントまたはワークツリー
独自のボックスと ID を取得します。ワークツリーのルートからコマンドを実行します: CLI ミラー
`rsync --delete` を持つそのディレクトリ (追跡されたファイルと追跡されていないファイルを含む)
Git は無視しません。無視されたビルド ディレクトリはランナー上に残ります。チェックする
最初の実行前にどのファイルがエクスポートされるか。 Git 無視ファイルはそうではありません
他のすべてのローカル ファイルが安全に送信できるという証拠。

反復には Cargo を直接使用します。同期された新しいファイルはディスク上に存在しますが、
リモート Git インデックスには追加されないため、Git フレーク ビルドではこれらを省略できます。貨物
それらを直接読み取り、実行間でボックスの無視された `target/` を再利用します。プッシュ
新しい Nix 入力を必要とする参照をウォームアップする前に。

ボックスには独自の構成とビルド出力が保持されます。 `just e2e` はそこで機能します
`run-shell`: ワークフローは、agent-desktop と ffmpeg をインストールし、`just e2e` で許可を確認します。
最初に実行し、1 つが欠けている場合は停止します。

終了したらボックスを停止します。アイドル タイムアウトはフォールバックであり、ワークフローには
4時間制限。

## 依存関係ビルド

バージョンは `VERSION` にあります ([リリース ](./releasing.ja.md) を参照)。 `nix/cargo-vendor.nix` は、`Cargo.lock` からの Cargo 依存関係をベンダーに提供します。 crates.io パッケージはロック チェックサムによって提供されるため、ロックの変更にはハッシュの更新は必要ありません。 Git パッケージは、そのファイル内のロックされたリビジョンごとのハッシュによって提供されるため、完全にキャッシュされたビルドはクローンを作成せずに評価されます。ロックされたリビジョンにハッシュがない場合、新しいハッシュを取得する方法で評価が失敗します。ワークスペースのすべての Nix ビルドは、その 1 つのベンダー ツリーを使用します。

Flake ビルドは、コンパイルされた依存関係を 4 つの出力 (それぞれ 1 つずつ) に保持します。
リリースバイナリである Clippy とテストである Hawk (ツールチェーンが異なります)、
レイテンシーバイナリ。ソース編集では 4 つすべてが再利用されます。マニフェストのみまたは `Cargo.lock`
変化はそれらを再構築します。 Hawk の依存関係ビルドは固定構成で実行されます。
したがって、`hawk.toml` または `scripts/hawk.nu` を編集すると、それも再利用されます。毎
依存関係のみの出力には `VERSION` ではなくバージョン 0.0.0 という名前が付けられているため、
リリースバンプでもそれらを再利用します。 `checks.<system>.dependency-cache-keys`は失敗します
そうしないなら。 2 つのチェック ビルドではデバッグ情報が省略されており、失敗します。
テストでは、どこでパニックが発生したかを報告する必要はありません。
[Nixキャッシュ実験](../experiments/nix-cargo-cache/README.md)と比較します
source-edit は、元のビルダーに対してビルドします。 `dupin.baseline` はそれを明らかにします
ビルダー。ノンフレーク `default.nix` ビルドでもこれを使用しており、回転方向にクレーンが付いています
`flake.lock` ピン。

<a id="rune-updates"></a>

### ルーンのアップデート

Rune にはリリースがないため、`Cargo.toml` は、Rune のデフォルト ブランチ `dev` の 1 回のコミットで、すべての Rune クレートとすべてのクレート Rune 独自のワークスペース パッチを固定します。アップデートは 3 つのステップを経て行われます。

1. Renovate は、最新の `dev` コミットを週に 1 回 (月曜日、00:00 ～ 06:00 UTC)、rev ごとに書き換える 1 つのプル リクエストとして提案します。 Git コミットにはリリース タイムスタンプがないため、3 日間のリリース期間は適用できません。代わりに、プル リクエストは自動マージされることはなく、人がマージします。
2. そのプル リクエストで、`autofix.ci` ワークフローが `scripts/update-rune.nu` 実行されます。 `Cargo.lock` で Rune のパッケージと、ロックがまだ他の場所から取得している Rune から取得したクレート `[patch.crates-io]` を再ロックし、`nix/cargo-vendor.nix` で Rune のソース ハッシュを再計算し、autofix.ci が結果をコミットします。 `.cargo/config.toml` は、`cargo update` と `cargo add` を、Renovate が待機する同じ 3 日間のリリース期間に保持します (すでに `Cargo.lock` に入っているバージョンは免除されます)。スクリプトは再ロックのためにそれを解除するため、クレートの公開が必要なリビジョンは依然として再ロックされます。その後もパッチが適用されない場合は、Dupin 自身の要件によってバージョンの Rune パッチが除外されているため、クレートにパッチを適用しないままにするのではなく、スクリプトは失敗します。ロックとハッシュが固定されたリビジョンとすでに一致している場合、スクリプトは何も変更せず、ネットワークに到達しないため、ワークフローはすべてのプル リクエストでスクリプトを実行します。
3. CI は、他の変更と同様に結果を構築してテストします。

マージする前に、2 つのリビジョン間の Rune の変更ログ (リポジトリ内の `changelog/unreleased/`) を読み取ります。 Renovate ではクレート Rune のワークスペースに新たにパッチを追加することはできず、[Rune](./rune-workarounds.ja.md) の回避策] のアイテムは不要になる可能性があります。 Rune を手動でバンプするには、Rune を指すすべての Rev を変更してスクリプトを実行します。開発シェルはハッシュが一致するまで評価されないため、nixpkgs とフレークのツールチェーンからツールを取得します。

```sh
nix shell --inputs-from . nixpkgs#nushell .#rust-toolchain --command nu scripts/update-rune.nu
```

<a id="build-caching"></a>

## ビルドキャッシュ

[クレート境界実験](../experiments/crate-boundaries/README.md)
回の代表的な編集。 12 CPU macOS 27 テストボックスでは、増分
UI ファイル編集後、`cargo build -p dupin`、`dupin-core` のセッション コード、または
`dupin-mac` には 2.8 ～ 3.6 秒、`cargo test --workspace --no-run` には 3.1 ～ 4.9 秒かかります。
`cargo clippy` 1.4 ～ 2.8。ドキュメントのみの編集では何も再構築されません。 `build`、`test`、および
`clippy` も何も再構築しないため、それらの間に機能の違いはありません
強制的に再構築します。どのクレートが変更されても、リリース ビルドには 126 ～ 129 秒かかります。
fat LTO はプログラム全体を再コンパイルするためです。これらの数字はノーを正当化します
ビルド時にクレートを分割: `dupin` クレートの編集がすでに最もコストが低くなります。新しい木箱
拡張クレートのように、`serde` と `libc` に依存するリーフを維持する必要があります。
`dupin-core`、`dupin-mac`、またはルーンではなく、そうしてください。例外はコードです
2番目のターゲットのニーズ。 Web サイトの [ランチャーと背景のデモ](#backdrop-demo)
ルーンに依存する `dupin-shader` と `dupin-backdrop` を再利用し、
`dupin-panel`、これはルーンと`dupin-core`に依存します。ウェブサイトの
[外観デモ ](#appearance-demo) は `dupin-settings` を再利用しています。
ルーンと`dupin-core`、設定の独自のページを描画します。これらのクレートは、
`dupin-mac` のないブラウザ。ブラウザは独自のセッション クロックを提供し、
wasm にはデスクトップの壁時計がないため、同期的に検索に応答します。
検索者のスレッドでもありません。

CI の `build` ジョブは、Clippy とテスト、Hawk、リリース アプリを 1 つで構築します
`nix build`。最近成功した 59 回の実行では、そのステップに 143 ～ 191 秒かかりました
(中央値 155) Rust 編集の場合、`Cargo.lock` または
マニフェストが変更され、すべてがキャッシュから取得されるまでに 16 ～ 18 秒かかりました。 17
実行では、Hestia マニフェストにまだリストされているパスをダウンロードできませんでした。
そのパックはキャッシュから追い出されていました。そのうちの 9 人はアプリを再構築しました
Rustに影響を与えない変更。 `Cargo.lock` の変更ごとに約 1 GB のデータが保存されます。
コンパイルされた依存関係。 12 CPU テストボックスで、UI 編集後の同じ手順
163 秒かかり、このステップで構築される 3 つの依存関係出力が一緒に構築されます。
1.19 GB を保持します (デバッグ 406 MB、リリース 384 MB、Hawk 401 MB)。

sccache はローカル ビルドまたは CI 用に構成されていません。 Cargo はワークスペースを構築します
sccache がキャッシュできない、開発プロファイル内でクレートを段階的に作成します。
編集によって再構築されるのはクレートだけです。サードパーティのクレートのみを再生できます
新しいターゲットディレクトリ。で
[12 CPU でのカーゴ キャッシュの実験 ](../experiments/cargo-cache/README.md)
テストボックスは、新しいワークツリーと同様に、新しいパスに新しいターゲットを構築するウォーム キャッシュです。
キャッシュなしの場合は 47.0 ～ 47.4 秒、コールド キャッシュのコストは 6.8 秒です。
もっと。削除されたターゲットが同じパスで再構築された場合にのみ料金が発生します: 21.9
47.3秒に対して。 CI は Nix を通じてコンパイルされ、依存関係の出力全体がキャッシュされます。
代わりに。開発シェルには sccache が含まれていません。よくある開発者
同じターゲットディレクトリを削除して再構築します。必要なく nixpkgs から実行できます。
それをインストールする:

```sh
nix build --inputs-from . nixpkgs#sccache --out-link target/sccache
RUSTC_WRAPPER="$PWD/target/sccache/bin/sccache" cargo build
```

## フォーマット

`nix fmt` は、Nix の場合は nixfmt、deadnix、statix でtreefmt を実行し、JSON、YAML、TOML、および Markdown の場合は Rustfmt、oxfmt (`.oxfmtrc.json` で設定)、Nushell の場合は nufmt、タイプミス (`typos.toml`; タイプミスの修正には人が必要なため、報告のみ)、[コメント]ワークフロー用の lint](#comments) と actionlint および zizmor。 `nix flake check` は、フォーマットされていない状態のままでは失敗します。

開発シェルに入ると、Git フック (`nix/repo-hooks.nix`、[hk](https://hk.jdx.dev) によって実行)] がセットアップされます。各コミットのtreefmt と `gitleaks protect`、各コミット メッセージの [コミット サブジェクト チェック](#commits-and-pull-requests)、各プッシュの `treefmt --fail-on-change` と `gitleaks detect`。コミット時にtreefmtが修正した内容はそのコミットに反映されます。フックは構成ベースのフックであり、Git 2.54 以降が必要です。古い Git は警告なしでそれらをスキップします。クローンのすべてのワークツリーは、チェックアウトしたブランチのフックを実行し、開発シェルが一度開始されるまでコミットを拒否します。 `HK=0` または `--no-verify` でそれらをスキップしないでください。ワークツリーにフックが設定されていないことがコミットによって報告された場合は、その開発シェルに入ります。

すべてのプル リクエストで、`autofix.ci` ワークフローは [Rune ステップ](#rune-updates) の後に `nix fmt` を実行し、autofix.ci は 1 回のコミットで両方の修正をコミットするため、フォーマットされていないファイルは CI に失敗するのではなくフォーマットされて戻ってきます。このフレークは aarch64-darwin のみをターゲットとしていますが、`formatter.x86_64-linux` と同じ Treefmt 設定をエクスポートするため、ワークフローは安価な Linux ランナーで実行されます。 CI の `treefmt` チェックは、autofix.ci がコミットできない場所（アプリがインストールされていないフォークからのプル リクエストなど）や、タイプミス、[コメント](#comments)、actionlint エラー、zizmor の検出結果など、フォーマッタが報告しても修正できないもの）では依然として失敗します。また、ワークフローは、Blacksmith がジョブの Nix ストアを `main` からのみ保存するため、フォーマットやコミットを行わずに `main` にプッシュするたびに実行されます。これがないと、すべてのプル リクエストでフォーマッタ、Nushell、カーゴが再度ダウンロードされます。

<a id="comments"></a>

## コメント

コードにはコメントがありません。コメントは古くなり、修正すべきコードを無視します。名前、タイプ、テスト、またはコミット メッセージでそれを言います。変化の中で読者が必要とするものは `docs/` に入ります。 Treefmt は、[ast-grep](https://ast-grep.github.io) と `nix/comment-lint.nix` のルールを使用して、ドキュメント コメントを含む 1 つで失敗します。抑制することはできず、報告のみであるため、コメントの内容は人によって移動または削除されます。ワークフローの `run` や `just` レシピの本体など、別の言語の文字列内のシェルはチェックされません。

プログラムまたはライセンスに必要なもののみが許可されます: `// SAFETY:` および `/// # Safety`、著作権および SPDX 通知、シバン、`@ts-expect-error`、`oxlint-disable`、`@vite-ignore`、`svelte-ignore` および同様のディレクティブ、JavaScript の JSDoc タイプ、固定された SHA の横にあるアクションのバージョン、Nushell `main` のヘルプ テキスト`just` レシピと `spellchecker:` マーカー。拡張機能 SDK の `dupin.d.ts` とテンプレートは、拡張機能の作成者がエディタでコメントを読むため、コメントを保持します。

## ヘッドレスレンダリング

リリースされたアプリを含む Dupin のすべてのビルドは、Rune のヘッドレス フラグ (`--snap`、PNG にフレームを書き込むための Rune 自身の名前、`--tree`、`--script`、`--realtime`、...; Rune の `crates/rune/README.md`、「エージェント ツール」を参照) を使用します。 `scripts/render.nu` は、`scripts/headless/` から `target/screenshots/` のすべてのシナリオをレンダリングします。

```sh
cargo build -p dupin
nu scripts/render.nu
nu scripts/render.nu --only calendar --theme dark # one scenario, in one appearance
```

`--theme light` または `--theme dark` は外観を修正し、それを各ファイル名に追加します。これがない場合、レンダリングは Mac に従います。レンダリングにはマシンからの実際の結果が表示され、ファイル パスも含まれるため、リポジトリの外に表示されます。カレンダーおよび辞書シナリオでは代わりに固定フィクスチャが使用され、クリップボード シナリオでは `scripts/fixtures/clipboard.json` の履歴が使用されるか、`<name>.clipboard/history.json` ではシナリオ独自のシナリオが使用され、`image` エントリの横に PNG ファイル名が付けられます。スナップショットのリストが `<name>.snapshots/snapshots.json` のシナリオは、スクラッチ ストレージに保存されたスナップショットから始まります。 `<name>.home/` フォルダを持つシナリオは、そのコピーをホームとして実行されます。その `Applications` フォルダ内のアプリは他のアプリと同様に検索され、その `Library/Application Support/Dupin/history.json` は使用履歴であり、アプリのパスの `$HOME` はコピーのパスを表します。シナリオ自体のスナップショット、クリップボード履歴、拡張機能、許可、およびホームは、それ自体の `<name>.toml` 以外では読み取り専用です。ヘッドレス レンダリングは、ウィンドウに液体ガラスが表示されるパネルのプレーン カードを描画します。

PR のスクリーンショット: 本体内のローカル ファイルを参照し、それらを `gh pr create/edit --attach` で渡します。決してコミットしないでください。 gh は、HTML `<img src>` ではなく、Markdown 参照 (`![alt](./shot.png)`) のみを書き換えます。

## ドキュメント サイト

dupin.app/docs はこのフォルダーで、Web サイトの構築時にレンダリングされます (`just website::build`): `website/src/docs/pages.ts` は公開するページをセクションごとにリストし、ox-content は各ページをレンダリングし、サイトの検索用に `docs/` にインデックスを付けます。別の公開されたページへのリンクはサイト上のそのページに移動し、このページ、設計ドキュメント、または `extensions/` などのその他のページへのリンクは GitHub に移動します。新しいユーザー向けページを `pages.ts` に追加します。 Dupin に取り組んでいる人向けのページは GitHub にのみ残ります。

<a id="backdrop-demo"></a>

## 背景デモ

ホーム ページの [Try it live] タブはランチャーのクエリ フィールドを実行し、結果は `scripts/search-quality/corpus.toml` のアプリ名に対して実行されます。 [シェーダーページ](./features/shaders.ja.md) は、組み込み背景とサンプル背景の検索で同じパネルを開始します。 `dupin-web` は、Mac アプリと同じ Rust ビューとセッションを使用して、Rune の Web ターゲットの両方をホストします。ブラウザはプレーン カードを使用し、Return がページ内にメッセージを表示して開く内容を示します。デスクトップ サービス、詳細カード、フォーム、アクション画面は Mac アプリに属します。

`just web-demo` は、`web` プロファイルを使用して `wasm32-unknown-unknown` のデモを構築し、wasm、そのバインディング、インターフェイス ルーンフェッチを `website/public/demo/launcher` に書き込み、[外観デモ ](#appearance-demo) を `website/public/demo/appearance` に書き込みます。 `website/public/demo` はデモごとに 1 つのフォルダーを保持します。サイトはこれを提供し、git は無視します。 Web サイトのワークフローは `website::check` より前に実行されます。ビルドなしでもページは動作し、デモを開始できなかったことを報告します。

<a id="appearance-demo"></a>

## 外観デモ

dupin.app の [Appearance](./features/appearance.ja.md) ページでは、ブラウザで [設定] → [外観] を実行します。ページはコピーではありません。`crates/dupin-settings` は設定のページ フレーム、そのカードが構成されている行、および `appearance::Host` に対して書き込まれる外観ページを保持し、アプリの設定 (`crates/dupin/src/prefs`) とデモ (`crates/dupin-web-appearance`) はそれぞれそれを実装します。アプリは config.toml と Mac から応答します。デモではテーマと背景がメモリ内に保持され、Rune の Web ビルドに埋め込まれた 2 つのフォント ファミリが提供され、Flow、Off、およびサンプル シェーダがリストされます。したがって、外観ページへの変更は両方に影響し、ホストからの新しい何かを必要とする変更は、両方が実装する新しい `Host` メソッドになります。

デモにある 2 つのものはアプリのものではありません。そのプレビューは、アプリの小型パネル (`crates/dupin/src/view/theme.rs` の `theme_preview`) の代用 (`crates/dupin-web-appearance/src/preview.rs`) であり、まだアプリのクレート内にあります。選択した背景をミニチュア内で実行します。アプリのプレビューは静止しています。また、デモには 1 ページしかないため、設定のサイドバーはアプリ内に残ります。

ページごとに 1 つの Rune アプリが実行されるため、各デモは独自の `app.js` を持つ独自の wasm であり、独自のドキュメント ページ上にあります。このサイトには、デモの最初のフレームが描画されるまで設定のスクリーンショットが表示され、JavaScript または GPU がない場所に保持されます。 Rune はアプリ内で <kbd>Tab</kbd> をラップするため、デモはそれを最初と最後のコントロール (`leave_on_tab`) を超えてページに渡し、ページはどの終了フォーカスが (`website/src/client/appearance-demo.ts`) に来たかを通知します。テストでは、名前を付けた 2 つのストップを実際のタブ オーダーの最後まで保持します。ランチャー デモと同様に、その背景はページに表示されている間のみアニメーション化されます。`website/src/client/on-screen.ts` は、デモがビューを離れるか、不活性タブに移動するときに、いずれかのデモの `set_on_screen` に通知します。

## ドキュメント画像

`docs/images` の画像はレンダリングされたものであり、手作業で撮影されたものではありません。 `scripts/docs-images/images.toml` にそれぞれをリストします。 `just docs-images`（`cargo build -p dupin`の後は`nu scripts/docs-images.nu`）は、明暗のすべてを`docs/images/<page>/<name>-<theme>.png`にレンダリングし、oxipngで可逆圧縮し、リストに存在しなくなった画像を削除します。 `--only <text>` は、`<page>/<name>` に含まれるイメージのみをレンダリングします。画像に表示されているものを変更した後、再実行し、結果をコミットします。

すべてのイメージはフィクスチャから取得されるため、どの Mac でのレンダリングでもその Mac のものは何も表示されません。バンドルまたはサンプル拡張機能の独自のフィクスチャ (`dupin ext render` を使用)、またはヘッドレス シナリオが、フィクスチャのドキュメントと使用履歴、リスト名、フィクスチャのクリップボード履歴とスナップショット、および `DUPIN_HEADLESS_APPS=/System/Applications` を保持するスクラッチ ホームで実行されます。ヘッドレス実行では、アプリフォルダーの代わりにその `PATH` スタイルのリストが使用されるため、ストックアプリのみがリストされます。 `dupin ext render` は空に設定します。これは、アプリバンドル `DUPIN_HEADLESS_RUNNING` リストにあるアプリバンドルのみを同じように実行しているものとして扱い、バンドルなしのものは何も実行しないので、アプリの実行中にのみ提供されるアクションは、すべての Mac で同じように表示されます。どちらもシェルの環境を継承しません。各実行では、指定された変数のみが取得されるため、レンダリング Mac 上で設定された `DO_NOT_TRACK` などの変数は描画内容を何も変更しません。 Spotlight はスクラッチ ホームでは何もインデックスを作成せず、一部の Mac では新しいディスク イメージさえもインデックス付けしないため、Spotlight 検索を表示するイメージはありません。ファイル イメージは [最近使用したアイテム] をオンにして、それらのアイテムから開始します。設定ページは `prefs` ウィンドウ (`--window prefs`) から描画されます。

ページには画像が `<picture>` として埋め込まれており、その `prefers-color-scheme: dark` ソースが暗い画像であるため、GitHub は読者のテーマに一致する画像を表示します。

```html
<picture>
	<source media="(prefers-color-scheme: dark)" srcset="../images/calendar/upcoming-dark.png" />
	<img alt="What the image shows" src="../images/calendar/upcoming-light.png" width="680" />
</picture>
```

ピクセルは Mac ごとに異なるため (フォント、アプリのアイコン、GPU)、CI は画像を再度レンダリングしません。 `checks.docs-images` は代わりに `nu scripts/docs-images.nu check` を実行します。リストされたすべての画像、クリップ、コンポジットがそれぞれのテーマに存在し、`docs/images` にはそれ以外は何も保持されず、一部のページ、README、または Web サイトにそれぞれが埋め込まれ、埋め込まれたすべての画像が存在します。

### 複合材料

リストの `[[composites]]` は、README のヒーロー、ホームページのガラス ポスターの `grid` など、レンダリングされるのではなく、他のエントリのファイルから抽出されます。 `just docs-composites` (`nu scripts/docs-images.nu --kind composites`) は ImageMagick を使用して描画するため、ビルドは必要ありません。 `just docs-images` は、画像とクリップの後にそれらを描画します。コンポジットは描画される Mac を必要としないため、`check` はそれぞれを再度描画し、コミットされたファイルが一致しなくなったときに失敗します。WebP エンコーダがマシン間で異なる可能性がある数ピクセルを許容します。いずれかのソースを再度録音した後、`just docs-composites` を実行します。

### クリップ

同じリストの `[[clips]]` は短い録音です。それぞれがその `steps` (入力したテキスト、キー、待機) をヘッドレス `--realtime` 実行でパネルに再生し、画像と同じスクラッチ ホームで、明暗で `docs/images/<page>/<name>-<theme>.webp` を保存します。 `just docs-clips` (`nu scripts/docs-images.nu --kind clips`) はクリップのみをレンダリングします。 `just docs-images` は両方をレンダリングします。 Rune は 10 fps および 1.25 倍のスケールでフレームを書き込み、各クリップはフレーム内でパネルが到達する最下端までカットされ、パネルの下のキャプションに、押された各キー (`⇥ Tab`、`⌘K`) またはそれまでに入力したテキスト (`type: cal`) の名前が表示されます。 ImageMagick は、開発シェルが `DUPIN_CAPTION_FONT` として提供するキャプションを Inter で描画し、`img2webp` でフレームを非可逆アニメーション WebP としてエンコードします。最後のフレームを繰り返すフレームにはコストがかかりません。クリップは、次の 2 つの WebP ファイルの `<picture>` として、画像と同様に埋め込まれます。

```html
<picture>
	<source media="(prefers-color-scheme: dark)" srcset="images/tutorial/apps-dark.webp" />
	<img alt="What the clip shows" src="images/tutorial/apps-light.webp" width="680" />
</picture>
```

ビデオではなくアニメーション WebP。同じ Markdown が GitHub で読み取られるため、Issue または Pull Request にアップロードされたファイルに対してのみ「0」が表示され、リポジトリ内のファイルには決して表示されません。 GitHub はアニメーション化された WebP を画像として表示します。また、現在のすべてのブラウザでも同様に、プレーヤーや自動再生ルールはありません。 Spotlight はレンダリングする Mac 独自のインデックスから応答するため、クリップは Spotlight 検索 (空のクエリのスペース、または `in`) に入力してはなりません。ファイル クリップは最近使ったアイテムをオンにし、代わりにそれらのアイテムとフォルダーの参照から開始し、スクラッチ ホームのみを読み取ります。

Web サイトのホームページでは、ページ `home` で独自のクリップを再生します。デモのタブ (アプリ、ファイル、ファイル内、辞書、キーワード、クリップボード) ごとに 1 つずつ、液体ガラス上で再生されます。 GitHub 外部のページではビデオを再生できますが、これは各フレームのすべてのピクセルを変更する背景にアニメーション化された WebP のバイトの一部を必要とするため、これらの設定 `video = true`: `ffmpeg` は、ページの黒 (`background`) 上のフレームを H.264 MP4 としてエンコードし、最後のフレームは `<name>-<theme>-poster.webp` として保存され、ビデオの再生前にページに表示され、その場所に縮小表示されます。動き。 `themes = ["dark"]` はサイトが使用するテーマのみをレンダリングし、`scale` はスケールを設定し（テキストが Retina 画面上で鮮明に保たれるように 2）、`backdrop` はヘッドレス スタンドインが描画されるシェーダに `config.toml` と同様に名前を付け、`captions = false` はキャプションをオフのままにします。 Web サイトは、提供元のパス (`/docs/images/home/apps-dark.mp4`) にある各ファイルに名前を付け、それらを埋め込みとしてカウントします。

### 液体ガラスクリップ

ヘッドレス レンダリングでは、液体ガラスを不透明なフォールバックとして描画します。これは、液体ガラスの背後に屈折するデスクトップがないため、代わりに `glass = true` とマークされたクリップが実際のアプリから記録されます。 `just docs-glass` (`nix build .#dupin` 以降は `nu scripts/docs-glass.nu --app result/Applications/Dupin.app`) には、macOS 26 以降のダーク モード、および画面録画とアクセシビリティがすでに許可されている端末が必要です。どちらも要求することはありません。クリップごとに、バンドルの `dupin` を独自のインスタンスとして開始します。ヘッドレス クリップが使用するスクラッチ ホームと設定、`DUPIN_RECORDING=1`、ホットキーなし (そのため、既に実行されている Dupin は独自の設定を保持します)、独自の `XDG_RUNTIME_DIR` とテレメトリはオフで、シェル環境の他の何も使用しません。壁紙を表示する境界のないウィンドウで画面を覆うため、デスクトップの画像は決して変更されません。 ffmpeg で画面を記録します。 `dupin open` でパネルを開きます。システム イベントを通じてクリップのステップをその時点で押します。そして、録画をパネルとその周囲の壁紙に切り取り、以下と同じキャプションを付けて、`just docs-clips` がレンダリングするファイルに追加します。そのログ、スクラッチ ホーム、生の記録は、次回実行するまで `target/docs-glass` に残ります。 `DUPIN_RECORDING=1` は、ヘッドレス実行と同じように実際のアプリにフィクスチャを描画させます。フォルダ `DUPIN_HEADLESS_APPS` 名のみをスキャンし、スクラッチ ホームにアイテムがないキーチェーンではなく使い捨てキーの下で、スクラッチ ホームの使用履歴が移行されるストレージを開きます。これは、起動の `HOME` がアカウント独自のものではない場合にのみ有効になります。 `HOME` は、浮遊変数を無視し、ユーザーのアプリや履歴を非表示にすることはありません。そのクリップボード履歴はフィクスチャのものであり、スクラッチ ストレージにシードされており、記録が読み取ることを許可してはいけない実際のペーストボードを監視することはありません。カレンダー検索では、ヘッドレス カレンダーの備品が配置されている日に表示されますが、Mac のカレンダーを読み取ったり、カレンダーへのアクセスを要求したりすることはありません。

壁紙はマニフェストの `wallpaper`、クリップ独自の `wallpaper`、または各クリップの `--wallpaper` です。ImageMagick によって描画されたプリセットで、それぞれ空、太陽または月、層状の山の尾根、樹木限界線と湖 (`dusk`、デフォルト、`lagoon` は 1 日、`night`) の風景であり、そのエッジとガラスが目に見えてぼやけたり曲がったり、または画像へのパスをコントラスト付けします。ここで作成された壁紙のみが公開されます。 macOS 自体は Apple のものです。

`docs/images/glass.json` には、この方法で記録された各クリップが、macOS のバージョン、壁紙、画面スケールとともにリストされます。 `just docs-clips` はそれらを保持し、残りをその代わりに `backdrop` (フロー) 上にヘッドレスでレンダリングします。Web サイトには、どのタブがフロー上でヘッドレス録画であるかが記載されています。 `glass = true` ではないクリップがリストされている場合、`check` は失敗します。

`Docs glass` ワークフロー (`.github/workflows/docs-glass.yml`) は `blacksmith-6vcpu-macos-latest` ランナーでも同様に実行され、GUI セッションで macOS 26 を実行し、E2E ジョブが依存するランナーの画面記録とアクセシビリティを付与します。これをディスパッチし (オプションで `only` または `wallpaper` を使用)、次に `gh run download <run> --name docs-glass --dir docs/images` を実行し、 `just docs-composites` を実行して結果をコミットします。レコーダーを変更するプルリクエストでもレコーダーが実行されます。ランナー自身のディスプレイは 1920×1200 のフレームバッファで 1X で 2X モードはありません。そのため、CI では、レコーダーは 1440×1000 の仮想ディスプレイを追加します。このディスプレイは、すべてのクリップがデモ フレームの形状に合わせてカットされるのに十分な高さで、2X (許可を必要としないプライベート `CGVirtualDisplay`) になります。これをメイン ディスプレイにして、ランナーのディスプレイをミラーリングするため、クリップはクリップと同じくらい鮮明になります。 Retina Mac です。これは `CI` が `true` の場合にのみ行われ、使用中の Mac では決して行われません。また、ランナーでは透明度を下げる (`defaults read com.apple.universalaccess reduceTransparency` プリント `1`) がオンになっており、これにより液体ガラスが固体パネルになるため、CI ではレコーダーがそれをオフにし、ジョブのコントラストを上げるをオフにします。使用中の Mac では、それらのみが報告されます。

## ネイティブ E2E 証拠

スイートはアプリを 2 回起動することで実行されます。 2 つ目は記録 (`run-suite --recording`、独自のホームを持つ) で、ランナーがカレンダー イベントを持つ唯一の方法です。これにより、フィクスチャ イベントのカレンダー検索が開き、⌘K からのデザイン レビューの Google Meet 通話に参加します。Dupin のトレースは、macOS が保持されているリンクを `meet.google.com` に取得したことをホストのみで示す必要があります。企業独自の `acme.zoom.us` などのホストであっても、他の場所ではユーザーのものであるため、記録だけでそのホストを追跡できます。どのアプリがリンクを開くかは Mac の選択なので、ステージでは最前面に表示されたアプリのスクリーンショットのみが撮影されます。そのスクリーンショットとビデオは、「3」という名前での最初の起動の横にあります。

CI は、スクリーンショットと MP4、MOV、または WebM 録音を `e2e-media` に収集します。
ログと詳細な応答は`e2e`に記載されています。レポートワークフローは同じ本文を使用します
PR コメントとコミット コメント: 画像はインラインでレンダリングされ、記録は使用されます。
GitHub のビデオプレーヤー。既存の `e2e-screenshots` 実行は引き続き読み取り可能です。

添付ファイルの自動アップロードにはオプションのリポジトリ シークレットが必要です
`E2E_ASSET_TOKEN`、承認された GitHub OAuth または個人アクセス トークンを含む
リポジトリへの書き込みアクセス権を持ちます。通常の `GITHUB_TOKEN` は、
コメントを投稿できますが、現在ユーザーの添付ファイルをアップロードできません。アップロード認証情報がありません
自動的に作成されます。それがない場合、またはアップロードが失敗した場合、コメントは保持されます。
メディアのダウンロードとログ。インライン アップロードは、ソースが以下の実行に限定されます。
リポジトリはこのリポジトリです。フォーク PR はダウンロード リンクを保持します。
投稿者が制御するファイルをアップロード アカウントで公開します。

特権レポート ジョブはデフォルト ブランチのみをチェックアウトし、実行されません。
PRコード。そのアップローダーは、安全な名前を持つトップレベルの通常のメディア ファイルを受け入れます。
一致する署名、最大 50 ファイル、画像あたり 10 MB、またはビデオあたり 100 MB。 GitHub
より低いアカウント制限が課される場合があります。アップロードされた URL は GitHub に属している必要があります
アタッチメントサービス。オプションのセットアップ、ダウンロード、アップロード操作には制限があります
タイムアウトになるため、結果とフォールバック リンクを投稿する時間を残します。生の
アップロード プロトコルは GitHub CLI 2.104.0 に従っており、
文書化された REST 契約ではないため、互換性障害の場合は同じフォールバックが使用されます。

ローカル検査の場合、アップローダーはデフォルトでネットワークなしの JSON マニフェストを使用します。
アクセスします。明示的なアップロードは呼び出し元の環境から `GH_TOKEN` を読み取ります。

```sh
nu scripts/e2e-assets.nu dupinapp/dupin target/e2e
nu scripts/e2e-assets.nu dupinapp/dupin target/e2e --upload
nu scripts/tests/e2e-assets.nu
```

ネイティブ CI スイートは、実際の対話の最初の 45 秒も記録します。
パネルを呼び出し、検索語を 1 文字ずつ入力し、
結果と電卓を開きます。 `--record` はランナーの既存のスクリーンを使用します
録音助成金;権限を要求したり変更したりすることはありません。それは、
キーを送信する前に最初のフレームをエンコードするための FFmpeg AVFoundation キャプチャ。それ
音声なしで画面をキャプチャし、制限された 45 秒の H.264 MP4 を書き込みます。
接続する前に、その期間とフレーム数をチェックします。プロセスの期限
境界キャプチャの失敗。ログと拒否された映像は完全なアーティファクトに残ります。
シナリオ失敗後も含みます。ローカル実行は明示的に実行された場合のみ記録します
`--record` が与えられる。使い捨ての機械を使用します。ネイティブのキャプチャとエンコーディングは次のとおりである必要があります。
CIによって検証されました。

## ピークメモリ

Dupin の物理的なフットプリントは、描画中に約 225 ～ 240 MB でピークに達しますが、その後約 30 MB に戻ります。ピークの大部分は Apple GPU ドライバーのものです。作業のサイズに関係なく、エンコーダーの種類ごとにプロセスに 1 回ずつ課金されます。レンダー パスの場合は約 185 MB、ブリット エンコーダーまたはコンピューティング エンコーダーの場合は約 135 MB です。 GPU がアイドル状態になってから 1 秒以内に充電が解放され、次のフレームで再び充電されます。 AppKit で描画されたランチャーは、WindowServer がプロセス外でレイヤーを合成するため、これを支払いません。

Dupin のフレームはレンダー パスのみを開くため、レンダー パスの料金のみを支払い、Dupin が Metal で描画している限り料金は残ります。 Dupin 自体はブリットをエンコードせず、Rune 253f4d6b ([anomalyco/rune#1821](https://github.com/anomalyco/rune/pull/1821)、クローズ [anomalyco/rune#1753](https://github.com/anomalyco/rune/issues/1753)) 以降、Rune の Metal バックエンドもエンコードしません。CPU が埋めるテクスチャは共有ストレージに存在し、所定の場所に書き込まれます ([anomalyco/rune#1764](https://github.com/anomalyco/rune/pull/1764))。プライベート レンダー ターゲット (オフスクリーン ターゲット、孤立したレイヤー、ブラー、背景のピラミッド) は、ゼロ化ブリットの代わりに最初のレンダー パスによってクリアされます。 `-[AGXG17XFamilyCommandBuffer blitCommandEncoder]` の lldb ブレークポイントは、`--snap` を使用しないヘッドレス実行中に停止しなくなりました。それまではフレームもブリットの料金を支払い、ピークは約 360 ～ 395 MB でした。フレームを読み戻すためのブリットはまだ `--snap` だけなので、これを使用したヘッドレス実行は、使用しない場合よりもピークで約 135 MB 高くなります。

`scripts/footprint.nu` は、`--snap` なしで各ヘッドレス シナリオを実行し、ドライバーの料金を含むピーク フットプリント全体が `--budget` (デフォルトでは 270 MB) を超える場合、または `empty` シナリオよりも `--share` (30 MB) を超えて増加する場合に失敗します。設定されている M5 Max では、`empty` のピークは約 225 MB で、最もビジーなシナリオはその約 17 MB 上です。そのため、フレーム パスに戻るブリットは、各シナリオで約 135 MB のコストがかかり、予算を達成できません。どのシナリオでも同じドライバー料金が支払われるため、シェアは GPU ではなく Dupin 自身のメモリを測定します。ピーク全体の予算は 1 台の Mac とビルド構成にのみ適用されるため、他のものには `--budget` を渡します。

```sh
cargo build -p dupin
nu scripts/footprint.nu
```

## 召喚のタイミング

`DUPIN_TRACE=1` は、起動ホットキーが登録されたとき、および呼び出しごとに、ホットキー ハンドラーが実行されたときと次のフレームが描画されたときを、ウィンドウが画面に到達したときの外部測定値と一致する実時間とともに出力します。記録では、macOS が使用した各保持リンクのホストも出力します。

## キー押下遅延

`scripts/latency.nu` は、Dupin がキーを入力してから、新しいクエリに対するすべてのプロバイダーの結果を表示する最初のフレームまでにかかる時間を測定します。これは、ヘッドレス レンダリングと同じフィクスチャ (カレンダー、辞書、クリップボード) に対して、Rune のスクリプト キーを使用してヘッドレス `--realtime` 実行を駆動します。ウィンドウのキーと同様に、クエリ フィールドとセッションに到達します。そのため、権限は必要ありません。 `DUPIN_LATENCY=<file>` では、ヘッドレス実行でクエリの編集ごとに 1 つの JSON 行を書き込みます。ウィンドウがそれを書き込むことはありません。

```sh
cargo build --profile latency -p dupin                       # target/latency/dupin
nu scripts/latency.nu run                                    # target/latency/results.json
nu scripts/latency.nu run --only calendar --runs 1           # a quick look at one feature
nu scripts/latency.nu compare main.json pr.json              # fails on a p95 regression
nu scripts/latency.nu parity target/latency/results.json     # extensions against native
```

`nix build .#dupin-latency` は、リソースがリポジトリの `extensions/` を保持する `Dupin.app` 内に同じバイナリを構築するため、リリースされたアプリと同様にバンドルされた拡張機能を実行します。 1 つの外側では、ソース ツリーから離れて構築されたバイナリでは何も見つかりません。 `latency` プロファイルは、シン LTO とシンボルが保持されたリリース プロファイルであるため、数値は 1 台のマシン上のそのプロファイルのビルド間でのみ比較できます。

`scripts/latency/scenarios.toml` の各シナリオでは、機能、未測定のプレフィックス (`cal `)、および一度に 1 回のキー入力で測定される文字 (`rev`) に名前が付けられます。機能の各実装には、それに応答するプロバイダーと、拡張機能の場合はその背後にある 3 つ (Dupin に同梱されているものは 4 つ) の名前が付けられます。測定されたキー押下が、そのパッケージによって応答されたプロバイダーを検索しなかったり、Dupin 自体によって応答されたプロバイダーが検索されなかった場合、または測定された文字全体がそこからの行を示さなかった場合、実行は失敗します。そのため、その機能に到達しないシナリオは、その機能の測定として合格できません。ヘッドレス実行ではプログラムやアプリのリストに到達しないため、Running Apps のようにカタログに必要なパッケージはフィクスチャに対して測定されます。その実装の `extensions` フォルダには `.headless-fixture.json` と `{ "name": <bundled package>, "fixture": <file beside it> }` のみが保持され、その応答 (`exec` を含む) はすべてのホスト要求に応答し、`dupin ext render` がフィクスチャを渡すときにその同意によってパッケージがオンになります。応答しない機能を変更するパッケージ (デフォルトの種類アクションをメイン検索のアプリ行に追加するなど) は、その機能を `enables` にリストするその機能のネイティブ実装のバリアントによって測定されます。実行によりブローカーのベース (構成の横にある `extension-grants.toml`) で有効になり、プロバイダーは引き続き Dupin 自体によって応答され、すべてのパスは有効な各パッケージからの行またはその種類アクションを保持する行で終了する必要があります。これはヘッドレスです。実行のレイテンシ サンプルが `composed` と表示される場合、実行は失敗します。 `parity` は、`search.running-apps` が `search` に保持されるのと同様に、同じ実行のネイティブ実装に対するそのようなバリアントを保持します。組み込みコマンドの場合、バンドルされた拡張機能が応答し、そのパッケージの行のみがプロバイダーのものとしてカウントされます。コマンドは、パッケージがオフ、欠落、または失敗したときに独自の行を表示します。また、その行は予算を十分に満たすほど安価です。実行では、シナリオを 16 回測定せず、その後 18 間隔で 17 回のキー押下 (デフォルトでは 210) が測定されるまで測定します。各シナリオは、それぞれ新しいプロセスで 19 回 (デフォルトでは 3 回) 実行され、報告されるすべての数値は実行自体の中央値であるため、共有マシンの残りの部分によって妨害された 1 回の実行によって結果は変わりません。結果が描画される前にキーを押した場合、待ち時間は発生しません。 1% を超えるとギャップが短すぎるため、実行は失敗します。

各シナリオの結果は、合計の p50、p95、p99、および各ステージの p50 と p95 を示し、それらを合計すると次のようになります。

- `dispatch_ms`: 編集から検索まで、プロバイダーの作業者に渡され始めます。
- `provider_ms`: そこから最後のプロバイダがワーカーを離れる最終配信まで。生の行の`providers`にはそれぞれの時間があります。
- `merge_ms`: そこから、完成したランク付けされた結果を保持するセッションへ。これには、UI スレッドの待機が含まれます。UI スレッドは、ウィンドウのウェイクアップと同様に、ヘッドレス実行で配信によってウェイクアップされます。
- `layout_ms`: そこから次のフレームが構築、レイアウト、エンコードされます。

`compare` は、ベースラインに対する候補結果セットをシナリオごとに保持し、候補の p95 がベースラインを `--tolerance` パーセント (デフォルトでは 10) または `--floor` (1 ミリ秒) のいずれか大きい方を超えた場合に失敗します。 `--report` は比較を失敗せずに出力します。 `--baseline-implementation` と `--candidate-implementation` は、結果セット全体で 2 つの実装を比較します。

シナリオの ID は、ユーザーが入力した内容に名前を付けるものであり、それに応答するコードの名前ではありません。バンドルされた拡張機能がネイティブ機能を置き換える場合は、それを有効にする構成を使用して、同じ機能の下のネイティブ実装の横でそれを宣言します。

```toml
[features.clipboard.extension]
config = "scripts/latency/clipboard-extension.toml"
provider = "<the extension's command id>"
package = "<its package id>"
extensions = "scripts/latency/clipboard-extension.extensions"
```

その機能のすべてのシナリオは、同じ ID の下で拡張機能でも実行され、その p95 がネイティブの値を 10% または 0.5 ミリ秒のいずれか大きい方を超えた場合、`parity` は失敗します。ネイティブの p95 は CI 実行間で約 4 分の 1 ミリ秒しか変化しないため、そのフロアは半分の `compare` であり、1 ミリ秒であれば 1.4 ミリ秒のシナリオのポートは 70% 遅くなります。それがネイティブ実装を削除するためのゲートです。削除されると、拡張機能は、電卓、カレンダー検索、クリップボード履歴、辞書、スニペットと同様に、シナリオを機能の唯一の実装として保持します。代わりに、ポートはネイティブ実装を 2 つ使用し、変更内容のみに名前を付けることができます。 `settings` は、開始元の構成にマージされます。

```toml
[features.notes.extension]
extends = "native"
settings = { extensions = true, notes = { enabled = false } }
provider = "extension.notes"
package = "notes"
extensions = "scripts/latency/notes.extensions"
```

Dupin がネイティブに持っていなかった機能を追加するバンドルされた拡張機能には、同等性を維持するためのネイティブ実装がありません。代わりに `budget_ms` を宣言し、p95 がそれを超えると `parity` が失敗します。絵文字と記号は 5 ミリ秒に抑えられます。

```toml
[features.emoji.extension]
config = "scripts/headless/config/dupin/config.toml"
provider = "extension.emoji"
package = "bundled:emoji"
budget_ms = 5.0
```

ヘッドレス実行にはディスプレイがないため、パネルにはデフォルトの 416 ポイントのリスト (8 行) がレイアウトされます。実装の `display` は 1 をシミュレートします。 `run` はそれに `DUPIN_HEADLESS_DISPLAY` を設定し、使用可能な領域の `<width>x<height>` ポイントを設定し、パネルは同じ配置を通じて、実際のディスプレイの場合と同様にその領域からリストのサイズを決定します。 `search-tall` は、1728×2560 ディスプレイ上のメイン検索を測定します。そのリストは最大 832 ポイント (16 行) に達するため、より多くの行を描画しても、キーを押すたびに気付かずに速度が低下することはありません。 `display` は `scripts/latency/measure.nu` の外側に設定されているため、どのシナリオの `benchmark` フィンガープリントも変更されません。

レイテンシー ゲートには、`dupin` クレートのテストにおける動作ツインがあります。`extensions::parity::Parity` は、ネイティブ プロバイダーとポートを、クエリのリストに対して同じ行、セクション、詳細、およびアクションに保持します。 `scripts/latency/catalogue.extensions` には、キーワード (`catalogue`) およびメイン検索 (`search-catalogue`) で測定された 5,000 アイテムの `items()` パッケージが含まれています。どちらも組み込みを置き換えるものではないため、どちらも同等のネイティブ実装を持たず、どちらも 5 ミリ秒のバジェットに抑えられます。

### ネイティブベースライン

ポートが到着し、そのネイティブ実装が削除されると、CI にはそれを保持するネイティブ実行がなくなります。次に、`parity` は、各シナリオを `scripts/latency/native-baseline.json` に記録されたネイティブ結果に保持します。このネイティブ結果は、ネイティブ実装が含まれた最後のコミットからのものであり、同じ許容範囲を持ちます。そこに記録された実行で測定されないシナリオはチェックに失敗するため、シナリオを削除したり名前を変更したりしてもポートが測定されなくなることはありません。同様に、実行時にネイティブ結果がなく、ベースラインが記録されず、「2」も失敗しないネイティブ以外の実装では、ベースラインを記録せずにネイティブ実装を削除しても、ポートを取り出すことはできません。

記録された各結果には、測定内容の `benchmark` フィンガープリント (`scripts/latency/measure.nu` (空白行ではなくコード)、共有クリップボード フィクスチャ、シナリオの `prefix` および `typed`、および実行の設定) も含まれます。すべての「4」結果には、実行したベンチマークのフィンガープリントが含まれており、「5」は、ポートのフィンガープリントと異なる記録されたベースラインを拒否するため、シナリオの測定方法を変更しても、新しいベンチマークが再現できない数値にポートを保持したままにすることはできません。各実装の独自の構成はパリティの比較対象であるため、その一部ではありません。

記録された数値は別の実行から得られ、あるランナー クラスのマシンの速度は許容値を超えています。同じネイティブ シナリオの p95 は実行間で 4 分の 1 異なり、それ自体がポートが通過するかどうかを決定します。したがって、各エントリはその `control`、つまり同じ結果内の各ネイティブ `search` シナリオ (`scripts/latency.nu` の `CONTROL`) の p95、およびそれらの中央値も記録します。 `parity` は、許容差を適用する前に、記録された p95 にこの実行の中央値制御 p95 を乗算し、そのテーブルには記録された p95、その `scale` とその結果の `limit_ms` が表示されます。それぞれに独自のノイズがあるため、コントロールは 1 つのシナリオではなく、すべての 7 つのシナリオの中央値になります。制御なしで記録されたエントリ、または制御シナリオの 1 つが欠落している実行は、記録されたベンチマークとは別のベンチマークで測定された制御シナリオと同様に失敗します。実行自体のネイティブ結果に保持されているペアはスケーリングされません。

ネイティブ実装を削除する機能のベースラインをプル リクエストに記録し、`parity` が機能が古いと報告したとき、またはランナー クラスや公平な比較の意味が変更されたときに再記録します。

```sh
# Measure the last commit with the native implementation; each run is the median of three.
# `ref` may be a short SHA, a branch or a tag; each dispatch runs to completion on its own.
gh workflow run latency.yml --ref <your branch> -f ref=<last native commit>
gh run download <run id> --name latency --dir target/latency/native-1
# Repeat for more runs if you like, then record the median of each figure:
nu scripts/latency.nu baseline dictionary target/latency/native-*/results.json
```

アプリのみ `ref` から提供されます。ワークフロー、その `just` レシピ、`scripts/latency.nu`、`scripts/latency/measure.nu`、クリップボード フィクスチャ、およびシナリオは、ワークフローが実行されるブランチから取得されるため、コミットにはそれらのいずれも必要ありません。ワークフローは `ref` を `target/native-at` にチェックアウトし、そのチェックアウトの `.#dupin-latency` (`just latency-build ./target/native-at`) をビルドして `scripts/latency.nu run --native-at target/native-at` を実行します。これは、ブランチのシナリオに基づいて、チェックアウトの `scripts/latency/scenarios.toml` が宣言するネイティブ実装を、そこから読み取られた構成および `extensions` フォルダとともに測定します。 `prefix`と`typed`。コミットした結果の名前。それぞれには、ポートの比較対象であるブランチのベンチマークのフィンガープリントが含まれます。レイテンシ ベンチマーク (#233) が成功して以来、すべてのコミットで `.#dupin-latency` がビルドされ、そのファイル内でその実装が宣言されます。古いものには測定するものが何もなく、`run`はそう言います。

Blacksmith テストボックスも同じ方法で測定します。ボックスをウォームアップし、ブランチとその横のコミットをチェックアウトし、結果ごとに `just latency-build <checkout>` を実行してから `nu scripts/latency.nu run --bin result-latency/bin/dupin --native-at <checkout>` を 1 回実行します。コントロールは、各結果が機能とコントロールを一緒に測定する限り、どちらのマシンの数値も使用できるようにします。

`baseline` は、その機能のエントリのみを置換し、それらの元のコミット、フィンガープリント、およびコントロールを記録します。 `parity` はテーブル内のコミットに名前を付けます。フィンガープリントが含まれていない結果、またはシナリオに複数のフィンガープリントが含まれている結果、およびすべての機能と同じ 2 つのシナリオが測定されていない結果は拒否されます。必要な変更を加えてファイルをコミットします。

ネイティブ実装がなくなった後にベンチマークが変更されると、ベースラインは古くなります。ベンチマークを変更するワークフローを同じ `ref` でブランチにディスパッチし、結果を記録します。古いコミットはブランチのベンチマークによって測定されます。アプリを変更するためだけに古いコミットから分岐し (ポートが現在実行されている依存関係に移動するなど)、そのブランチのヘッドを `ref` としてディスパッチします。測定するネイティブ実装はその `scripts/latency/scenarios.toml` で宣言されているものであるため、ベンチマークにパッチを適用する必要はありません。ビルドするバイナリは引き続きブランチのハーネスを実行する必要があります。アプリからの新しいものを必要とするベンチマークは、それより前のコミットを測定できません。ランの測定方法の一部は、フレームの `poll` (`crates/dupin/src/ui/search.rs` の `settle_headless`) 内に収まるヘッドレス検索など、`rune::tooling::is_headless()` の背後にあるアプリ内にあります。変更された場合は、その変更を各ベースラインのブランチにも適用し、再度記録します。これは、古いパスを通じて測定されたベースラインは、そのフィンガープリントの読み取りとは異なる測定値であるためです。コントロールによるスケーリングではそれを補うことはできません。コントロールは同じパスを支払いますが、追加されるのは作業の一部ではなく独自の待機であるため、スケールによってシナリオの実際の作業も縮小されます。

CI は、アプリが変更された可能性がある場合 (`docs/`、`experiments/`、`website/`、`telemetry/` およびトップレベルのマークダウン ファイルを超えるプル リクエスト。`.github/workflows/ci.yml` の `changes` ジョブを参照) および `main` で、レイテンシ ワークフローを `latency` ジョブとして実行します。 `results.json` を `latency` アーティファクトとしてアップロードします。パリティ チェックはジョブに失敗し、必要な `e2e` ジョブは `latency` に合格しない限り失敗するため、ネイティブ実装より遅れているポートはマージできません。上記のように、ベースラインを記録するためだけに `latency.yml` を単独でディスパッチします。

プル リクエストは `main` と比較されますが、共有ランナーのノイズは多くの実際の変更よりも大きく、速度の低下はそれだけの価値があるため、失敗することはありません。 `scripts/latency.nu fetch-main` は、プル リクエストのマージ コミットが存在する `main` コミットでの CI 実行の結果、またはその実行で何も測定されなかった場合は、測定された最新の `main` 実行の結果をダウンロードし (`scripts/main-build.nu` のサイズ レポートと同じ選択)、ジョブはそれらを `latency` アーティファクトに `main.json` としてアップロードします。 `scripts/latency.nu report` は、メインの数値にこの実行のメインに対するネイティブの中央値 `search` p95 を乗算した後、`compare` の許容範囲、メインの p95 の 10% または 1 ミリ秒のいずれか大きい方で各シナリオを保持します。`parity` は記録されたベースラインをスケーリングするため、遅いランナーは遅いプル リクエストとして読み取られません。 `search` シナリオ自体は、スケールがそれらで作られているため、メインのスケールなしのままに保持されます。速度が遅い場合、キーを押すたびにスケーリングによって速度低下が隠れてしまう可能性があるとコメントに記載されています。

比較はジョブの概要に進み、レイテンシ コメント ワークフロー (`latency-comment.yml`) によってプル リクエストの 1 つのコメント (`<!-- dupin-latency -->`) が最新の状態に保たれます。何も遅い場合は 1 行になり、すべてのシナリオの数値が崩れます。何かがある場合、各遅いシナリオにその変化をミリ秒とパーセントで示し、そのほとんどが含まれるステージを示し、メインのステージに対する各ステージの p95 を表示し、何をすべきかを示します。そのステージから始めて、キーストロークごとのパスでプル リクエストの変更を確認します。ジョブを再実行してノイズを排除します。 `run --only <feature>` と `compare` を使用して 1 台のマシン上の両方のコミットを測定します。または、プル リクエストで速度低下が意図されている理由を述べます。折りたたまれた JSON ブロックは、エージェントが解析できるように、遅いシナリオ、そのデルタおよびステージを繰り返します。サイズのコメントと同様に、ワークフローは `workflow_run` で実行され、デフォルト ブランチのコードのみが実行され、`report` は名前がシナリオ名ではない、または数値が時間ではない結果を拒否します。

プル リクエストに取り組んでいるかレビューしているエージェントは、作業が完了したと判断する前に、そのレイテンシ コメントを読み、フラグが立てられたシナリオを調査する必要があります。

```sh
nu scripts/latency.nu fetch-main dupinapp/dupin <commit> --out target/latency/main.json   # needs gh
nu scripts/latency.nu report target/latency/results.json target/latency/main.json
```

このリポジトリのスクリプトは Nushell で書かれています。

## アプリのサイズ

CI の `build` ジョブは、すでに構築されている `nix build .#dupin` バンドル、`scripts/package-app.nu` が署名して出荷するリリース プロファイル (ファット LTO、1 codegen ユニット、ストリップ) を測定するため、2 番目のビルドは作成されません。 `scripts/size.nu measure` は、`Contents/MacOS/dupin`、`Dupin.app` 全体、リリースの `Dupin.zip` のように作成された zip (`ditto -c -k --keepParent`)、およびリソースのバイトを記録します: バンドルされた拡張機能 (それぞれも)、`ThirdPartyNotices.txt`、EFF ワード リスト、アイコン、その他すべて。リリース コピーは、開発者 ID 署名と公証チケット (数 KiB) だけが異なります。 CI は、`main` およびプル リクエストのすべてのビルドからの図を `size` アーティファクトとしてアップロードします。

プル リクエストでは、`scripts/size.nu report` は、プル リクエストのマージ コミットが存在する `main` コミットでの CI 実行、`main` とのマージ ベース、またはその実行が何も測定しなかった場合 (キャンセルされた、または完了していない) には、測定した最新の `main` 実行と比較し、どちら (`scripts/main-build.nu`、レイテンシ比較で共有される) を示します。比較はジョブの概要に進み、サイズ コメント ワークフロー (`size-comment.yml`) によってプル リクエストの 1 つのコメントが最新の状態に保たれます。 1% または 100 KiB を超える増加がマークされますが、サイズは情報提供であり、何も失敗しません。コメント ワークフローは `workflow_run` で実行されるため、フォークからのプル リクエストに対してもコメントできるトークンがあります。デフォルトのブランチのコードのみを実行し、`report` はプル リクエストの数値をデータとして読み取り、認識している名前でのバイト数全体ではないものを拒否します。 `main` の数値のみが記録されます。

```sh
nix build .#dupin
nu scripts/size.nu measure result/Applications/Dupin.app --out target/size.json
nu scripts/size.nu report target/size.json                              # the sizes alone
nu scripts/size.nu report target/size.json --repo dupinapp/dupin    # against main's (needs gh)
```

クレートごとの内訳はありません。出荷されたバイナリは削除されており、`cargo bloat --crates` はシンボルを含む 2 回目の Fat-LTO ビルドを必要とし、これにはかかる時間の数倍かかります。

## 検索品質

キー押下遅延は、結果が到着するまでの時間を測定します。検索の品質は、検索結果が正しいかどうかを、意図から結果までの距離、つまり目的の行が最初に表示されるまでに何回のキーストロークが必要かによって測定します。 `scripts/search-quality.nu` は、アプリがメイン検索を構築するときに構築されるランチャー `Session` に各ケースを入力するベンチマークである `scripts/search-quality.nu` で測定します。そのため、同じコードを通じてランク付けされます。アプリのソース（`dupin_mac::AppsProvider`、ここではネイティブ ファジー マッチャーを使用したフィクスチャ アプリ）、システム コマンド、履歴のブースト、キーワードを指定する行、Web 検索とエイリアス、およびセッションの実行方法プロバイダーの行をマージします。 UI も権限も必要なく、決定的です。すべてのケースが同じ固定時間に実行されます。

```sh
cargo build -p dupin-search-quality                                    # or nix build .#dupin-search-quality
nu scripts/search-quality.nu run                                       # target/search-quality/results.json
nu scripts/search-quality.nu compare main.json target/search-quality/results.json
nu scripts/search-quality.nu report target/search-quality/results.json --repo dupinapp/dupin   # against main's (needs gh)
```

`scripts/search-quality/corpus.toml` はフィクスチャを保持しますが、どれも実際の Mac から読み込まれたものではありません。標準の macOS インストールのアプリと、同じ文字を競合する名前で選択されたサードパーティのアプリのもっともらしいセット (Arc、Ardia、Arto、AppCleaner、Activity Monitor、Alfred 6)、Spotlight がアプリを認識する他の名前 (システム環境設定としてのシステム設定、Apple Radio としての音楽)、入力するコマンドのキーワード (`cal`、 `d`、`clip`、`emoji`、`snap`、…）、Web 検索エイリアス、アプリの場合は `[aliases]`、選択の名前付き履歴: `base`、ヘビー ユーザーの月、および #300 のレポートなどの特定のシナリオ用の小規模な月。 Web 検索の独自の行は、バンドルされた Web 検索拡張機能を表しますが、ベンチマークでは除外されています。型指定されたエイリアスによって固定された最初の場所を取得するだけで済みます。

`scripts/search-quality/cases.toml` の各ケースには、その `intent` (必要な行: `app:<name>`、`command:<id>`、`web:<alias>` または `system:<title>`)、人が入力する `query`、実行に使用する `history` (特に明記されていない限り `base`、新規インストールの場合は `[]`) の名前が付けられます。そして`tags`。ベンチマークはクエリを一度に 1 文字ずつ入力し、各文字の後の行がどこにあるかを記録します。ケースは、今日の Dupin のランクが良いか悪いかを記録します。イニシャル (Visual Studio Code の場合は `vsc`) など、決して 1 位に到達しないケースは、エラーではなく、改善すべき既知の弱点です。コーパスが回答できないケース (不明なアプリ、コマンド、Web 検索、または履歴) は実行に失敗します。同様に、コーパスにリストされていないアプリの名前を付けたコーパスも同様です。クレートのテストはリポジトリのケースを実行するため、これも失敗します `cargo test`。

各ケースのランクから、スクリプトは行が最初になるまでのキーストローク、8 行に入った後にパネルに表示される (`VISIBLE_ROWS`) が 8 行から脱落するかどうか、およびすべてのケースにわたって最初までの平均キーストローク (ケースが最初にクエリ全体としてカウントされることはなく、もう 1 つとしてカウントされる)、1、2、3、および 5 キーストローク内の最初のシェア、および最も困難なケースを導出します。

CI の `search-quality` ジョブは、アプリが変更される可能性があるたびにチェックの依存関係ビルドに `.#dupin-search-quality` を構築し、すべてのケースを実行して、`main` およびプル リクエストで `results.json` を `search-quality` アーティファクトとしてアップロードします。回帰によって仕事が失敗することはありません。ベンチマーク自体が失敗し、必要な `e2e` ジョブは `search-quality` に合格しない限り失敗するため、プル リクエストはベンチマークを突破できません。プル リクエストでは、`report` は、プル リクエストのマージ コミットが存在する `main` コミットでの CI 実行の結果と比較するか、その実行で何も測定されなかった場合は、測定した最新の `main` 実行の結果と比較します (サイズとレイテンシのレポートでは `scripts/main-build.nu`)。ケースは、メインよりも多くのキーストロークが必要な場合、またはキーストローク後にその行が低い場合に後退しますが、必要なキーストロークが少ない場合、または 1 回のキーストロークが高く、キーストロークがない場合は低くなると改善します。意図、クエリ、または履歴が変更されたケースは何も比較されず、レポートにはコーパスまたはケースがいつ変更されたかが示されます。

比較はジョブの概要に進み、検索品質コメント ワークフロー (`search-quality-comment.yml`) によってプル リクエストの 1 つのコメント (`<!-- dupin-search-quality -->`) が最新の状態に維持されます。つまり、メインに対する概要行、メインとここでのランクで低下したケースとその対処法、次に最も困難なケース、すべてのケース、およびエージェントが解析するための同じ JSON ブロックが折りたたまれます。サイズやレイテンシのコメントと同様に、ワークフローは `workflow_run` で実行され、デフォルト ブランチのコードのみを実行し、`report` は名前、クエリ、またはインテントがケースに存在し得るものではない、またはランクがランクではない結果を拒否します。

ランキング、マッチング、履歴、またはセッションのマージに関わるプル リクエストに取り組んでいるかレビューしているエージェントは、作業が完了したと判断する前に、その検索品質コメントを読み、フラグが立てられたケースについて説明する必要があります。変更が、あるケースを別のケースに交換することを目的としている場合、またはケースがユーザーが望むものを求めなくなった場合は、同じプル リクエストで `cases.toml` を変更し、その理由を述べます。ケースの `id` を保持し、その意図は変わらないため、メインのケースと比較されます。

## 錆の可視性

`just hawk` はワークスペース API の可視性をチェックし、警告で失敗します。同じ
コマンドは `nix build .#checks.aarch64-darwin.hawk` で実行されます。これには CI が含まれます
既存の小切手と一緒に。 `hawk.toml` は分散ランチャーを識別します
実稼働バイナリとして。

Hawk 0.1.18 はプライベート Rust 1.100.0 分析ツールチェーンを使用します。コンパイラ内部
API にはその正確なツールチェーンが必要です。 `cargo-hawk`は変更せずにそれを選択します
通常の Cargo コマンドまたはパッケージ化されたランチャーで使用されるコンパイラー。を更新します
Hawk アーカイブとその分析コンパイラは `nix/cargo-hawk.nix` にまとめられています。

`scripts/hawk.nu` は、プラグイン プロトコル、ランタイム、およびポリシー ライブラリを除外します。
閉じたワークスペースの可視性に関する決定から。これらのライブラリはプラグインを定義し、
ホスト契約には、別の実験ワークスペースのコンシューマーも含まれるため、これは
ワークスペースの呼び出し元は、完全なパブリック API 要件を確立できません。
`dupin-telemetry` も同じ理由で除外されます。その `Ping` は電信契約です。
`telemetry/` のコレクタを使用して、生成されたデータを通じてすべてのフィールドを読み取ります。
Rust 経由ではなくスキーマを使用します。
`dupin-web-appearance` は、その 1 つのパブリック関数がエントリであるため除外されます。
ページが wasm をロードするときにブラウザーが呼び出すポイント。
ワークスペースに到達できます。

## サードパーティのコードとデータ

Dupin は GPL-3.0 以降です。他の場所からのものに対するルール:

- アイデアを借用するのは問題ありません。アルゴリズム、ランキング スキーム (`dupin-core` の歴史における頻度バケットは Firefox に倣っています)、別のランチャーが備えている機能などです。コードは自分で書きます。
- コードまたはデータ (ソース、移植されたシェーダ、単語リスト、生成されたテーブル、フォント、アイコン) をコピーするには、GPL-3.0 以降と互換性のあるライセンスと、アプリの通知における帰属が必要です。オリジナルの著作権とライセンス通知をコピーと一緒に保管し、同じプル リクエストに以下のように記録します。ライセンス `deny.toml` に基づくデータは許可されませんが、`packaging/third-party.toml` の `data-licences` では許可されます (CC BY 3.0 および 4.0)。アプリは読み取りのみを行うため、アプリ内で独自のファイルとして出荷する必要があり、バイナリにコンパイルされることはありません。ライセンスがない場合、または非営利または改変禁止のライセンスに基づいてコピーしないでください。

アプリのビルドは、`Dupin.app/Contents/Resources/ThirdPartyNotices.txt` (`packaging/notices.nu`、`package.nix` によって実行) を書き込みます。つまり、すべてのクレートのライセンス テキストと著作権行が、cargo-about がベンダーのクレートから読み取ったバイナリ リンクに書き込まれ、その後、`packaging/third-party.toml` の各エントリが書き込まれます。 「設定」→「確認」をクリックすると開き、「4」で印刷されます。決してコミットされることはないため、`Cargo.lock` に遅れることはありません。

- CI が指示しない限り、新しいクレートには何も必要ありません。 `checks.licences` は `deny.toml` の許可リストに対して `cargo deny check licenses` を実行し、同じリストでの通知のビルドは失敗します。ライセンスが欠落している場合は、追加する前にライセンスが GPL-3.0 以降と互換性があることを確認するか、クレートを取得しないことを意味します。
- クレートが著作権所有者にライセンステキストを同梱していない場合、カーゴアバウトはライセンスのテンプレートに戻り、所有者がクレートのリポジトリから`packaging/third-party.toml`の`[[crate]]`に記録されるまで通知の構築は失敗します。また、そのようなエントリが不要になった場合も失敗します。
- Dupin が他所から出荷したものはすべて、`packaging/third-party.toml` の `[[material]]` エントリになります。つまり、それが何であるか、どこから来たのか、ライセンス、ライセンス テキストのパス、およびそれを保持するファイルです。 `checks.licences` は、`crates/`、`extensions/`、`examples/shaders/`、または `sdk/` のファイルに Dupin 以外の著作権所有者またはライセンスの名前があり、それがエントリにリストされていない場合は失敗します。

ローカルで `nix build .#checks.aarch64-darwin.licences .#checks.aarch64-darwin.third-party-notices` を使用して実行します。

## ロゴ

メニューバー項目などのテンプレート画像の`assets/logo/dupin.svg`はアプリアイコン、`assets/logo/dupin-mark.svg`はモノクロの`currentColor`マークです。これらは追跡される唯一のロゴ ソースです。Nix ビルドは `dupin.svg` からのすべてのアイコン サイズを resvg で描画し、icnsutil でパックするため、生成された PNG や icns はコミットされません。

## ウェブサイト

`website/` は <https://dupin.app> を保持し、独自の pnpm プロジェクトを持ちます。ページは `website/src/pages/` の Svelte コンポーネントであり、[ox-content](https://github.com/ubugeeei-prod/ox-content) のカスタム ホスト (`website/src/host/index.ts`) が静的 HTML にレンダリングします。次にブラウザは、ページに書き込まれたプロップから同じコンポーネントをハイドレートし、ホームページの記録、コピー ボタン、ダウンロード チャネル スイッチを実行します。開発シェルは、Node.js と `website/package.json` 固定の pnpm バージョンを提供します (`nix flake check` が異なる場合は失敗します)。

```sh
just website::install # dependencies from the lockfile
just website::dev     # local server, rendering the real pages
just website::preview # build, then serve the result with the redirects
just website::lint    # oxlint, type-aware and type-checked through tsrs
just website::test-browser # install browsers, then test the built site's layout with Playwright
just website::deploy  # build and deploy the static site
```

`just website::check` は、ビルド後にブラウザのテストも実行します。彼らは出版されたものすべてを行使します
Android と iPhone のエミュレーションを含む、Chromium、Firefox、WebKit でドキュメントを作成し、チェックする
翻訳 DOM の変更、狭いレイアウト、キーボード ナビゲーション、JavaScript が無効なナビゲーション、
印刷、配色、モーションの削減。翻訳テストにより文書の言語が変更され、
ネストされたインライン ラッパーを挿入します。オンライン翻訳サービスに依存しません。失敗しました
実行すると、スクリーンショットとトレースが `target/website-e2e/` に保存されます。

ビルドとデプロイは `cf` を通過し、Cloudflare Vite プラグインがビルド出力を生成します。 `Website` ワークフローは、提供する内容を変更するプル リクエストごとにサイトを構築してリントし (`website/`、`docs/`、`assets/logo/`、`VERSION`、および wasm デモの構築元となるクレート、フィクスチャ、ツールチェーン。`.github/workflows/website.yml` にそれらをリストします)、それをそのプル リクエストのプレビューとしてアップロードし、デプロイします。そのような変化が `main` に達したとき、`just website::deploy` (`dupin.app` の`dupin` ワーカー)。 「展開](#deployment)」を参照してください。サイトは静的資産のみであり、ワーカー コードはありません。HTTP は `dupin.app` ゾーンの [常に HTTPS を使用] 設定を通じて HTTPS に到達し、`dupin.app/gh` は `website/vite.config.ts` で宣言された `_redirects` を通じてリポジトリにリダイレクトします。

アイコンは `icon-[set--name]` クラスであり、ox-content が `website/` にインストールされた `@iconify-json/*` コレクションからの 1 つの自己ホスト型スタイルシートに変わります。新しいセットを使用する前にコレクションを追加してください。エージェントとクローラの場合、サイトは `/llms.txt`、各ページのマークダウン ツイン (`/index.md`、`/download.md`)、`sitemap.xml`、および `robots.txt` も提供します。マークダウンはページと同じデータから `website/src/markdown.ts` で構築され、`website/public/_headers` でコンテンツ タイプを設定します。

共有ページ ヘッドは、正規 URL、ソーシャル カード、およびアプリケーション JSON-LD を提供します。
すべてのページには独自の 1200 × 630 のソーシャル イメージが与えられます。これは、ビルド時に、Takumi によってページ タイトル (ホーム ページにはタグラインが表示されます) の `website/src/host/og.ts` によってアプリのロゴの上に描画され、Inter は `website/src/host/fonts/` から描画されます。カードは `/og/<page>.png` で提供され、各ページの `og:image` には `?v=` とカードのピクセルのハッシュが追加されるため、リンク プレビューはキャッシュされたカードを保持するのではなく、変更されたカードを取得します。デザインを変更するには、`og.ts`の`markup`を編集します。再生成するイメージはありません。

<a id="deployment"></a>

## 展開

GitHub Actions は、開発者の Mac からではなく、両方の Cloudflare Workers を `main` からデプロイします。

| ワークフロー | `main` 変更時に実行                                              | デプロイ                                                         |
| ------------ | ---------------------------------------------------------------- | ---------------------------------------------------------------- |
| `Website`    | `website/`、`docs/`、`assets/logo/`、`VERSION`、wasmデモのソース | `dupin.app`、`cf deploy`（`just website::deploy`）付き           |
| `Telemetry`  | `telemetry/`、`assets/logo/dupin.svg`                            | `telemetry.dupin.app`、`void deploy`（`just telemetry::deploy`） | 付  |

どちらも **Actions** から手動で実行することもできます。各デプロイは一度に 1 回実行され、開始されたデプロイは終了します。

サイトを変更するプル リクエストは、`pr-<number>` (`just website::deploy-preview`) という名前のワーカー プレビューも取得します。その URL は、`Website` の実行によって通知とその概要に表示されます。プッシュするたびに更新され、プル リクエストを閉じると削除されます (`Website Preview Cleanup`、`just website::delete-preview` では)。フォークからのプル リクエストはシークレットを取得しないため、プレビューは取得されません。以下の資格情報が存在するまで、実行は通常どおりビルドとテストを行い、デプロイメントをスキップして通知にその旨を表示するため、CI は緑色のままになります。

これらは、リポジトリの「設定」→「シークレットと変数」→「アクション」→「1」から読み取られます。

- `CLOUDFLARE_API_TOKEN` (シークレット): **Cloudflare Workers の編集**テンプレートから作成された API トークン。Dupin のアカウント (**アカウント リソース**) および`dupin.app` ゾーン (**ゾーン リソース**) に限定されます。ワーカー スクリプト、ワーカー KV ストレージ、ワーカー ルートの編集が許可されます。最初のテレメトリ展開でカスタム ドメイン `telemetry.dupin.app` をアタッチできるように、**Zone → DNS → Edit** を追加します。
- `CLOUDFLARE_ACCOUNT_ID` (シークレット): アカウント ID `website/cloudflare.config.ts` と `telemetry/void.config.ts` 名。
- `DUPIN_TELEMETRY_KV_NAMESPACE_ID` (変数、シークレットではない): `dupin-telemetry-rollups` という名前の KV 名前空間の ID。**ストレージとデータベース → ワーカー KV** で一度作成されます。コレクターの毎日のロールアップがそこにあります。

分析エンジン データセット `dupin_telemetry` はワーカーの最初の書き込みによって作成され、セットアップは必要ありません。 Workers Builds は `dupin.app` には使用されません。WSM デモをビルドできないため、Workers `dupin` の **Settings → Build** では無効のままであり、`Website` ワークフローは本番環境とプレビューを同様にデプロイします。
