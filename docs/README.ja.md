# ドキュメント

## 使い始める

- [Dupin の使い方](./usage.ja.md)：キー操作、アプリの検索、ファイルとファイル内の検索
- [チュートリアル](./tutorial.ja.md)：アプリを開くところから、独自のショートカットを作るところまで
- [設定](./configuration.ja.md)：`config.toml`、Home Manager モジュール、ホットキーと、ホットキーが使われている場合の動作
- [キーワード](./features/keywords.ja.md)

## Dupin について

- [設計方針](./philosophy.ja.md)：Dupin が目指すもの。検索に特化したランチャーを、ルールに基づいて高速に動かし、拡張機能をエージェントが作れるようにします。
- [名前の由来](./name.ja.md)：Dupin という名前と、影響を受けた Mac 用ランチャー
- [よくある質問](./faq.ja.md)：インストール、プライバシー、拡張機能、ほかのランチャーとの違い

## 標準機能

Dupin に組み込まれている機能です。いつでも使えます。

- [アプリ](./features/apps.ja.md)
- [最近使った項目](./features/recent-items.ja.md)
- [ファイル](./features/files.ja.md)
- [フォルダーの表示](./features/folder-browsing.ja.md)
- [ファイル操作](./features/file-actions.ja.md)
- [送る](./features/send-to.ja.md)
- [スナップショット](./features/snapshots.ja.md)
- [スクリプトコマンド](./features/scripts.ja.md)
- [ホットキー](./features/hotkeys.ja.md)
- [選択したテキストの検索](./features/selected-text.ja.md)
- [システムコマンド](./features/system-commands.ja.md)
- [設定画面](./features/settings.ja.md)
- [外観](./features/appearance.ja.md)
- [権限](./features/permissions.ja.md)
- [暗号化ストレージ](./features/storage.ja.md)：データや暗号化キーをディスクに保存する方法と、脅威モデル
- [同期](./features/sync.ja.md)：エンドツーエンド暗号化された同期フォルダーを使って、複数の Mac の設定をそろえます。
- [アップデート](./features/updates.ja.md)
- [応用設定](./features/advanced.ja.md)：`config.toml` の `[advanced]` で、組み込みのソース、フィルター、種類を組み替えます。

## 同梱の拡張機能

拡張機能として同梱しています。取り出して、自分の用途に合わせて変更できます。

- [計算機](./features/calculator.ja.md)
- [カレンダー](./features/calendar.ja.md)
- [クリップボード履歴](./features/clipboard.ja.md)
- [辞書](./features/dictionary.ja.md)
- [絵文字と記号](./features/emoji.ja.md)
- [スニペット](./features/snippets.ja.md)
- [ウェブ検索](./features/web-searches.ja.md)
- [マップ](./features/maps.ja.md)
- [実行中のアプリ](./features/running-apps.ja.md)
- [連絡先](./features/contacts.ja.md)

## サンプル拡張機能

Dupin には同梱していませんが、リポジトリからインストールしたり、コードをコピーしたりできる拡張機能です。

- [プロセス](./features/processes.ja.md)
- [ポート](./features/ports.ja.md)
- [リポジトリ](./features/repo.ja.md)
- [ウィンドウ管理](./features/window-management.ja.md)

## 拡張機能を作る

自分で拡張機能を作成、インストール、テストする方法です。

- [拡張機能](./features/extensions.ja.md)：JavaScript 拡張機能の作成方法、インストール方法、制約

## スクリプトとエージェント

ターミナル、スクリプト、AI エージェントから Dupin を操作します。

- [コマンドライン](./features/cli.ja.md)：`dupin open`、`pick`、`config`、`ext`、ヘッドレスレンダリング
- [MCP サーバー](./features/mcp.ja.md)：Claude Code などのエージェントから使う `dupin mcp`

## Dupin の開発

- [開発ガイド](./development.ja.md)：ビルド、依存関係のビルド、フォーマット、ヘッドレスレンダリング、ピークメモリ
- [アーキテクチャ](./architecture.ja.md)：クレート、プロバイダー、セッション、パネル
- [拡張機能の機能](./extension-capabilities.ja.md)：ホスト側の `files` 機能と `exec` 機能
- [`http` 機能](./extension-http.ja.md)：拡張機能の代わりに取得を行うホストサービス、そのスコープ検査と制限
- [同期の設計](./design/sync.ja.md)：エンドツーエンド暗号化された同期フォルダーを使って、Mac 間で Dupin を同期する仕組み
- [標準アクションの移行](./design/native-kind-actions.ja.md)：標準アクションを拡張機能に移す方法と、プラットフォームごとの課題
- [Rune の回避策](./rune-workarounds.ja.md)：UI フレームワークに対して Dupin が行っている修正
- [リリース](./releasing.ja.md)：tagpr と CI
