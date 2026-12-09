# ファイル操作

アクション画面から、選択したファイル、フォルダー、アプリを開く、移動する、名前を変更する、コピーする、共有するなどの操作ができます。

## 開き方

検索結果を選び、入力欄の末尾で <kbd>→</kbd>、<kbd>⌘K</kbd>、または <kbd>⌃K</kbd> を押します。

## 表示される内容

- 検索語を入力して候補を絞り込める欄と、検索結果の名前を表示します。
- 結果に応じて、Open、Browse（フォルダー）、Open with…、Reveal in Finder、Quick Look、Copy、Copy name、Rename…、Move to…、Copy to…、Duplicate、Compress、Move to Trash、Send to… の順にアクションを表示します。
- アプリでは Open、Reveal in Finder、Quick Look、Pin to Recent Items または Unpin from Recent Items（[最近使った項目](./recent-items.ja.md)が有効な場合）、Send to… を使えます。
- ファイル検索、ファイル内検索、[フォルダー表示](./folder-browsing.ja.md)、[最近使った項目](./recent-items.ja.md)、名前を変更した検索結果では、同じ順序でファイル操作を表示します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/file-actions/actions-dark.png" />
<img alt="~/Documents にある Budget 2026.numbers のアクション画面。Filter actions 欄の下に Open、Open with…、Reveal in Finder、Quick Look、Copy、Copy name、Rename…、Move to…、Copy to… が並んでいます。" src="../images/file-actions/actions-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/file-actions/clip-dark.webp" />
<img alt="最近使った項目で ↓ を押して Budget 2026.numbers を選択し、⌘K でアクションを表示しています。mov と入力すると Move to と Move to Trash に絞られます。" src="../images/file-actions/clip-light.webp" width="680" />
</picture>

## できること

| キー／操作                                                            | 動作                                                                                                                                                           |
| --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 文字を入力                                                            | 名前が一致するアクションを一致度順に絞り込みます。**Open with…** と **Send to…** も同じ方法で絞り込めます                                                      |
| <kbd>↑</kbd> <kbd>↓</kbd>                                             | アクションを選択します                                                                                                                                         |
| <kbd>↩</kbd>                                                          | 選択したアクションを実行します                                                                                                                                 |
| <kbd>Esc</kbd>、または入力していない状態で <kbd>←</kbd>／<kbd>⌫</kbd> | 元の検索語と選択位置に戻ります                                                                                                                                 |
| **Open**                                                              | 項目を開きます                                                                                                                                                 |
| **Browse**                                                            | フォルダーだけに表示します。パネルにフォルダーの中身を表示します（[フォルダー表示](./folder-browsing.ja.md)）                                                  |
| **Open with…**                                                        | 項目に登録されているアプリを、デフォルトのアプリから順に表示します。<kbd>↩</kbd> で選択したアプリから開き、<kbd>Esc</kbd> で元の状態のアクション画面に戻ります |
| **Reveal in Finder**                                                  | Finder で項目を表示します                                                                                                                                      |
| **Quick Look**                                                        | macOS のプレビューを開きます。<kbd>Esc</kbd> で検索語と選択位置を保ったまま選択画面に戻ります                                                                  |
| **Copy**                                                              | Finder で <kbd>⌘C</kbd> を押したときと同じように項目自体をコピーします。Finder、チャット、メールに貼り付けられます                                             |
| **Copy name**                                                         | 項目名をコピーします                                                                                                                                           |
| **Rename…**                                                           | 名前を入力欄に表示し、拡張子より前を選択します。<kbd>↩</kbd> で同じフォルダー内の名前を変更し、<kbd>Esc</kbd> で検索に戻ります                                 |
| **Move to…**、**Copy to…**                                            | Spotlight のフォルダー検索を開きます。フォルダー名を入力して選び、<kbd>↩</kbd> で確定します。<kbd>Esc</kbd> で元の検索に戻ります                               |
| **Duplicate**                                                         | 同じ場所にコピーします。例：`report copy.pdf`、次は `report copy 2.pdf`                                                                                        |
| **Compress**                                                          | 同じ場所に zip ファイルを作ります。例：`report.pdf.zip`、次は `report.pdf 2.zip`                                                                               |
| **Move to Trash**                                                     | **Cancel** を選択した確認画面を開きます。続けるには **Move to Trash** を選んでください                                                                         |
| **Send to…**                                                          | 項目を共有するか、別の機能に渡します（[Send to](./send-to.ja.md)）                                                                                             |

## 補足

- Rename…、Move to…、Copy to…、Duplicate、Compress は、既存の項目を置き換えません。
- 長押しした <kbd>↩</kbd> では Move to Trash を確定できません。名前変更を開始・確定したキー入力も、次の手順に繰り越されません。
- Move to…、Copy to…、Duplicate、Compress はバックグラウンドで実行し、結果をパネルに表示します。

<details>
<summary>Rename… のルール</summary>

- 名前が空、`.`、`..` の場合、`/` または `:` を含む場合、APFS が数える UTF-16 コード単位で255を超える場合は、理由を表示して編集状態を保ちます。修正するまで <kbd>↩</kbd> では実行できません。
- 名前の変更時に既存項目を置き換えることはありません。名前が使われている場合は、失敗したことを表示します。
- 成功すると、検索結果に新しい名前が表示されます。

</details>

<details>
<summary>Move to… と Copy to… のルール</summary>

- 移動では元の名前を使います。同じ名前の項目がある場合や、元のフォルダーを指定した場合は実行しません。
- コピーでは、元の名前が使える場合はそれを使います。使用中の場合は Finder と同じように `report copy.pdf`、`report copy 2.pdf` などの名前を付けます。
- フォルダーを自分自身やその中のフォルダーに移動・コピーすることはできません。
- ボリューム間を移動する場合は、先にコピーを保存します。コピー後も元の項目に変更がないと確認できれば、元の項目を復旧可能な状態でゴミ箱に入れます。変更されているか確認できない場合は元の場所に残し、問題を表示します。

</details>

<details>
<summary>Duplicate、Compress、Move to Trash</summary>

Duplicate は Finder と同じように、同じ場所にコピーします。コピーを複製すると、番号が続きます。Compress は Finder と同じように `ditto` で zip ファイルを作ります。どちらもランチャーを閉じず、バックグラウンドで動作します。新しい名前または失敗した理由をランチャーに表示し、既存の項目を置き換えません。

Move to Trash が成功すると、ファイルは現在の検索結果一覧から消えます。失敗した場合はランチャーに表示します。

</details>

[フォルダー表示](./folder-browsing.ja.md) · [Send to](./send-to.ja.md)
