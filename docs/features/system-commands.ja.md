# システムコマンド

パネルから Mac をスリープ、ロック、再起動するなどの操作を実行できます。

## 開き方

メイン検索に `sleep` や `lock` などのコマンド名を入力します。

## 表示される内容

- 一致するコマンドを1行ずつ表示します。ライト／ダーク表示の両方で、テキストと同じ色の SF Symbols を使います。Sleep は月、Lock Screen は南京錠、Sleep Displays はディスプレイ、Toggle Dark Mode は半分塗られた円、Restart は円形矢印、Shut Down は電源、Log Out はドアから出る矢印、Empty Trash はゴミ箱の記号です。
- **Dupin Settings** と **Snapshots** は歯車とビューファインダー、**Restart Dupin** は円形矢印、**Update Dupin** は円の中の下向き矢印で表示します。

## できること

| キー／操作                                                               | 動作                                                                         |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------------------- |
| **Sleep** で <kbd>↩</kbd>                                                | Mac をスリープ状態にします                                                   |
| **Sleep Displays** で <kbd>↩</kbd>                                       | Mac を起動したままディスプレイを消灯します                                   |
| **Lock Screen** で <kbd>↩</kbd>                                          | 現在のセッションをロックします                                               |
| **Toggle Dark Mode** で <kbd>↩</kbd>                                     | システムの外観を切り替えます                                                 |
| **Restart**、**Shut Down**、**Log Out**、**Empty Trash** で <kbd>↩</kbd> | **Cancel** が選択された確認画面を開きます                                    |
| 確認画面でコマンドを選んで <kbd>↩</kbd>                                  | コマンドを実行します                                                         |
| **Restart Dupin** で <kbd>↩</kbd>                                        | Dupin Settings → General → Advanced の **Relaunch** と同じように再起動します |
| **Update Dupin** で <kbd>↩</kbd>                                         | ダウンロード済みの更新を適用するか、今すぐ更新を確認します                   |

## 補足

- **Restart**、**Shut Down**、**Log Out**、**Empty Trash** は初期状態では無効です。**System Command Automation** を有効にすると表示されます。
- loginwindow または Finder に Apple Events を送ります。コマンドを確認した後、macOS がオートメーションの許可を求める場合があります。許可しなかった場合は、**System Settings → Privacy & Security → Automation** で Dupin の設定を確認してください。
- 失敗した場合はランチャーに表示します。
- コマンドはアプリと同じように順位付けされます。アプリと同様に、入力した文字ごとに選択したコマンドを記憶します（[アプリ](./apps.ja.md#補足)）。
- [ホットキー](./hotkeys.ja.md#行)を設定すると、パネルを開かずにコマンドを実行できます。Settings → Keywords で記録するか、`system/sleep` などを割り当てます。**Restart**、**Shut Down**、**Log Out**、**Empty Trash** は引き続き確認が必要です。ショートカットで行を表示し、<kbd>↩</kbd> で確認画面を開きます。
- **Restart Dupin** と **Update Dupin** に System Command Automation は不要です。**Update Dupin** は自動更新に対応したリリースビルドでのみ表示されます。`DUPIN_DISABLE_UPDATES=1` の場合や Nix、cargo のビルドでは表示されません。詳しくは[アップデート](./updates.ja.md)を参照してください。

<details>
<summary>Dupin のコマンド</summary>

**Restart Dupin** はダウンロード済みの更新を適用してから、実行中のスクリプトを終了します。

ダウンロード済みの更新がない場合、**Update Dupin** はすぐに更新を確認し、最新であること、ダウンロード中または適用準備が完了したこと、このアプリを置き換えられないためダウンロードが必要なこと、または確認に失敗した理由をランチャーに表示します。

</details>

## 設定

```toml
system_automation = false # Apple Events を送信する Restart、Shut Down、Log Out、Empty Trash を表示します
```

| キー                | 初期値  | 説明                                                                                                                                |
| ------------------- | ------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `system_automation` | `false` | Restart、Shut Down、Log Out、Empty Trash を表示します。Settings → General → Advanced → **System Command Automation** で切り替えます |
