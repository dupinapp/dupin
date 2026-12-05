# 同期

Dupinの同期は、iCloud Drive、Dropbox、Syncthingなど、ほかのツールが同期するフォルダーを使ってMac間のデータをエンドツーエンド暗号化します。Dupinのサーバーやアカウントは不要です。

## 開き方

**設定 → Sync**（パネル上で<kbd>⌘,</kbd>）を開くか、ターミナルで`dupin sync`を実行します。

## 表示内容

- 同期前は、同期フォルダーと**Choose Folder…**、**Turn On Sync**、**Turn On With Passphrase…**、**Join…**を表示します。
- 同期中は、フォルダー、キーの受け渡し方法、このMacの最終同期時刻、ほかのMacそれぞれの最終同期時刻、問題があればその内容を表示します。
- 有効にした直後は、復旧用パスフレーズを一度だけ表示します。**I've Written It Down**を押すまで確認できます。

**現在同期するデータ：**

- 利用履歴：開いた項目からDupinが学習した順位情報です。各Macが自分の記録を持ち、全Macの記録を合わせて順位を計算します。
- Dupinで追加した[スニペット](./snippets.md)。キーワードごとに1件です。同じキーワードは後の編集を優先し、削除するとすべてのMacから削除します。`config.toml`のスニペットは各Macに残り、同じキーワードならそちらを優先します。
- 読み取り専用の`config.toml`（Home Managerが作るものなど）に重ねて保存した設定。テーマ、Web検索、キーワード一覧など各Macで共通のキーを同期します。ホットキー、画面表示、権限関連のスイッチ、`[sync]`などデバイス固有の設定はMacから出ません。書き込み可能な`config.toml`もMacごとに使います。
- 拡張機能が保存するデータ。各Macで`storage:sync`を許可した場合に同期します（[拡張機能](./extensions.md)）。

インストール済み拡張機能の一覧と、必要に応じてクリップボード履歴も同期します。

## 操作

| キー／操作 | 内容 |
| --- | --- |
| **Turn On Sync**、`dupin sync on` | iCloud Driveが設定済みなら、その中の`Dupin`フォルダーに新しいVaultを作り、パスフレーズを生成します |
| **Choose Folder…**、`dupin sync on --folder ~/Dropbox/Dupin` | 別のフォルダーを使います |
| **Turn On With Passphrase…**、`dupin sync on --passphrase-stdin` | 自分で決めたパスフレーズを使います（コマンドラインでは標準入力から読みます） |
| **Join…**、`dupin sync join [--folder …]` | 同じフォルダーにある別のMacのVaultに参加します。パスフレーズは画面に表示しない入力欄で求めます |
| **Sync Now**、`dupin sync now` | すぐ同期します。それ以外は、変更から約2秒後にフォルダーへ書き込み、他のMacの変更をフォルダーに現れた時点で読み込み、5分ごとに全体を同期します |
| `dupin sync status` | フォルダー、キーの受け渡し方法、このMacのデバイスID、他のMacの最終同期時刻、問題を表示します |
| 他のMacの行にある**Remove This Mac**、`dupin sync remove-device ID` | 使わなくなったMacを削除します |
| **Turn Off**、`dupin sync off` | このMacの同期を停止します |

スクリプトで使う場合は`dupin sync`コマンドに`--json`を付けます。

## 注意点

