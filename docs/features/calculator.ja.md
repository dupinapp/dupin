# 計算機

Dupin は入力中に計算や単位・通貨の変換を行います。

## 開き方

アプリ検索に計算式を入力します。

| 入力例                                    | 内容                                                           |
| ----------------------------------------- | -------------------------------------------------------------- |
| `12*3`、`2^10`、`(1+2)/3`、`15% of 200`   | 算術計算                                                       |
| `5 km to mi`、`100 f to c`、`1 GiB in MB` | 単位変換                                                       |
| `100 USD to JPY`、`€50 in GBP`、`10 GBP`  | 通貨換算。有効にすると使えます（`10 GBP` は EUR に換算します） |

## 表示される内容

- アプリより上に計算結果を表示します。
- 通貨換算では、レートの確認日を表示します。過去12時間以内に更新されていない場合は、キャッシュ済みと表示します。

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calculator/arithmetic-dark.png" />
<img alt="パネルに 12*3 と入力され、計算結果の 36 が表示されています。" src="../images/calculator/arithmetic-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calculator/units-dark.png" />
<img alt="パネルに 5 km to mi と入力され、約 3.1068559612 mi という結果が表示されています。" src="../images/calculator/units-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calculator/clip-dark.webp" />
<img alt="12*3 と入力すると最初の検索結果に 36 が表示されます。⌘A を押して 5 km to mi と入力すると、3.11 マイルに換算されます。" src="../images/calculator/clip-light.webp" width="680" />
</picture>

## できること

| キー／操作   | 動作                                                                 |
| ------------ | -------------------------------------------------------------------- |
| <kbd>↩</kbd> | 単位や概算表示を除いた数値をコピーします                             |
| **Send to…** | コピー可能な数値をほかの機能に渡します（[Send to](./send-to.ja.md)） |

ほかのキー操作は[キー操作](../usage.ja.md#キー操作)を参照してください。

## 補足

- 通貨換算は初期状態では無効です。有効にすると、Dupin がバックグラウンドで為替レートをダウンロードします。リクエストに検索文字列は含まれません。
- 数字を含む入力だけが計算機に渡されます。名前や単語は渡されません。

## 設定

```toml
calculator = true # アプリ検索に計算結果と単位換算を表示します
calculator_currency = false # 計算機が有効なときに為替レートをダウンロードします
```

| キー                  | 初期値  | 説明                                                                             |
| --------------------- | ------- | -------------------------------------------------------------------------------- |
| `calculator`          | `true`  | 計算結果を表示します。変更はすぐ反映されます。Settings → Search → **Calculator** |
| `calculator_currency` | `false` | アプリ検索で通貨を換算します。Settings → Search → **Currency conversion**        |

<details>
<summary>為替レート</summary>

Dupin 本体は欧州中央銀行が公開している基準レートを、最大12時間に1回バックグラウンドで確認し、計算機に渡します。拡張機能からネットワークには接続しません。リクエストに検索文字列は含まれません。

計算機は最後に取得した有効なレートをオフラインでも使い、確認日を表示します。過去12時間以内に更新されていない場合は、キャッシュ済みと表示します。レートは `~/Library/Caches/Dupin/calculator` に保存されます。`XDG_CACHE_HOME` が設定されている場合は `$XDG_CACHE_HOME/dupin/calculator` を使います。

</details>

<details>
<summary>仕組み</summary>

Calculator は `calculator` という[同梱拡張機能](./extensions.ja.md#同梱拡張機能)です。計算には Dupin の計算機を使います。メイン検索で入力に数字が含まれている場合だけ、Dupin がその入力を拡張機能に渡します。名前や単語は渡されません。

Settings → Extensions では組み込みコマンドとして表示され、`query` と `calculator` の許可を持ちます。どちらかの許可を取り消すと、計算結果を表示しません。`dupin ext eject calculator` で拡張機能フォルダーにコピーすると、内容を変更できます。変更したコピーは、Settings → Extensions で有効にして `query` を許可するまで入力内容を受け取りません。

</details>
