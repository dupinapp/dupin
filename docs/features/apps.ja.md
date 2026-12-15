# アプリ

Dupin はインストール済みアプリをあいまい検索し、選んだアプリを開きます。

## 開き方

パネルを開き、アプリ名の一部を入力します。

## 表示される内容

- 一致するアプリを1行ずつ表示し、一致度の高いものを先頭に並べます。
- macOS が認識している別名で一致した場合、その名前をフォルダー名より先に表示します。
- 実行可能な[スクリプトコマンド](./scripts.ja.md)も同じ一覧に表示します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/apps/clip-dark.webp" />
<img alt="mus と入力すると Music が先頭に表示されます。↓ で次のアプリに移動し、→ でアクションを表示できます。" src="../images/apps/clip-light.webp" width="680" />
</picture>

## できること

| キー／操作                                 | 動作                                                                                                                                                  |
| ------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| <kbd>↩</kbd>                               | アプリを開きます                                                                                                                                      |
| <kbd>⌘↩</kbd>                              | Finder でアプリを表示します                                                                                                                           |
| <kbd>⌘Y</kbd>                              | Quick Look でプレビューします                                                                                                                         |
| <kbd>→</kbd>、<kbd>⌘K</kbd>、<kbd>⌃K</kbd> | Open、Reveal in Finder、Quick Look、Pin to Recent Items、Unpin from Recent Items（最近使った項目が有効な場合）、Send to… などのアクションを表示します |

ピン留めしたアプリは、入力前に表示される[最近使った項目](./recent-items.ja.md)の先頭に並びます。最近使った項目は初期状態では無効です。無効の場合、ピン留めを表示する場所がないため、アプリのアクションにもピン留め操作は表示されません。ピン留めは `config.toml` の `pinned_apps` に保存され、この Mac だけで使われます。検索語を入力すると、通常の一致度と使用履歴に基づいて順位を付けます。

[実行中のアプリ](./running-apps.ja.md)を有効にすると、実行中のアプリには **Hide**、**Quit**、**Force Quit…** も表示されます。

ほかのキー操作は[キー操作](../usage.ja.md#キー操作)を参照してください。

## 補足

- `/Applications`、`/System/Applications`、`~/Applications` の直下にある `.app` バンドルを検索します。また、macOS が別の場所で管理する Finder、Archive Utility、Directory Utility、Feedback Assistant、Keychain Access、Ticket Viewer、Wireless Diagnostics も検索します。
- macOS が認識している次のいずれかの名前で検索できます。
  - Finder に表示されるローカライズ済みの名前（日本語の Mac では System Settings を「システム設定」と表示します）
  - 別名がある場合はアプリのファイル名
  - Spotlight の別名やキーワード。「Codex」と入力すると以前の名前である ChatGPT、「System Preferences」と入力すると System Settings、「browser」と入力すると Safari が検索されます。
- 引数を取るスクリプトを選ぶと、引数用の入力欄が別に開きます。出力は一覧内に表示するか、Script Output ウィンドウに流せます。

<details>
<summary>順位付けの詳細</summary>

一致度を次の4段階で評価し、上の段階を先に表示します。

1. 大文字小文字、空白、`.app` を無視した名前全体（`line` で LINE）
2. 入力した文字で始まる名前、またはその文字で始まる単語を含む名前（`ar` で Ardia、`time` で FaceTime。名前の途中の大文字も単語の始まりとして扱います）
3. 最初の単語から作った頭文字（`am` で Activity Monitor、`vsc` または `vscode` で Visual Studio Code、別名 Apple Radio に対する `ar` で Music）
4. 入力した文字を順番どおりに含む、そのほかの名前（`ar` で Calendar）

同じ段階では、一致度が高い項目を先にします。たとえば、単語を飛ばさずにすべての頭文字が一致する名前は、途中の単語を飛ばす名前や、一部の頭文字しか一致しない名前より先です。別名よりアプリ本来の名前を少し優先します。よく開くアプリや、同じ検索語で選んだアプリは順位が上がります。ただし順位が上がるのは同じ段階の中だけです。何度使っても、一致度が低いアプリが、入力した文字で始まる名前のアプリを追い越すことはありません。同じ検索語で選んだ結果は、最初の数日間は全て反映され、その後は時間とともに影響が小さくなります。間違えて `ar` で開いたアプリより、今選んでいるアプリが先に表示されるようになります。

[システムコマンド](./system-commands.ja.md)、スクリプト、System Settings のパネル、拡張機能カタログも、同じ段階でアプリと一緒に順位付けし、選択履歴から学習します。たとえば `lock` では、Clock よりも、起動する Lock Screen が先に表示されます。同じ一致度の結果ではアプリを先にします。[`builtin.fuzzy` 以外の matcher](./advanced.ja.md#データソース) は独自の尺度で順位を付けるため、その結果はアプリの後に表示します。

</details>

[最近使った項目](./recent-items.ja.md) · [キーワード](./keywords.ja.md)
