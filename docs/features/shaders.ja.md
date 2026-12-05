# シェーダー

背景シェーダーはWGSLファイルで、Ghosttyのターミナル背景にある`custom-shader`のように、パネルが表示されている間、パネル、検索欄、検索結果の背後でアニメーションします。

<BackdropDemo>

[dupin.app](https://dupin.app/docs/features/shaders/)では、ブラウザー上で動く組み込みシェーダーやサンプルを背景に、実際に入力できるパネルを表示します。

</BackdropDemo>

## 開き方

**設定 → 外観**（パネル上で<kbd>⌘,</kbd>）の**背景**から選ぶか、`config.toml`の`backdrop`を設定します。**シェーダーフォルダー**行の**開く**ボタンで、`config.toml`の隣にある`shaders`フォルダーを開きます。

## 表示内容

- **背景**には**Off**、**Flow**、4つのサンプル、`shaders`フォルダー内のすべての`.wgsl`ファイル、インストール済みパッケージが提供するシェーダーが表示されます。
- ファイルを読み込めない、またはコンパイルできない場合は、パネルを開くたびにエラーを表示します。修正すると表示できます。

| シェーダー | 描画内容 |
| --- | --- |
| `flow`（組み込み） | アクセント色がゆがんだノイズのように流れ、入力に合わせて変化します |
| [Aurora](../../examples/shaders/aurora.wgsl) | 緑と紫の光のカーテン、きらめく星 |
| [Embers](../../examples/shaders/embers.wgsl) | 揺れる炎から舞い上がる火の粉 |
| [Snow](../../examples/shaders/snow.wgsl) | 視差のある3層を落ちていく雪片 |
| [Matrix](../../examples/shaders/matrix.wgsl) | 入力に合わせて明るくなる文字の雨 |

## 操作

| キー／操作 | 内容 |
| --- | --- |
| **背景**でサンプルを選ぶ | `shaders`フォルダーにコピーし（すでにあれば再コピーせず）、`backdrop`をそのコピーに設定します |
| **シェーダーフォルダー**行の**開く** | `config.toml`の隣にある`shaders`フォルダーを開きます |
| `.wgsl`ファイルを保存してホットキーを押す | 新しい内容を表示します |
| **Off**を選ぶ | 何も描画せず、ガラスのパネルをそのまま表示します |
| `dupin ext install github:someone/shaders` | パッケージのシェーダーをインストールします。[共有方法](#sharing-shaders)を参照してください |

## 注意点

- パネルを表示するたびにファイルを読み、内容が変わった場合にコンパイルします。ファイルに問題がある間は、最後にコンパイルできた版を使い、まだ成功した版がなければ`flow`を描画します。パッケージのシェーダーも毎回探し直すため、パッケージを更新または削除すると次に開いたときに反映します。
- システム設定 → アクセシビリティ → ディスプレイで「視差効果を減らす」を有効にすると、背景は静止します。
- ファイルの最大サイズは32 KBです。

## 設定

```toml
backdrop = "shaders/aurora.wgsl" # "off"、"flow"、"ext:<package>/<shader>"、またはWGSLシェーダーのパス
```

| キー | 既定値 | 値 |
| --- | --- | --- |
| `backdrop` | `"off"` | `"off"`、`"flow"`、インストール済みパッケージが提供する`"ext:<package>/<shader>"`、WGSLファイルのパス。`~/`はホームディレクトリー、相対パスは`config.toml`からの相対パスです |

## 独自のシェーダーを作る

設定画面に表示するには、`config.toml`の隣にある`shaders`フォルダーへ`.wgsl`ファイルを置き、次の関数を定義します。

```wgsl
fn backdrop(p: vec2f, b: Backdrop) -> vec4f
```

`p`はパネル左上からのピクセル位置をポイント単位で表します。アルファ付きのsRGB色を、プリマルチプライせずに返します。Dupinがアルファをプリマルチプライし、角に合わせて切り取り、テキストの下でガラスに重ねます。

`b`には次の情報が入ります。

| フィールド | 型 | 意味 |
| --- | --- | --- |
| `size` | `vec2f` | パネルのポイント単位のサイズ。高さは検索結果数によって変わります |
| `time` | `f32` | パネル表示後の秒数。表示開始時の演出に使います。「視差効果を減らす」が有効だと止まります |
| `dark` | `f32` | ダークテーマなら1、ライトテーマなら0です |
| `accent` | `vec3f` | テーマのアクセント色（sRGB）です |
| `keystroke` | `f32` | 最後に検索語を変更してからの秒数。最大10000。初回変更前と「視差効果を減らす」が有効なときは10000です |
| `query` | `f32` | 検索語の文字数です |
| `searching` | `f32` | 検索中は1、「視差効果を減らす」が有効なら0です |
| `mode` | `f32` | アプリは0、ファイル名は1、ファイル内容は2、Dictionaryは3、クリップボード履歴は4、カレンダー予定は5です |
| `field` | `f32` | パネル上部にある検索欄の高さ（ポイント単位）。拡大率の基準に使います |

> [!TIP]
> シェーダーは表示中の全フレームでパネルの全ピクセルに対して動作するため、ループを短くしてください。サンプルや組み込みの[`flow.wgsl`](../../crates/dupin-shader/src/shaders/flow.wgsl)が作成の参考になります。

<details>
<summary>制限</summary>

- Dupinが次の名前を使うため、シェーダー内で再定義できません：`Backdrop`、`dupin_`で始まる名前、Runeのクリップ用関数`clip_alpha`、`ramp`、`sd_rounded`、`sd_continuous`、`unpack_clip_radii`、定数`CONTINUOUS_K`。
- 参照できるのは`b`だけです。独自の`override`やリソースのバインドは宣言できません。
- Metalで描画する場合にコンパイルまたは描画できないシェーダーは拒否します。たとえばローカル配列がGPUスタックを超える関数は使えません。
- ファイルの最大サイズは32 KBです。

</details>

## シェーダーの共有

[拡張機能の配布](./extension-distribution.md)と同様に、`package.json`の`dupin`キーに`shaders`を記述したGitリポジトリーをパッケージとして共有します。`keyword`のないパッケージはシェーダーだけを提供します。コードは実行しないため、`main.js`は必要ありません。

```json
{
	"name": "neon-shaders",
	"version": "1.0.0",
	"keywords": ["dupin-extension"],
	"dupin": {
		"title": "Neon",
		"shaders": {
			"grid": { "title": "Neon Grid", "file": "grid.wgsl" }
		}
	}
}
```

バージョンにタグを付け、`dupin ext search`の検索対象にするため`dupin-extension`トピックを追加します。誰でも`dupin ext install github:someone/neon-shaders`でインストールできます。**背景**に**Neon Grid**が表示され、選ぶと`backdrop = "ext:neon-shaders/grid"`に設定します。`keyword`のある拡張機能も、コードと一緒に同様の方法でシェーダーを提供できます。

| 項目 | 制限 |
| --- | --- |
| シェーダー | 最大16個。名前は小文字、数字、ハイフンを1～64文字 |
| `title` | 1～80文字 |
| `file` | パッケージ内の`.wgsl`ファイル。最大32 KB |
| `keyword`なし | コードだけが使うキー（`main`、`defaultSearch`、`emptyQuery`、`match`、`preferences`、`capabilities`、`provides`）は指定できません |

シェーダーにアクセス許可は不要です。`b`だけを読み、リソースをバインドしません。`dupin ext check <dir>`は背景と同じ方法でシェーダーをコンパイルし、最初のエラーについてファイル、行、列を表示します。インストール時はファイルの存在だけ確認します。キーの詳細は[拡張機能マニフェスト](./extension-manifest.md#shaders)を参照してください。

<details>
<summary>クレジット</summary>

AuroraとEmbersは[snedea/ghostty-themes](https://github.com/snedea/ghostty-themes)（MIT）、Snowは[an0sunshy/ghostty-shaders](https://github.com/an0sunshy/ghostty-shaders)（MIT）から移植し、MatrixはDupin独自です。移植したシェーダーのヘッダーにはMITライセンス表示を残しています。

</details>

テーマについては[外観](./appearance.md)、サンプルファイルは[`examples/shaders`](../../examples/shaders)を参照してください。
