# 選択したテキストを検索

ホットキーを押すと Dupin が開き、別のアプリで選択していたテキストが検索欄に入力されます。

## 開き方

別のアプリでテキストを選択し、**Selection hotkey** を押します。

## 表示される内容

- 選択したテキストを検索語にしたパネル
- アプリが選択テキストを公開していない場合は、空の検索欄

## できること

| キー／操作 | 動作 |
| --- | --- |
| 文字を入力 | 選択テキストを新しい検索語に置き換えます |

ほかのキー操作は[キー操作](../usage.md#keys)を参照してください。

## 補足

- **Selection hotkey** を設定するまで無効です。
- macOS のアクセシビリティ許可が必要です。Settings → General で初めて **Selection hotkey** を記録すると、必要に応じて許可を求めます。`config.toml` に `selection_hotkey` を設定した場合は、許可が必要な操作で初めてキーを押したときに求めます。
- 許可されていない場合、パネルで **Open System Settings** を選び、**Privacy & Security → Accessibility** で Dupin を有効にしてから、もう一度試してください。

## 設定

```toml
selection_hotkey = "" # 選択したテキストを検索するショートカット（任意）
```

| キー | 初期値 | 説明 |
| --- | --- | --- |
| `selection_hotkey` | `""` | ショートカットです。空の場合、選択テキスト検索は無効です。Settings → General → **Selection hotkey** で設定します |

[ホットキー](./hotkeys.md) · [権限](./permissions.md)
