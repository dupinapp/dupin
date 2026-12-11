# チュートリアル

Dupin を使って、最初の検索から独自のショートカット作成まで試してみましょう。所要時間は約5分です。

## アプリを開く

⌘Space を押し、アプリ名の一部を入力して ↩ を押します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/tutorial/apps-dark.webp" />
<img alt="maps と入力すると Maps が検索結果に表示されます。⌘K を押すと、Open、Reveal in Finder、Quick Look、Send to のアクションが表示されます。" src="images/tutorial/apps-light.webp" width="680" />
</picture>

⌘K を押すと、選択した行で実行できる操作が表示されます。Esc を押すか、もう一度 ⌘Space を押すとパネルが閉じます。Dupin は選んだ項目を記憶するため、次回から同じ文字で検索すると、最初に表示されます。

## ファイルを探す

入力欄が空のとき、パネルには何も表示されません。Settings → Search で **Show recent items** を有効にすると、最近開いた項目が一覧に表示されます（[最近使った項目](./features/recent-items.ja.md)）。フォルダーを選んで Tab を押すと、その中身が表示されます。文字を入力すると項目を絞り込めます。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/tutorial/files-dark.webp" />
<img alt="最近使った項目の先頭に Reports フォルダーが表示されています。Tab を押すとフォルダー内が表示され、ann と入力すると Annual report 2026.pdf が残ります。" src="images/tutorial/files-light.webp" width="680" />
</picture>

空の検索欄で Space を押すと、Spotlight でファイル名を検索します。`in` と入力して Space を押すと、ファイルの中身を検索します。↩ でファイルを開き、⌘↩ で Finder に表示します。

ファイルやアプリを開かずに確認するには、選択して ⌘Y を押します。Quick Look が表示され、Esc を押すと検索語と選択位置を保ったまま一覧に戻ります（[ファイル操作](./features/file-actions.ja.md)）。

## キーワードを使う

キーワードの後に Space を押すと、コマンドに切り替わります。

| 入力                | 表示される内容                                                                                                                     |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `d serendipity`     | macOS の辞書にある単語の説明                                                                                                       |
| `cal` の後に Space  | Settings → Search でカレンダー検索を有効にすると、今後の予定が表示されます（[カレンダー](./features/calendar.ja.md)）              |
| `clip` の後に Space | Settings → Search でクリップボード履歴を有効にすると、コピーした項目が表示されます（[クリップボード](./features/clipboard.ja.md)） |
| `g rust`            | “rust” の Google 検索結果が表示されます（[ウェブ検索](./features/web-searches.ja.md)）                                             |

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/tutorial/dictionary-dark.webp" />
<img alt="d と Space を入力して Define モードに切り替わっています。serendipity と入力すると、発音、意味、語源が表示されます。" src="images/tutorial/dictionary-light.webp" width="680" />
</picture>

空の検索欄で ⌫ を押すと、コマンドを終了します。

## すべてのキーワードを見る

`?` と入力して、使いたいキーワードを選びます。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/tutorial/keywords-dark.webp" />
<img alt="? と入力すると、Dictionary (d、define)、Dupin (help)、Emoji &amp; Symbols (emoji)、File Contents (in)、Files (Space)、ウェブ検索など、すべてのコマンドとキーワードがタグ付きで表示されます。↓ で一覧を移動できます。" src="images/tutorial/keywords-light.webp" width="680" />
</picture>

## 自分用に設定する

⌘, を押すか、Dupin の実行中にアプリ行、Finder、Spotlight から Dupin をもう一度開くと Settings が表示されます。設定は `~/.config/dupin/config.toml` にも保存されています（[設定](./configuration.ja.md)）。`[aliases]` を使って独自の短縮語を追加できます。

```toml
[aliases]
c = "calendar" # c の後に Space を押すとカレンダー検索に切り替わります
ff = "app:org.mozilla.firefox" # ff で Firefox が先頭に表示されます
```

`[bindings]` を使うと、コマンドにグローバルショートカットを割り当てられます。次の例では、クリップボード履歴に ⇧⌘V を割り当てています。Settings → Keywords で記録することもできます。

```toml
[bindings."cmd+shift+v"]
target = "dupin"
command = "clipboard"
```

## 次に読む

- [Dupin の使い方](./usage.ja.md)：パネルで使えるすべてのキー
- [キーワード](./features/keywords.ja.md)と[ホットキー](./features/hotkeys.ja.md)
- [拡張機能](./features/extensions.ja.md)：TypeScript で拡張機能を作成します
- [設計方針](./philosophy.ja.md)：Dupin がこのように動作する理由
