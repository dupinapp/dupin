# 最近使った項目

最近使った項目を有効にすると、入力する前に、よく使うアプリやファイルが表示されます。初期状態では無効です。Alfred と同じように、入力するまでパネルは空です。

## 開き方

Settings → Search で **Show recent items**（`show_recent = true`）を有効にし、検索欄を空にしてパネルを開きます。

## 表示される内容

- 最大10行表示します。最初に、ピン留めしたアプリがピン留めした順に並びます。続いて、使用履歴をもとに、最近または頻繁に使ったアプリとファイルが表示されます。アプリのアクション（<kbd>⌘K</kbd>）にある **Pin to Recent Items** と **Unpin from Recent Items** でピン留めを追加・解除できます。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/recent-items/recent-dark.png" />
<img alt="入力前のパネルに最近使った項目が表示されています。Reports フォルダー、Notes、Budget 2026.numbers、Calendar、Meeting notes.md、Maps の順に並んでいます。" src="../images/recent-items/recent-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/recent-items/clip-dark.webp" />
<img alt="検索欄が空の状態で、Reports フォルダー、Notes、Budget 2026.numbers などの最近使った項目がパネルに表示されています。↓ で項目を移動できます。" src="../images/recent-items/clip-light.webp" width="680" />
</picture>

## できること

通常のアプリや[ファイル操作](./file-actions.ja.md)を使えます。詳しくは[キー操作](../usage.ja.md#キー操作)を参照してください。

## 設定

```toml
show_recent = true # 入力前に最近または頻繁に使ったアプリとファイルを表示します。初期状態では無効です
```

| キー          | 初期値  | 説明                                                                                                                                        |
| ------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `show_recent` | `false` | `true` にすると入力前に最近使った項目を表示します。`false` の場合、パネルは空です。Settings → Search → **Show recent items** で切り替えます |
