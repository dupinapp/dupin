# 権限

Settings → Permissions では、どの機能が macOS の各権限を使うか、macOS で許可されているかを確認できます。権限を要求したり、設定したりすることもできます。

## 開き方

**Settings → Permissions** を開きます（パネルで <kbd>⌘,</kbd>）。拡張機能独自の権限は **Settings → Extensions** にあります。

## 表示される内容

- Accessibility、Bluetooth、Calendars、Reminders、Contacts、Paste from Other Apps の各行。Bluetooth、Reminders、Contacts は拡張機能だけが使います。
- 各権限を使う機能とインストール済み拡張機能。未許可の拡張機能にはそのことを表示します。
- **Allowed**、**Not asked yet**、**Denied**、**Restricted**、**Add only** などの状態

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/permissions-dark.png" />
<img alt="Settings → Permissions に Accessibility、Bluetooth、Calendars、Reminders、Contacts、Paste from Other Apps が並び、それぞれの状態と Request Access ボタンが表示されています。" src="../images/settings/permissions-light.png" width="760" />
</picture>

## できること

| キー／操作                                                                                   | 動作                                                  |
| -------------------------------------------------------------------------------------------- | ----------------------------------------------------- |
| **Request Access**                                                                           | 機能が無効な状態でも、初回の権限を macOS に要求します |
| **Open System Settings**                                                                     | System Settings で既存の許可を管理します              |
| **Calendar search** を有効にする                                                             | 必要な場合に Calendars へのアクセスを要求します       |
| Settings → Extensions で **Contacts** を有効にする                                           | 必要な場合に Contacts へのアクセスを要求します        |
| **Paste snippets** を有効にする                                                              | 必要な場合に Accessibility を要求します               |
| 初めて **Selection hotkey** を記録する                                                       | 必要な場合に Accessibility を要求します               |
| 拡張機能の検索結果にある **Allow**／**Deny**、Settings → Extensions の **Allow**／**Revoke** | [拡張機能](#extensions)が使える機能を設定します       |

## 補足

- Dupin の起動、Settings の表示、設定の再読み込みでは権限状態を確認するだけで、要求はしません。
- `config.toml` で有効にした機能は、初回使用時に権限を求める場合があります。
- ファイル検索は Spotlight の索引を使うため、権限は不要です。
- Dupin に macOS の権限を許可しても、拡張機能がその権限を使えるわけではありません。拡張機能ごとに許可が必要です。

<details>
<summary>権限状態を更新するタイミング</summary>

Calendars、Reminders、Contacts へのリクエストが完了したときと、Settings が再び前面に表示されたときに状態を更新します。リクエストの処理中は **Waiting for macOS** と表示します。また、**Request incomplete**、**Not allowed**、**Unknown**、**Unavailable** と表示する場合があります。

</details>

## 拡張機能

macOS の許可は Dupin 全体に与えられますが、それだけで拡張機能が使えるようにはなりません。拡張機能が宣言する各機能（特定のウェブサイト、ユーザーが選んだフォルダー、クリップボードの読み取りなど）に対して、個別の許可が必要です。Dupin は macOS とは別に、[暗号化ストレージ](./storage.md#built-in-namespaces)で許可を管理します。

- 追加した拡張機能は、初期状態では無効で、何も許可されていません。
- まだ判断していない機能を拡張機能が要求すると、検索結果の上に **Allow _Name_ to …?** と **Allow**、**Deny** が表示されます。
- 拡張機能を無効にするか、許可を取り消すと、すぐに反映されます。
- 許可されるのは承認したバージョンだけです。更新後に追加の機能を要求すると、もう一度確認します。

<details>
<summary>拡張機能の許可の仕組み</summary>

- 追加した拡張機能は、初期状態では無効で、何も許可されていません。最初に機能を要求したとき、パネルに有効化を提案します。有効にしても、機能は許可されません。
- 未確認の機能を要求すると、そのリクエストは失敗し、検索結果の上に **Allow _Name_ to …?** と **Allow**、**Deny** が表示されます。Settings → Extensions にも同じリクエストと、拡張機能が宣言する scope ごとの許可状態を表示します。**Allow**、**Revoke**、macOS 権限が必要な機能には **Request Access** があります。ファイル、フォルダー、プログラムはそこで選択します。パネルで許可すると検索をやり直しますが、アクションを再実行することはありません。Settings で許可した場合は、拡張機能をもう一度使ってください。
- Dupin 自身が許可を求める画面を表示することはありません。起動時、Settings を開いたとき、再読み込み時、バックグラウンド処理のために表示することもありません。要求した拡張機能の検索結果の横にだけ許可行を表示します。Allow、Deny、Request Access のどれを選んでも、選択したものだけが反映されます。
- ユーザーが選んだアクションだけが、GET と HEAD 以外の通信、プログラムやスクリプトの実行、クリップボードの読み書きを許可します。バックグラウンド実行を許可したプログラムは例外です。Dupin は呼び出し情報にユーザーが選んだことを記録します。拡張機能が選択を偽装することはできません。
- 拡張機能を無効にするか、許可を取り消すと、すぐに反映されます。無効にした拡張機能はキーワードに応答しなくなり、実行中の検索結果も破棄します。クリップボード監視も停止します。再び許可しても、破棄した結果は復元しません。
- 許可されるのは承認したバージョンだけです。更新後に機能を追加すると再確認します。不要になった機能の許可は削除します。
- 許可は平文ではなく Dupin の[暗号化ストレージ](./storage.md#built-in-namespaces)に保存します。Home Manager では、`config.toml` と同じ場所の `extension-grants.toml` に許可や拒否を事前に宣言できます。Dupin 上の選択で宣言済みの許可を取り消すことはできますが、範囲を広げることはできません。形式は[拡張機能](./extensions.md#declaring-them-with-nix)を参照してください。
- [Dupin に同梱される拡張機能](./extensions.md#bundled-extensions)は初期状態で有効になっており、固有の許可も設定済みです。ただし macOS の権限は別途必要です。Running Apps と Contacts は例外で、Settings → Extensions で有効にするまで無効です。有効にすると、ほかの拡張機能と同じように許可を取得します。`dupin ext eject` で取り出して変更したコピーは、ほかの拡張機能と同様に扱い、同梱版の許可を引き継ぎません。

</details>

<details>
<summary>拡張機能と macOS の権限</summary>

カレンダー予定を読む拡張機能には Calendars、連絡先を読む拡張機能には Contacts、クリップボードを読み取る・監視する拡張機能には Dupin からほかのアプリへの Paste、貼り付けやウィンドウの読み取り・移動を行う拡張機能には Accessibility、ペアリング済み Bluetooth 機器を一覧表示または接続する拡張機能には Bluetooth の許可が必要です。macOS が許可するまではリクエストが失敗し、**Request Access** で許可を求めます。

表示中のファイルを参照することを許可された拡張機能（[`context:document`](./extension-permissions.md#context)）が Accessibility を使えるのは、ほかの機能がすでに許可を得ている場合だけです。この機能から Accessibility を要求することはありません。

**Request Access** を除き、macOS にアクセスを求めるのは、初期状態で無効な同梱拡張機能を有効にしたときだけです。拡張機能の切り替えが機能自体の切り替えになるため、必要な権限だけ要求します。Contacts を有効にすると Contacts へのアクセスを求めます。Running Apps に必要な macOS 権限はありません。

Calendar や Clipboard history など、そのほかの拡張機能を有効にしても macOS に許可は求めません。各機能の設定で要求します。拡張機能フォルダー自体を有効にしても、権限は要求しません。

Settings → Permissions は Accessibility、Bluetooth、Calendars、Contacts、Paste from Other Apps の利用元として拡張機能を一覧表示します。各権限を宣言したインストール済み拡張機能の名前と、未許可かどうかも表示します。ルールは[Capability broker](../capability-broker.md)を参照してください。

</details>

## Paste from Other Apps

**Paste from Other Apps** はクリップボード履歴と、クリップボードを読み取る拡張機能が使います。クリップボード履歴がバックグラウンドで記録するのは、状態が **Always Allow** の場合だけです。この行の **Request Access** はクリップボードを一度読み取り、macOS に許可を求めます。クリップボード履歴を有効にするときに行うのは、ポリシーの確認だけです。

<details>
<summary>macOS のバージョンと pasteboard policy</summary>

pasteboard のアクセス状態を macOS が報告するバージョンでは、クリップボード履歴がバックグラウンドで記録するのは **Always Allow** の場合だけです。古いバージョンにはこのポリシーがなく、状態は Allowed と表示されます。**Request Access** を選ぶと、クリップボードを一度読み取って macOS に許可を求め、System Settings に Dupin を表示します。クリップボード履歴を有効にするときに行うのは、ポリシーの確認だけです。macOS の設定が Ask または Deny の場合、**Open System Settings** から Privacy & Security を開き、Dupin にほかのアプリから Paste することを常に許可できます。

</details>
