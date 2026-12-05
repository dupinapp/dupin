# 起動中のアプリ

Dupinの一覧から、現在起動中のアプリを切り替えずに非表示、終了、強制終了できます。アプリのアクションからも同じ操作ができます。

## 開き方

設定 → 拡張機能で **Running Apps** を有効にし、`quit` と入力して <kbd>Space</kbd> を押します。続けてアプリ名やBundle IDの一部を入力します（例：`quit sa`、`quit com.apple`）。いつもどおりメイン検索でアプリを見つけて <kbd>⌘K</kbd> を押す方法もあります。

## 表示内容

- `quit` の検索結果には、Dockに表示されるアプリが1行ずつ並びます。アプリ名、Bundle ID、前面にあるアプリの **Active** または隠れているアプリの **Hidden** を表示します。バックグラウンドアプリとDupin自身は表示しません。
- macOSが直近2秒以内に報告した一覧を表示します。パネルを開いている間もDupinが再取得し、結果を更新します。
- メイン検索でアプリのアクションを開くと、そのアプリのアクションに加えて、起動中は **Hide**、**Quit**、**Force Quit…** が表示されます。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/running-apps/list-dark.png" />
<img alt="quit と入力すると起動中のアプリが表示されます。SafariにはActive、MusicにはHiddenのラベルが付き、Notes、Preview、FinderとそれぞれのBundle IDも表示されます。" src="../images/running-apps/list-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/running-apps/actions-dark.png" />
<img alt="メイン検索でNotesを選んで⌘Kを押すと、Open、Reveal in Finder、Quick Look、Hide、Quit、Force Quit…、Send to…が表示されます。" src="../images/running-apps/actions-light.png" width="680" />
</picture>

## 操作

<kbd>↩</kbd>を押すとアプリを終了します。<kbd>→</kbd>または<kbd>⌘K</kbd>でほかの操作を表示します。

| キー／操作           | 内容                                                                             |
| -------------------- | -------------------------------------------------------------------------------- |
| **Quit**             | Dockの「終了」と同じようにアプリへ終了を依頼し、終了したかどうかを知らせます     |
| **Hide**             | アプリ上で<kbd>⌘H</kbd>を押したときと同じように隠します                          |
| **Force Quit…**      | 確認後、強制終了ウィンドウと同じように直ちに停止します。作業内容は保存されません |
| **Reveal in Finder** | Finderでアプリを選択して表示します                                               |

メイン検索のアプリ行でも、**Hide**、**Quit**、**Force Quit…**を同じように使えます。

その他のキーは[キー操作](../usage.md#keys)を参照してください。

## 注意点

- 既定では無効です。
- macOSのアクセス許可は不要です。DupinはDockと同じ方法でアプリに終了や非表示を依頼し、Automation権限は使いません。
- 保存確認中のアプリや終了を拒否したアプリは終了していません。Dupinは最大2秒待ってその旨を知らせます。アプリ側の確認に答えるか、**Force Quit…**を使ってください。
- アプリ行のアクションは、そのアプリの起動中だけ表示します。アクションを開いた時点で確認するため、入力のたびに確認を待つことはありません。
- [ホットキー](./hotkeys.md#rows)を使うと、パネルを開かずにアプリを終了できます。`running-apps/`とBundle IDを指定します（例：`running-apps/com.apple.Safari`）。

## 設定

Running Apps に `config.toml` の設定項目はありません。設定 → 拡張機能で有効／無効を切り替えます。または、`config.toml` の隣にある `extension-grants.toml` で事前に設定できます（[Nixでの宣言](./extensions.md#declaring-them-with-nix)）。

```toml
version = 1

[packages."bundled:running-apps"]
enabled = true
```

アプリのアクションに表示しないものは `hide` に、順番を変えるものは `order` に指定します（ほかのアプリ操作と同様です。[表示と順序](./advanced.md#hide-and-order)を参照してください）。

```toml
[advanced.kinds.app]
hide = ["running-apps/quit_forcibly"]
order = ["open", "running-apps/quit"]
```

| 操作            | 名前                         |
| --------------- | ---------------------------- |
| **Hide**        | `running-apps/hide`          |
| **Quit**        | `running-apps/quit`          |
| **Force Quit…** | `running-apps/quit_forcibly` |

```toml
[bindings."ctrl+alt+q"]
target = "dupin"
command = "running-apps/com.apple.Safari"
```

<details>
<summary>拡張機能のアクセス範囲</summary>

Running Apps は次の3つのアクセス範囲を持ちます。設定 → 拡張機能に表示されます。

| 範囲           | 許可する操作                                                    |
| -------------- | --------------------------------------------------------------- |
| `apps:read`    | 起動中のアプリを確認する                                        |
| `apps:control` | 選択したアクションからアプリを非表示、終了、強制終了する        |
| `rows:app`     | 選択したHide、Quit、Force Quit…アクションにアプリ行のパスを渡す |

同梱拡張機能は、標準状態では実行中にこの3つすべてを使えます。設定画面でいずれかを取り消すと、その範囲で許可される操作ができなくなります。

</details>

<details>
<summary>仕組みと変更方法</summary>

一覧とアクションは [`extensions/running-apps`](../../extensions/running-apps) にあるTypeScriptで実装され、[`apps`機能](./extension-permissions.md#apps)を通じてアプリ情報を取得します。アプリ行のアクションはパッケージが宣言する[種類別アクション](./advanced.md#extensions)で、Dupinは既定でこれらを組み合わせます。

変更するには、拡張機能を取り出してコピーを編集します。

```sh
dupin ext eject running-apps
```

コピーは独自の拡張機能となり、同梱版のアクセス許可は引き継ぎません。[組み込み拡張機能の置き換え](./extensions.md#overriding-a-built-in)を参照してください。

</details>
