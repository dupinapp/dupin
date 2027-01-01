# Rune の回避策

Rune はまだ開発中で、pull request を受け付けていません。そのため、Dupin では遭遇した問題を回避しています。`Cargo.toml` では Rune の `dev` リビジョンを固定しています（`dev` 自体は書き換えません）。Rune の workspace がパッチを当てる各クレートにも、同じリビジョンのパッチを適用しています。Renovate は毎週新しいリビジョンを提案し、その pull request で autofix.ci が `Cargo.lock` と `nix/cargo-vendor.nix` の Rune のハッシュを更新します（[Rune の更新](./development.ja.md#ルーンのアップデート)）。更新をマージする前に、以下の項目を再確認してください。Rune の workspace が新たにパッチするクレートがあれば、`[patch.crates-io]` に追加します。

- **`tiny-skia-path 0.11.4` が2つ必要です。** Rune はパッチ済みのコピーをパス依存として vendoring し、`resvg` は公開済みのものを使います。nixpkgs の `importCargoLock` では両方を vendor できないため、`nix/cargo-vendor.nix` は crane を使い、それぞれを別のディレクトリーに vendor します。
- **vendor したクレートに `Cargo.toml.orig` が残ります。** Rune の `vendor/` は公開クレート全体をコピーします。crane が Git クレートのファイル一覧を作るときに使う `cargo package --list` は、このファイル名を拒否するため、`nix/cargo-vendor.nix` でチェックアウトから削除します。
- **Rune は `naga` 30.0.1 にパッチを適用しています。** パッチを適用できるのは、すべての要件を満たすバージョンだけです。Rune がパッチを更新するまでは、Dupin の `naga` 要件も 30.0.1 に固定します。
- **macOS のショートカットと競合しても、ホットキーの登録が成功します。** Rune は `Conflict` が返った後でのみ Spotlight をショートカットの所有者として扱います。ショートカットが有効な間は Carbon が競合を報告しないため、Dupin は登録前に `shortcut_owner` を確認します。
- **`embedded-fonts` を無効にすると、文字描画に CoreText の代替フォントが使われます。** Rune はアプリが渡したフォントだけを文字の描画に使い、代替フォントの検索には、システムフォントに文字が含まれていても初回は約1秒かかります。Dupin は Rune に組み込みの Inter を含めず、代わりに San Francisco のファイル（`dupin_mac::font::system_ui_font`）と、Rune が読み取るファミリー名（`crates/dupin/src/main.rs` の `FAMILIES`）を渡します。
- **ヘッドレス描画では `fit_content_height` が反映されません。** `--snap` はウィンドウの初期サイズで描画するため、`scripts/render.nu` は先に `--tree` からパネルの高さを読み取ります。
- **ヘッドレス描画の時計は実際のプロバイダーより速く進みます。** 結果は Spotlight とファイルシステムからリアルタイムで取得するため、ヘッドレス描画では `--realtime` を指定します。これは `--help` には載っていますが、Rune の README にはありません。
- **配置を変えても、アニメーション中のフレームサイズは固定されません。** macOS では `fit_content_height` によるサイズ変更が、後続のフレームにわたってアニメーションします。その途中でウィンドウを配置（`AppHandle::place`）すると、Rune はドラッグと認識し、移動先も含めてアニメーションの経路を変えます。そのため、残りのサイズ変更では、新しい `ResizeAnchor` が保持する端が動きます。その時点でフレームを要求しても、古い移動先から始まります。Dupin からアニメーションの終了時点は分かりません。Rune が早めに配置を確定するのはウィンドウの描画を停止したときだけで、Dupin がそれを行えるのはパネルを隠すときです。そのため、パネルを表示している間は配置せず、次に開いたときに `show_now` の `place_panel` から新しい `position` を適用します。
