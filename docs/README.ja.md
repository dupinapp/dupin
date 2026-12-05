# ドキュメント

## 使い始める

- [Dupin の使い方](./usage.md)：キー操作、アプリの検索、ファイルとファイル内の検索
- [チュートリアル](./tutorial.md)：アプリを開くところから、独自のショートカットを作るところまで
- [設定](./configuration.md)：`config.toml`、Home Manager モジュール、ホットキーと、ホットキーが使われている場合の動作
- [キーワード](./features/keywords.md)

## Dupin について

- [設計方針](./philosophy.md)：Dupin が目指すもの。検索に特化したランチャーを、ルールに基づいて高速に動かし、拡張機能をエージェントが作れるようにします。
- [名前の由来](./name.md)：Dupin という名前と、影響を受けた Mac 用ランチャー
- [よくある質問](./faq.md)：インストール、プライバシー、拡張機能、ほかのランチャーとの違い

## 標準機能

Dupin に組み込まれている機能です。いつでも使えます。

- [アプリ](./features/apps.md)
- [最近使った項目](./features/recent-items.md)
- [ファイル](./features/files.md)
- [フォルダーの表示](./features/folder-browsing.md)
- [ファイル操作](./features/file-actions.md)
- [送る](./features/send-to.md)
- [スナップショット](./features/snapshots.md)
- [スクリプトコマンド](./features/scripts.md)
- [ホットキー](./features/hotkeys.md)
- [選択したテキストの検索](./features/selected-text.md)
- [システムコマンド](./features/system-commands.md)
- [設定画面](./features/settings.md)
- [外観](./features/appearance.md)
- [権限](./features/permissions.md)
- [暗号化ストレージ](./features/storage.md)：データや暗号化キーをディスクに保存する方法と、脅威モデル
- [同期](./features/sync.md)：エンドツーエンド暗号化された同期フォルダーを使って、複数の Mac の設定をそろえます。
- [アップデート](./features/updates.md)
- [応用設定](./features/advanced.md)：`config.toml` の `[advanced]` で、組み込みのソース、フィルター、種類を組み替えます。

## 同梱の拡張機能

拡張機能として同梱しています。取り出して、自分の用途に合わせて変更できます。

- [計算機](./features/calculator.md)
- [カレンダー](./features/calendar.md)
- [クリップボード履歴](./features/clipboard.md)
- [辞書](./features/dictionary.md)
- [絵文字と記号](./features/emoji.md)
- [スニペット](./features/snippets.md)
- [ウェブ検索](./features/web-searches.md)
- [マップ](./features/maps.md)
- [実行中のアプリ](./features/running-apps.md)
- [連絡先](./features/contacts.md)

## サンプル拡張機能

Dupin には同梱していませんが、リポジトリからインストールしたり、コードをコピーしたりできる拡張機能です。

- [プロセス](./features/processes.md)
- [ポート](./features/ports.md)
- [リポジトリ](./features/repo.md)
- [ウィンドウ管理](./features/window-management.md)

## 拡張機能を作る

自分で拡張機能を作成、インストール、テストする方法です。

- [拡張機能](./features/extensions.md)：JavaScript 拡張機能の作成方法、インストール方法、制約

## スクリプトとエージェント

ターミナル、スクリプト、AI エージェントから Dupin を操作します。

- [コマンドライン](./features/cli.md)：`dupin open`、`pick`、`config`、`ext`、ヘッドレスレンダリング
- [MCP サーバー](./features/mcp.md)：Claude Code などのエージェントから使う `dupin mcp`

## Dupin の開発

- [開発ガイド](./development.md)：ビルド、依存関係のビルド、フォーマット、ヘッドレスレンダリング、ピークメモリ
- [アーキテクチャ](./architecture.md)：クレート、プロバイダー、セッション、パネル
- [拡張機能の機能](./extension-capabilities.md)：ホスト側の `files` 機能と `exec` 機能
- [`http` 機能](./extension-http.md)：拡張機能の代わりに取得を行うホストサービス、そのスコープ検査と制限
- [同期の設計](./design/sync.md)：エンドツーエンド暗号化された同期フォルダーを使って、Mac 間で Dupin を同期する仕組み
- [標準アクションの移行](./design/native-kind-actions.md)：標準アクションを拡張機能に移す方法と、プラットフォームごとの課題
- [Rune の回避策](./rune-workarounds.md)：UI フレームワークに対して Dupin が行っている修正
- [リリース](./releasing.md)：tagpr と CI
