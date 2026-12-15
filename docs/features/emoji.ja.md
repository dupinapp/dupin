# 絵文字と記号

Dupin では、英語または日本語の名前やキーワードで絵文字と記号を検索できます。

## 開き方

`emoji` と入力して <kbd>Space</kbd> を押し、名前やキーワードを入力します。例：`thumbs`、`euro`、`にっこり`、`日本`

## 表示される内容

- 「Emoji & Symbols」チップ
- 何も入力していないときは、Unicode のグループ順にすべての文字を表示します。「Smileys & Emotion」から始まり、`€`、`→`、`±`、`≠` などの「Text Symbols」で終わります。
- 入力すると、アプリと同じように順位付けした一覧を表示します。検索語ごとに、よく選ぶ絵文字が先頭に表示されます。
- 選択した行には、文字、その名前と日本語名、コードポイント、検索に使えるキーワードが表示されます。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/emoji/browse-dark.png" />
<img alt="Emoji &amp; Symbols の一覧。入力する前の状態で、「Smileys &amp; Emotion」グループが表示され、選択中の笑顔の絵文字の詳細が見えています。" src="../images/emoji/browse-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/emoji/search-dark.png" />
<img alt="Emoji &amp; Symbols で thumbs と入力した状態。親指を立てた絵文字が選択され、名前、日本語名、コードポイント、キーワードが表示されています。続いて親指を下げた絵文字と交差した指が並びます。" src="../images/emoji/search-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/emoji/clip-dark.webp" />
<img alt="emoji と Space を入力すると、絵文字の一覧と先頭の絵文字の詳細が表示されます。続けて thumbs と入力すると、親指を立てた絵文字と下げた絵文字が並び、親指を立てた絵文字の詳細が表示されます。" src="../images/emoji/clip-light.webp" width="680" />
</picture>

## できること

| キー／操作                                                        | 動作                                                                                       |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| <kbd>↩</kbd>                                                      | 文字をコピーしてパネルを閉じます                                                           |
| <kbd>→</kbd>、<kbd>⌘K</kbd>、<kbd>⌃K</kbd>、または Actions リンク | ほかの操作を表示します                                                                     |
| **Copy**                                                          | 文字をコピーします                                                                         |
| **Paste**                                                         | 使用中のアプリに貼り付けます                                                               |
| **Copy 👍🏻 light skin tone** など                                  | 肌の色を選べる絵文字を、明るい色から暗い色まで5種類それぞれコピーします                    |
| **Send to…**                                                      | ほかの機能に文字を渡します。テキストの検索結果と同じ動作です（[Send to](./send-to.ja.md)） |
| 空の検索欄で <kbd>⌫</kbd>                                         | アプリ検索に戻ります                                                                       |

ほかのキー操作は[キー操作](../usage.ja.md#キー操作)を参照してください。

## 補足

- Paste を使うにはアクセシビリティの許可が必要です。許可がない場合は文字をコピーし、その理由を通知します（[権限](./permissions.ja.md#拡張機能)）。
- 一覧には Emoji 15.1 が含まれています。macOS 14.4 以降で描画できる絵文字で、名前とキーワードには CLDR 45 を使っています。
- 入力時に拡張機能のコードは実行されません。一覧と検索処理は Dupin が保持します。

## 設定

Emoji & Symbols は `emoji` という[同梱拡張機能](./extensions.ja.md#同梱拡張機能)です。Dupin に含まれており、拡張機能フォルダーが有効かどうかにかかわらず、最初から有効です。設定は Settings → Extensions にあります。`config.toml` の項目はありません。

<details>
<summary>グループの順序</summary>

何も入力していないとき、一覧は「Smileys & Emotion」から始まり、Unicode のグループ順に並びます。「People & Body」、「Animals & Nature」、「Food & Drink」、「Travel & Places」、「Activities」、「Objects」、「Symbols and Flags」に続き、絵文字ではない `€`、`→`、`±`、`≠` などの文字が「Text Symbols」に表示されます。

</details>

<details>
<summary>権限</summary>

この拡張機能が宣言する機能は `clipboard:paste` です。Paste に必要な権限で、同梱版では最初から許可されています。Settings → Extensions で取り消せます。Settings → Permissions では「アクセシビリティ」に表示されます。

</details>

<details>
<summary>変更する</summary>

独自のキーワードや文字を追加する場合は、拡張機能フォルダーにコピーして編集します。

```sh
dupin ext eject emoji
```

拡張機能フォルダーが有効な間は、コピーした拡張機能が同梱版に代わって使われます。コピーを削除すると同梱版に戻ります。変更した拡張機能の扱いについては[拡張機能](./extensions.ja.md#同梱拡張機能)を参照してください。

</details>

<details>
<summary>実装方法</summary>

パッケージは [`extensions/emoji`](../../extensions/emoji) です。`main.ts` が `catalogue.ts` の一覧を [`items()`](./extension-api.ja.md#items-ctx) で Dupin に渡します。一覧は `scripts/generate.nu` が Unicode の `emoji-test.txt` と CLDR の英語・日本語アノテーションから生成します。「Component」グループ以外の正式な絵文字は一度ずつ掲載します。肌の色が1種類の絵文字は、5種類の肌の色をアクションとして表示し、複数の肌の色を組み合わせたバリエーションは含めません。「Text Symbols」には、CLDR でアノテーションされている絵文字以外の ASCII 文字以外の記号を掲載します。`fixtures/` には、一覧の表示、英語・日本語での検索、記号、各アクションを再現する [`dupin ext test`](./extension-testing.ja.md#テストと描画) 用のフィクスチャがあります。

Unicode または CLDR のバージョンを上げるときは、`--emoji` と `--cldr` を指定して生成スクリプトを実行し、生成されたファイルをコミットします。対応対象は、サポート対象のうち最も古い macOS で表示できる範囲にしてください。

</details>