- 生成したパスフレーズは**一度だけ**表示します。書き留めてください。iCloud Keychainがキーを渡さない限り、別のMacの参加時に必要です。
- ビルドが対応している場合、**Join…**でパスフレーズを空欄にするとiCloud Keychainを使います。
- SMB、AFP、WebDAV、FTP共有は拒否します。[同期対象フォルダー](#which-folders)を参照してください。
- 時計が5分を超えて進んでいるMacの変更は、時計が合うまで保留します。

<details>
<summary>パスフレーズとキー</summary>

自分でパスフレーズを指定しない場合、DupinはEFF長単語リストから6語（約77ビット）を生成し、**一度だけ**表示します。書き留めてください。自分で指定する場合は12文字以上で、よく使われるパスワードは使えません。パスフレーズはArgon2idでフォルダー内のVaultキーを保護します。Macごとに約0.5秒かかります。パスフレーズはディスクに保存せず、コマンドラインにも入力しません。

Keychainアクセスグループで署名したビルド（Nixやアドホックビルドを除く）は、iCloud Keychainを通じてエンドツーエンド暗号化したキーもほかのMacへ渡します。同じApple AccountにサインインしたMacならパスフレーズなしで参加できます。DupinはiCloud Keychainが有効か判定できないため、どの場合もバックアップ用のパスフレーズを表示します。

各Macは自分専用のキーをKeychainに保存します。これは同期しません。そのため、iCloudからサインアウトしたりパスフレーズを失ったりしても、すでにMacにあるデータはロックされません。

フォルダー内に置くデータは、Mac上でフォルダーには知られないキーを使って暗号化します。例外は平文の小さなヘッダー`vault.dupin`で、Vault名とパスフレーズでラップしたキーを保持します。仕組みと理由は[同期設計](../design/sync.md)を参照してください。

</details>

<details>
<summary>利用履歴の同期</summary>

各Macは自分の記録を持ち、全Macの情報を合わせて順位を計算するため、あまり使わないMacでもほかのMacの履歴を活用できます。ホームフォルダー内の項目パスは相対パスで照合するため、ユーザー名が異なるMacでも同じファイルを1項目として扱います。他のMacが記録したパスをこのMacで確認することはありません。その項目がこちらの検索結果にも現れた場合だけ、順位に反映します。

</details>

<details>
<summary>状態に表示する問題</summary>

- 開けなかったファイル：再試行し、削除しません。
- 時計が5分を超えて進んでいるMac：時計が合うまで変更を保留します。
- 新しいDupinがフォルダーへ書き込みました。

</details>

<details>
<summary>Macの削除と同期の停止</summary>

`dupin sync remove-device ID`は、たとえば90日以上離れていたMacを削除する場合に使います。そのMacだけにあるデータをほかのMacへ引き継いだ後、ファイルをフォルダーから削除します。戻ってきたMacは新しいデバイスIDで再参加します。

`dupin sync off`を実行すると、利用履歴はすぐにそのMac専用キーに戻ります。そのMacだけにあったデータをほかのMacが引き継いだ後にファイルをフォルダーから削除します。他のMacが同期していない場合は、フォルダー内に残ります。

</details>

## 設定

`[sync]`は同期せず、Macごとに設定します。

```toml
[sync]
folder = "~/Library/Mobile Documents/com~apple~CloudDocs/Dupin" # dupin sync onで選んだフォルダーより優先
allow_nfs = false
usage = true # 利用履歴
snippets = true # Dupinで追加したスニペット
settings = true # 読み取り専用config.tomlに重ねて保存した共有設定
```

| キー | 既定値 | 意味 |
| --- | --- | --- |
| `folder` | `dupin sync on`で選んだフォルダー | 同期フォルダー。ここで設定すると選択したフォルダーより優先します |
| `allow_nfs` | `false` | NFS共有上のフォルダーを許可します |
| `usage` | `true` | 利用履歴を同期します |
| `snippets` | `true` | Dupinで追加したスニペットを同期します |
| `settings` | `true` | 読み取り専用`config.toml`に重ねて保存した共有設定を同期します |

同期中は設定 → Syncにも同じスイッチがあります。

<details>
<summary>データの種類ごとに同期を停止する</summary>

種類別のスイッチをオフにすると、このMacではその種類のデータを保持したまま送受信を停止します。他のMacへ引き継いだ後にファイルをフォルダーから削除します。再度オンにすると同期へ戻り、その間にほかの場所で削除されたデータは取り除きます。

</details>

Home Managerでは`programs.dupin.settings.sync.folder`を設定します。この方法でも、最初のMacで一度`dupin sync on`、ほかのMacで`dupin sync join`が必要です。キーをNixから渡せないためです。

## フォルダーの選び方

Dupinのデータフォルダー内またはその親フォルダーでなく、SMB、AFP、WebDAV、FTP共有でもないフォルダーなら、どの同期ツールでも使えます。これらの共有ではファイルを一度に置き換えられません。NFSは`[sync]`で`allow_nfs = true`にしない限り拒否します。Vaultがすでにあるフォルダーでは、2つ目を作らず既存のVaultに参加します。

<details>
<summary>Dupinによるフォルダーの使用方法</summary>

フォルダー内のリンクはたどらないため、誰かが置いたリンクで読み書き先を変更されません。各MacはランダムIDを付けた自分のファイルだけを書き込みます。同期ツールが競合解決をする必要はありません。フォルダーの内容や各ファイルの名前から、同期データの種類が分かることもありません。

</details>

## 保護する内容

フォルダーをホストする人や内容・バックアップを読める人にも、同期データの内容、名前、キーは分かりません。キーを持つMacからはすべて読み取れます。紛失したMacは`dupin sync remove-device`で削除してください。

<details>
<summary>セキュリティの詳細</summary>

フォルダーのホストや内容・バックアップを読める人に分かるのは、Macの台数とファイルの数、サイズ、タイミングだけです。キーを持たない人がファイルを変更、切り詰め、移動、再送すると、開けずにスキップします。古い正規ファイルを戻しても、すでにMacが持つ新しい版を置き換えません。書き込み権限のある人はファイルを削除したり同期を妨げたりできます。`dupin sync remove-device`で削除したMacにも、すでに同期済みのデータは残ります。

フォルダーに置くレコードの暗号化と再暗号化については、[暗号化ストレージ](./storage.md)の「形式と内部構造」を参照してください。

</details>

## 謝辞

パスフレーズの単語リストはElectronic Frontier Foundationによる[EFF長単語リスト](https://www.eff.org/deeplinks/2016/07/new-wordlists-random-passphrases)で、CC BY 3.0 USライセンスです。よく使われるパスワードの一覧は[SecLists](https://github.com/danielmiessler/SecLists)から取得し、MITライセンスです。どちらも`crates/dupin-sync/data`にあり、Dupinのサードパーティー通知（`dupin --licenses`）にライセンスを記載しています。
