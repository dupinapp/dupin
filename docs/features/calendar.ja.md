# カレンダー

Dupin では、カレンダーの予定を一覧表示して検索できます。

## 開き方

**Calendar search** が有効な状態で `cal` と入力して <kbd>Space</kbd> を押します。または [calendar](./keywords.md#aliases) のエイリアスを使います。

## 表示される内容

- 何も入力していないときは、今後7日間の予定を最大30件表示します。
- 参加できる時間指定の会議が開催中、または15分以内に始まる場合、**Now** または **Next** の下に先頭表示します。`cal` と <kbd>Space</kbd> を押してから <kbd>↩</kbd> を押すと、会議に参加できます。複数ある場合は、開始時刻が現在に最も近い予定を先に表示します。
- 文字を入力すると、タイトルまたは場所が一致する予定を、30日前から90日後まで検索します。語順は問いません。
- 予定を日付ごとの見出しに分けて表示します。Today、Tomorrow、その後に曜日と日付を表示します。検索した場合、終了済みの予定は最後に Earlier の下へ表示します。
- 時刻は Mac のローカルタイムゾーンで、各予定のカレンダー名とともに表示します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calendar/upcoming-dark.png" />
<img alt="Calendar search の入力前の状態。Today、Tomorrow、曜日の見出しごとに予定が表示され、時刻とカレンダーが記載されています。Design review には Google Meet のタグがあります。" src="../images/calendar/upcoming-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calendar/join-dark.png" />
<img alt="Google Meet で参加できる開催中の Standup が Now の先頭で選択され、その下に Today と Tomorrow の予定が並んでいます。" src="../images/calendar/join-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calendar/clip-dark.webp" />
<img alt="cal と Space で Calendar search に切り替わり、今後の予定が日付ごとに表示されます。↓ で予定間を移動すると、見出しは飛ばして選択します。" src="../images/calendar/clip-light.webp" width="680" />
</picture>

## できること

| キー／操作                        | 動作                                                                                                 |
| --------------------------------- | ---------------------------------------------------------------------------------------------------- |
| <kbd>↑</kbd> <kbd>↓</kbd>         | 見出しを飛ばして予定を移動します                                                                     |
| <kbd>↩</kbd>                      | 会議リンクがある予定では **Join Meeting** で参加します。会議リンクのない予定では Calendar で開きます |
| <kbd>⌘↩</kbd>                     | 会議リンクがある予定を Calendar で開きます（**Open in Calendar**）                                   |
| <kbd>→</kbd> または <kbd>⌘K</kbd> | 予定のアクションを表示します                                                                         |

ほかのキー操作は[キー操作](../usage.md#keys)を参照してください。

## 補足

- 初期状態では無効です。
- Calendars へのフルアクセスが必要です。Settings で Calendar search を有効にしたとき、または `config.toml` で有効にしていた場合は初回利用時に要求します。Settings → Permissions からも要求できます。拒否された場合は、パネルと権限の行から System Settings → Privacy & Security → Calendars を開きます。そこで許可した後、`cal` をもう一度実行してください。
- Calendar の検索結果は Snapshots と検索履歴に含まれません。
- **Join Meeting** は、Google Meet、Zoom、Microsoft Teams、FaceTime、Webex の会議リンクを開きます。Dupin は予定の URL、場所、メモの順にリンクを探し、どのサービスの会議かを行のタグに表示します。対象は `https` の会議リンクだけです。agenda や dial-in ページなどのリンクは表示しません。会議リンクがほかの場所にある予定では **Open in Calendar** だけを表示します。招待状のリンクを見つけられるよう、長いメモの先頭と末尾から8 KiBずつ確認します。
- Dupin は非公開の Calendar link を使います。Calendar が予定または繰り返し予定を解決できない場合、選択せずに開くことがあります。

## 設定

```toml
[calendar]
enabled = true # cal キーワードを予約します
```

| キー                 | 初期値  | 説明                                                                                                                                         |
| -------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `[calendar] enabled` | `false` | Calendar search を有効にして `cal` キーワードを予約します。無効にすると、コマンドをすぐに削除します。Settings → Search → **Calendar search** |

Calendar には2つ目の切り替えがあります。Settings → Extensions にある `calendar` パッケージの行で、ほかの拡張機能と同じように有効／無効にします。両方が有効なときだけ `cal` が応答します。

<details>
<summary>2つの切り替え</summary>

**Calendar search** はコマンドとキーワードの有無を決め、パッケージの切り替えは拡張機能を実行できるかどうかを決めます。Calendar search が有効でもパッケージが無効なら、`cal` は Calendar search が使えないことを表示し、パッケージの行には無効であることを示します。

</details>

<details>
<summary>予定時刻の表示</summary>

開催中の予定は Today の下に表示します。日付見出しの下では、行に時刻または「All day」だけを表示します。複数日にまたがる予定や Earlier の予定には日付も表示し、今年以外の予定には年も表示します。

</details>

## 仕組み

<details>
<summary>同梱拡張機能</summary>

Calendar search は `calendar` という[同梱拡張機能](./extensions.md#bundled-extensions)です。TypeScript パッケージの [`extensions/calendar`](../../extensions/calendar) は Dupin.app に含まれています。**Calendar search** が有効な場合に限り、`cal` キーワードで動作します。

Settings → Extensions では、提供元、パッケージの切り替え、許可状態とともに組み込みコマンドとして表示します（[設定](#configuration)）。[`calendar` 機能](./extension-permissions.md#calendar)で予定を読み取ります。同梱パッケージには30日前から90日後までを最初から許可しています。予定の表示形式は拡張機能が作ります。macOS の Calendar アクセスは、上記の手順どおり Dupin 本体が要求します。拡張機能が直接要求することはありません。

カレンダーサービスは入力語を予定のタイトルと場所に照合し、一致した予定だけを拡張機能へ渡します。拡張機能ホストの JavaScript には `Intl` がないため、サービスは予定の日付、時刻、日付範囲もこの Mac の locale と time zone に合わせて渡します。また、Calendar で開くためのリンクを提供します。

会議に参加するリンクを探すために予定のメモを読むのは Dupin 本体です。メモや、パスコードを含む可能性のあるリンクを拡張機能に渡しません。どのサービスの会議かという情報と、[保持されたリンク](../capability-broker.md#held-links)だけを **Join Meeting** 用に渡します。選択時に Dupin がリンクを開きます。

</details>

<details>
<summary>変更する</summary>

予定の表示方法を変更するには、拡張機能フォルダーにパッケージをコピーして編集します。

```sh
dupin ext eject calendar
```

拡張機能フォルダーが有効な間は、同梱版の代わりにコピーした拡張機能が、引き続き **Calendar search** の管理下で `cal` に応答します（[組み込み機能の置き換え](./extensions.md#overriding-a-built-in)）。同梱パッケージを変更するとサードパーティー拡張機能として扱われるため、イベントを表示する前にパネルで有効化し、カレンダーの読み取りを許可する必要があります。コピーを削除すると同梱版に戻ります。`dupin ext test` で `extensions/calendar/fixtures` の[fixture](./extension-testing.md#fixtures)を再生できます。

</details>
