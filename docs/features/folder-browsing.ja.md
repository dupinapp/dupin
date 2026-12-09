# フォルダーの表示

フォルダーの中身をパネルに表示し、項目をたどれます。

## 開き方

- フォルダーを選択して <kbd>⇥</kbd> を押すか、**Browse** アクションを選びます。
- メイン検索に `~/` または `/` から始まるパスを入力します。例：`~/Documents/rep` と入力すると `~/Documents` を開き、`rep` で絞り込みます。

## 表示される内容

- チップにフォルダー名を表示します。
- フォルダーを先に、その後に名前順で項目を表示します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/folder-browsing/browse-dark.png" />
<img alt="Reports チップの下に Reports フォルダーの中身が表示されています。Filter folder 欄と Annual report 2026.pdf、Expense report.numbers、Quarterly report.pdf、report-notes.md が見えます。" src="../images/folder-browsing/browse-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/folder-browsing/clip-dark.webp" />
<img alt="Reports フォルダーで Tab を押すとファイルが表示されます。q と入力すると候補が絞られ、空の検索欄で ⌫ を押すと検索に戻ります。" src="../images/folder-browsing/clip-light.webp" width="680" />
</picture>

## できること

| キー／操作                        | 動作                                                                                                                                                                                                                              |
| --------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 文字を入力                        | 項目をあいまい検索します                                                                                                                                                                                                          |
| 最初に `.` を入力                 | 隠し項目も表示します                                                                                                                                                                                                              |
| <kbd>⇥</kbd>                      | 選択中のサブフォルダーに入ります                                                                                                                                                                                                  |
| サブフォルダー名の後に `/` を入力 | そのフォルダーに入ります。フォルダーではない名前は検索欄に残ります                                                                                                                                                                |
| 空の検索欄で <kbd>⌫</kbd>         | 親フォルダーに戻り、検索語を復元します。入力したパスから開いた場合は、親フォルダーに残した名前を検索語として使います。最初のフォルダーから戻ると、開く前の検索欄と検索語、<kbd>⇥</kbd> または **Browse** での選択位置を復元します |

一覧の項目では、検索結果と同じ[アクション](./file-actions.ja.md)を使えます。ほかのキー操作は[キー操作](../usage.ja.md#キー操作)を参照してください。
