# リリース

[tagpr](https://github.com/Songmu/tagpr) は `main` にリリース用 pull request を作成し、マージされるまで開いた状態を保ちます。`main` に push するたび、`VERSION` に次のバージョンを反映します。pull request をマージすると、マージコミットにタグを付けます。changelog ファイルはありません。[changelogithub](https://github.com/antfu/changelogithub) が、前の `v` タグ以降の Conventional Commits をまとめてリリースノートを作成します（`changelogithub.config.mjs` で移動する `nightly` タグは除外します）。flake は `nix/changelogithub` に固定しており、チェックアウトしたコミットのリリースノートは `nix run .#changelogithub -- --dry --to HEAD` で確認できます。

patch より大きなバージョン更新が必要な場合は、リリース用 pull request に `tagpr:minor` または `tagpr:major` ラベルを付けるか、そのブランチで `VERSION` を編集します。

crate のバージョンは `0.0.0` のままで、Nix パッケージは `VERSION` を参照します。そのため、リリース時に `Cargo.lock` は変更しません。

tagpr は `GITHUB_TOKEN` ではなく、リリース用 GitHub App のトークンで動作します。`GITHUB_TOKEN` による push や pull request ではワークフローが起動しないためです。リリース用 pull request では、CLA を含む `main` の必須チェック（[ブランチルール](./development.md#branch-rules)）が、ほかの pull request と同様に実行される必要があります。App の secret が設定されていない間は、ワークフローはここを案内する通知を出して tagpr をスキップするため、`main` は成功状態を保ちます。設定後に App のトークンを発行できない場合は、ワークフローが失敗します。

### リリース用 App

リポジトリを所有するアカウントで GitHub App を作成し、`dupin-release` という名前を付けます。CLA ワークフローの許可リストは `dupin-release[bot]` のコミットを許可しています。別の名前にする場合は、`.github/workflows/cla.yml` の許可リストも合わせて変更してください。

- Webhook と callback URL は不要です。インストール用トークンの発行だけに使います。
- リポジトリの権限は、**Contents** の読み書き（リリースブランチ、タグ、リリース）、**Pull requests** の読み書き（リリース用 pull request とラベル）、**Issues** の読み取り専用（tagpr は Issues API 経由でマージ済み pull request のラベルを読み取ります）です。**Metadata** の読み取り専用は自動で追加されます。ほかの権限は不要です。
- このアカウントだけでインストールできるようにし、このリポジトリだけにインストールします。

秘密鍵を生成し、リポジトリの secrets に次の値を設定します。

| Secret                    | 値                             |
| ------------------------- | ------------------------------ |
| `RELEASE_APP_CLIENT_ID`   | App の設定画面にある Client ID |
| `RELEASE_APP_PRIVATE_KEY` | `.pem` 形式の秘密鍵全体        |

## CI

CI は Blacksmith の Apple silicon 搭載 macOS ランナーで `nix flake check` を実行します。`.github/actions/setup-nix-cache` は [`x-ryoppippi/setup-nix`](https://github.com/x-ryoppippi/setup-nix) 経由で Nix とストアキャッシュを設定します。毎日実行するワークフローでキャッシュを garbage collect します。

## 署名済みビルド

Nix パッケージは署名されず、自動更新もしません。リリースビルドは `scripts/package-app.nu` で作成します。Nix でビルドした `Dupin.app` をストアからコピーし（`nix build .#dupin-release`。テレメトリー用 collector のアドレスを組み込む唯一のビルドです。[テレメトリー](./features/telemetry.md)を参照）、macOS 標準の libiconv を使うようにします。`Info.plist` にチャンネルのバージョン、ビルド番号（コミット数）、更新フィードを書き込み、Developer ID で Hardened Runtime を有効にして署名し、公証してチケットを付加します。最後に `Dupin.zip`（アップデーターがインストールするファイル）、`Dupin.dmg`（手動ダウンロード用の署名・公証・チケット付加済みファイル）、`update.json` を作成します。zip から開いたアプリは Downloads に残り、App Translocation によって自動更新できないため、dmg も提供します。

`.github/workflows/package.yml` は両方のチャンネルをビルドします。

- **stable**：tagpr の pull request をマージすると、そのタグをビルドし、changelogithub のリリースノートを付けてリリースを作成し、3つのファイルをアップロードします。stable 用フィードは `releases/latest/download/update.json` です。
- **nightly**：`.github/workflows/nightly.yml` は `main` をビルドし、`nightly` タグを移動して nightly プレリリースのファイルを置き換えます。6時間ごとと手動で実行できます。pull request のマージ後すぐに公開するには、メンテナーがマージ前または後に `nightly` ラベルを付けます。`.github/workflows/nightly-on-merge.yml` が `main` を対象に Nightly を開始します。

定期実行では、まず `just nightly-check`（`scripts/nightly.nu`）を実行します。公開中の nightly をビルドしたコミットは、インストール済みコピーに配布する feed の `update.json` にある `version` の `+<commit>` suffix から読み取ります。略記された suffix と prefix で照合し、`main` が同じコミットならパッケージ作成を省略し、nightly が最新であることを通知して成功します。nightly がまだない場合はビルドします。`update.json` がない、またはコミットを特定できない場合も、警告を出してビルドします。手動で開始した場合は常にビルドします。

ローカルで署名済みバンドルを試すには `nu scripts/package-app.nu --channel nightly --identity "Developer ID Application: …"` を実行します（公証する場合は公証用の環境変数を設定し、`--notarize` を追加します）。`--identity -` を指定すると ad-hoc 署名で実行できますが、自動更新と使用状況 ping は行いません。

### Secrets

| Secret                      | 値                                                                                                |
| --------------------------- | ------------------------------------------------------------------------------------------------- |
| `DEVELOPER_ID_P12`          | Keychain Access から `.p12` 形式で書き出し、Base64 にした Developer ID Application 証明書と秘密鍵 |
| `DEVELOPER_ID_P12_PASSWORD` | `.p12` の書き出し時に設定したパスワード                                                           |
| `NOTARY_KEY`                | App Store Connect API キー（Developer ロール）の `.p8` ファイルの内容                             |
| `NOTARY_KEY_ID`             | そのキーの ID                                                                                     |
| `NOTARY_ISSUER`             | App Store Connect の issuer ID                                                                    |

### Homebrew

`packaging/homebrew/Casks` には [`dupinapp/homebrew-tap`](https://github.com/dupinapp/homebrew-tap) リポジトリ向けの cask があります。`dupin@nightly` は常に最新の nightly をダウンロードします。`dupin` にはバージョンと checksum を指定するため、リリース後に tap の両方を更新してください。どちらの cask も `auto_updates` を宣言しており、`brew upgrade` はインストール済みコピーを置き換えず、アプリに更新を任せます。
