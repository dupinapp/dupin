# ウィンドウ管理

最前面のアプリでフォーカス中のウィンドウを、画面の半分、3分の1、全体、または別のディスプレイに移動・サイズ変更する[サンプル拡張機能](./extensions.md#example-extensions)です。Dupin には同梱されていません。[`examples/extensions/window-management`](../../examples/extensions/window-management) からインストールできます。Dupin が提供する `windows` 機能を使うため、ほかの拡張機能でも同じ方法でウィンドウを整列できます。

## インストール

```sh
git clone https://github.com/dupinapp/dupin
dupin ext install ./dupin/examples/extensions/window-management
```

次に Settings → Extensions で拡張機能フォルダーと **Window Management** を有効にします。メイン検索で `Left Half`、`Centre Third`、`Maximise` などのコマンド名を入力するか、`window` と入力して <kbd>Space</kbd> を押すと、すべてのコマンドが表示されます。

## 動作

- **Left Half**、**Right Half**、**Top Half**、**Bottom Half**、**Left Third**、**Centre Third**、**Right Third**、**Maximise**、**Centre**、**Next Display** を実行できます。Dock とメニューバーを除いた、ディスプレイの使用可能領域が対象です。`Center`、`Center Third`、`Maximize` でも同じコマンドを検索できます。
- <kbd>↩</kbd> を押すと、パネルを開いたときに手前にあったアプリのフォーカス中のウィンドウを整列し、Dupin のパネルを閉じます。複数のディスプレイにまたがるウィンドウは、最も多く重なっているディスプレイに配置します。
- macOS のアクセシビリティ許可と `windows:read`、`windows:arrange` のスコープが必要です。許可が不足している場合、コマンドを初めて選ぶときに求められます。拡張機能の実装方法は[パッケージの README](../../examples/extensions/window-management/README.md)を参照してください。

[ホットキー](./hotkeys.md#rows)を設定すると、パネルを開かずに手前のウィンドウを整列できます。コマンド名は `window-management/` に続けて ID を指定します。例：`left-half`、`right-half`、`top-half`、`bottom-half`、`left-third`、`centre-third`、`right-third`、`maximise`、`centre`、`next-display`

```toml
[bindings."ctrl+alt+l"]
target = "dupin"
command = "window-management/left-half"
```

Settings が以前 `config.toml` に書き込んだ `window_management` キーも引き続き読み込みます。ただし、その値は無視し、次回の保存時に書き出しません。
