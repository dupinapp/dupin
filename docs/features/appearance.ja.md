# 外観

外観では、パネルのテーマ（配色、フォント、形状）と、背後で動く背景エフェクトを設定できます。

## 開き方

**設定 → 外観**（パネル上で <kbd>⌘,</kbd>）を開くか、`config.toml` の `[theme]` と `backdrop` を設定します。

## 表示内容

- パネルを縮小したプレビュー。壁紙の上にガラスのように表示し、配色のアクセント色を重ねます（プレビューでは背景シェーダーは動きません）。**ライト**、**ダーク**、**システム**から表示モードを選べます。
- **配色**、**フォント**、**フォントサイズ**、**幅**、**行の高さ**、**角**のメニューと、**リセット**。
- パネルの背後に表示するシェーダーを選ぶ**背景**と、**シェーダーフォルダー**。

<AppearanceDemo>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/appearance-dark.png" />
<img alt="設定 → 外観。ライト、ダーク、システムの表示、配色、フォント、幅、行の高さ、角のプレビューと、背景およびシェーダーフォルダーが表示されています。" src="../images/settings/appearance-light.png" width="760" />
</picture>

[dupin.app](https://dupin.app/docs/features/appearance/) では、このページをブラウザー上で操作できます。背景を選ぶと、プレビュー内でシェーダーが動きます。

</AppearanceDemo>

## 設定できる項目

| 項目                                | 説明                                                                                       |
| ----------------------------------- | ------------------------------------------------------------------------------------------ |
| **配色**                            | **Default**、**Ocean**、**Rose**から選びます。TOMLで配色を設定すると**Custom**と表示します |
| **フォント**                        | **System**、**Monospace**、インストール済みのフォントから選びます                          |
| **幅**                              | **Narrow**、**Regular**、**Wide**から選びます                                              |
| **行の高さ**                        | **Compact**、**Comfy**、**Spacious**から選びます                                           |
| **背景の不透明度**                  | Liquid Glass の上に重ねるテーマ背景の濃さを**0%**から**100%**で設定します                  |
| **角**                              | **Square**、**14**、**28**から選びます。再起動するまで**再起動して適用**と表示します       |
| **リセット**                        | テーマを既定のパネルに戻します                                                             |
| **背景**                            | **Off**、**Flow**、シェーダーから選びます。[背景](#背景)を参照してください                 |
| **シェーダーフォルダー** → **開く** | `config.toml` と同じ場所にある `shaders` フォルダーを開きます                              |

## 注意点

- 幅、行の高さ、配色、文字の設定、背景の不透明度は、検索を消さずにすぐ反映されます。角の丸みを変えるには再起動が必要です。
- メニューではプリセットを選べます。背景の不透明度を細かく調整するには、スライダーかTOMLを使います。
- 読み取り専用の `config.toml` に `[theme]` がある場合だけメニューが無効になります。それ以外の変更はDupinの[暗号化ストレージ](./storage.ja.md)に保存します。
- 再読み込みした設定が無効な場合は、最後に正常だった設定を維持し、エラーを表示します。

## 設定ファイル

```toml
backdrop = "off" # "off", "flow", "ext:<package>/<shader>", または WGSL シェーダーのパス

[theme]
panel_width = 680
row_height = 72
corner_radius = 14
background_opacity = 45 # 0–100%。既定値は現在の外観に応じて決まります
font_family = "monospace" # "system", "monospace" またはインストール済みフォント名
font_size = 18
search_icon = "sf:sparkle" # "sf:" と SF Symbol 名、または数文字のテキスト

[theme.light]
background = "#E9F4FA"
accent = "#176EA6"

[theme.dark]
background = "#142734"
accent = "#176EA6"
```

| キー                                                                                                                  | 範囲または値                                                                                                                                               |
| --------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `backdrop`                                                                                                            | `"off"`（既定）、`"flow"`、`"ext:<package>/<shader>"`形式のパッケージシェーダー、またはWGSLファイルのパス。[シェーダー](./shaders.ja.md)を参照してください |
| `panel_width`                                                                                                         | 400～1200ポイント                                                                                                                                          |
| `row_height`                                                                                                          | 52～100ポイント。`3 * font_size + 7`以上                                                                                                                   |
| `corner_radius`                                                                                                       | 0～32ポイント。再起動後に反映されます                                                                                                                      |
| `background_opacity`                                                                                                  | 0～100%。既定は45%。Liquid Glassに重ねるテーマ背景だけに適用されます                                                                                       |
| `font_family`                                                                                                         | `"system"`（San Francisco）、`"monospace"`（SF Mono）、またはインストール済みフォント名                                                                    |
| `font_size`                                                                                                           | 12～20ポイント                                                                                                                                             |
| `search_icon`                                                                                                         | `"sf:magnifyingglass"`（既定）、`"sf:"`と別のSF Symbol名、または最大8文字のテキスト                                                                        |
| `[theme.light]`、`[theme.dark]` の `background`、`text`、`secondary`、`accent`、`selected_text`、`hover`、`separator` | `#RRGGBB`形式。省略した色にはシステム配色を使います                                                                                                        |

## 背景

パネルを表示している間、Ghosttyのターミナル背景にある `custom-shader` のように、シェーダーでパネル、検索欄、検索結果の背後を動かせます。既定の `"off"` は何も描画せず、ガラスのパネルをそのまま表示します。`"flow"` は組み込みの背景で、アクセント色がゆがんだノイズのように流れ、入力に合わせて変化します。設定画面ではサンプルと、`config.toml` の隣にある `shaders` フォルダー内の `.wgsl` ファイルを選べます。

サンプルと読み込み方法は[シェーダー](./shaders.ja.md)を、自分で作る方法は[独自シェーダーの作成](./shaders.ja.md#独自のシェーダーを作る)を参照してください。

## テーマ

テーマは組み込み機能なので、拡張機能を入れずに `[theme]` セクションだけを共有できます。`[theme]` を省略すると既定のパネルを使い、システムのライト／ダーク表示に従います。形状の値は整数ポイントです。配色を上書きする場合は、文字や選択範囲が読みやすい色を選んでください。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/appearance/ocean-dark.png" />
<img alt="幅400ポイントのパネルに等幅フォントと青系の色を設定し、Search GitHub for dupinを表示したテーマ。" src="../images/appearance/ocean-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/appearance/rose-dark.png" />
<img alt="バラ色のテーマを設定し、Search GitHub for dupinを表示したパネル。" src="../images/appearance/rose-light.png" width="680" />
</picture>

<details>
<summary>フォントと配色</summary>

`font_family` には、Font Bookに表示されるMac上のフォント名（`"Menlo"`、`"JetBrains Mono"`、`"Hiragino Sans"`など）を指定できます。カンマ区切りで指定すると、CSSと同じように順番に試します（`"Iosevka, JetBrains Mono"`）。利用できるフォントがない場合はシステムフォントに戻ります。設定 → 外観のフォントメニューにはインストール済みのフォントが表示されます。TOMLでしか指定できないフォント名は、確認済みの値としてそのまま残ります。

`search_icon` は、コマンドのチップが表示されるまで検索欄の先頭に置くアイコンです。`"sf:sparkle"` は、そのSF Symbolを副テキスト色で描き、フォントサイズにかかわらず欄の高さの中央に配置します。システムにないシンボル名を指定すると、既定の `"sf:magnifyingglass"` を表示します。テキストはテーマのフォントで描くため、`"⌕"`のような記号や絵文字も使えます。記号の描画位置ではなく行の中央に配置するので、`⌕`のように字形が行の下側にある場合は、検索語より低く見えます。

背景色はLiquid Glassに色を重ねて表示します。ヘッドレス描画では不透明な代替表示を使います。

</details>

<details>
<summary>設定画面での編集と再読み込み</summary>

設定 → 外観には、ライト、ダーク、システム表示のパネルを縮小してプレビューします。静止した壁紙に配色のアクセントを重ねたガラス表示で、プレビュー内では背景シェーダーは動きません。配色、フォント、形状のプリセットを選べます。細かな値はTOMLで編集してください。

変更の保存と競合処理には通常の設定と同じ仕組みを使います。競合検出ではテーマ全体を1つの設定として扱います。読み取り専用の `config.toml` に `[theme]` がある場合だけメニューを無効にし、それ以外の変更はDupinの暗号化ストレージに保存します。再読み込みした設定が無効な場合は、最後に正常だった設定を維持し、エラーを表示します。

幅、行の高さ、配色、文字の設定は、検索を消さずにすぐ反映されます。角の丸みを変更するには再起動が必要です。Runeを固定した場合、ネイティブの角はウィンドウ作成時にしか設定されないため、起動中のパネルではネイティブと描画上の角の両方が起動時の値のままです。

</details>

<details>
<summary>画面を表示しないテーマのプレビュー</summary>

画面を使わずに確認する場合は、一時ディレクトリー内の `$XDG_CONFIG_HOME/dupin/config.toml` に `scripts/themes/{default,ocean,rose}.toml` のいずれかをコピーし、次を実行します。

```sh
target/debug/dupin --script scripts/themes/preview.json --realtime \
  --snap /tmp/theme.png --at mark:end --size 680x500 --scale 2
```

Oceanでは幅を400、Roseでは900にします。このfixtureではホットキーと更新確認を無効にします。スクリーンショットを撮るときは、普段使っている設定を指定しないでください。画面を使わない描画でも、マテリアルの代替表示を使って、同じ解決済み配色、フォント、形状を表示します。

</details>
