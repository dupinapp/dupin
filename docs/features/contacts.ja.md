# 連絡先

Dupin では、連絡先を名前、所属、住所、電話番号から検索できます。パネルからメールを作成したり、電話や FaceTime を開始したりできます。

## 開き方

Settings → Extensions で **Contacts** を有効にします。`contact` と入力して <kbd>Space</kbd> を押し、名前、所属、メールアドレス、電話番号の一部を入力してください。例：`contact ada`、`contact +44`。Contacts はメイン検索には表示されません。

## 表示される内容

- `contact` の検索結果には、Contacts アプリと同じ順序で連絡先が1行ずつ表示されます。名前の下に、所属、最初のメールアドレス、最初の電話番号が表示されます。
- 名前がない連絡先は、所属、または最初の住所や電話番号を名前として表示します。いずれもない連絡先は表示しません。
- 連絡先のページには、ラベル（`home` や `mobile` など）付きの住所を **Email**、電話番号を **Phone** の下に表示します。**Open in Contacts** も表示されます。

## できること

連絡先を選択して <kbd>↩</kbd> を押すと、その連絡先のページが開きます。<kbd>→</kbd> または <kbd>⌘K</kbd> で、ほかの操作を表示します。

| キー／操作 | 動作 |
| --- | --- |
| **Show Addresses and Numbers** | 連絡先のページを開きます |
| **Copy Name** | 連絡先の名前をコピーします |

連絡先のページで入力すると、住所、電話番号、ラベルで項目を絞り込めます。

| 項目 | <kbd>↩</kbd> | <kbd>⌘K</kbd> で追加される操作 |
| --- | --- | --- |
| メールアドレス | メールアプリで宛先を設定した新しいメールを作成します | **Copy** |
| 電話番号 | 電話をかけます | **Copy**、**FaceTime** |
| **Open in Contacts** | Contacts で連絡先を表示します |  |

電話番号には、含まれる数字と文字をすべて使います。文字は電話のキーパッドに対応する数字として扱います（`1-800-FLOWERS` など）。後ろに続く内線番号（`x12`、`ext. 12`、`,12` など）は含めません。`*` や `#` など、それ以外の文字を含む番号は表示しません。メールには宛先、件名、本文を追加できないよう、単一のメールアドレスだけを表示します。

ほかのキー操作は[キー操作](../usage.md#keys)を参照してください。

## 補足

- 個人情報を読み取るため、初期状態では無効です。
- macOS の連絡先へのアクセス許可が必要です。Settings → Extensions で Contacts を有効にすると、macOS が許可を求めます。macOS にまだ確認していない場合、`contact` の検索結果には連絡先の代わりに **Request Access** が表示されます。Settings → Permissions → **Contacts** からも許可を求められ、どの機能が使うか確認できます。macOS がアクセスを拒否した場合は、その旨と **Open System Settings** が表示されます。システム設定で許可すると連絡先が一覧に表示されます。
- System Settings → Privacy & Security で後から連絡先へのアクセスを無効にすると、再度許可するまで Dupin は連絡先を読み取れません。
- Dupin は連絡先を読み取るだけで、変更しません。一覧はメモリに保持し、使用中は5分ごとに読み直します。ディスクには保存しません。
- 入力したすべての単語が、名前、所属、住所、電話番号のどこかに含まれる連絡先を、Contacts と同じ順序で表示します。
- 連絡先は一度に500件ずつ読み込みます。一覧には最大9,999件まで表示できます（[拡張機能 API › 制限](./extension-api.md#limits)）。上限を超えると、先頭の連絡先だけを表示していることを最後の行に示します。

## 設定

Contacts に `config.toml` の設定項目はありません。Settings → Extensions で有効／無効を切り替えます。`config.toml` と同じ場所にある `extension-grants.toml` で事前に設定することもできます（[Nix での宣言](./extensions.md#declaring-them-with-nix)）。

```toml
version = 1

[packages."bundled:contacts"]
enabled = true
```

<details>
<summary>拡張機能のスコープ</summary>

Settings → Extensions には、この拡張機能とともに次のスコープが表示されます。

| スコープ | 許可する操作 |
| --- | --- |
| `contacts:read` | 名前、会社名、メールアドレス、電話番号を読み取ります |

同梱版は、出荷時の設定で動作している間、この権限を持ちます。ここで権限を取り消すと、一覧表示が停止します。

</details>

<details>
<summary>仕組みと変更方法</summary>

一覧と連絡先のページは [`extensions/contacts`](../../extensions/contacts) にある TypeScript で実装されています。[`contacts` 機能](./extension-permissions.md#contacts)を使って連絡先を読み取ります。

変更する場合は、拡張機能を取り出して編集します。

```sh
dupin ext eject contacts
```

変更したコピーには、同梱版の権限は引き継がれず、独自の拡張機能として扱われます。詳しくは[組み込み機能の置き換え](./extensions.md#overriding-a-built-in)を参照してください。

</details>
