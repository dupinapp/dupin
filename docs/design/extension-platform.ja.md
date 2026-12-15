# Dupinの拡張機能プラットフォーム

<a id="problem-and-goals"></a>

## 課題と目標

従来Dupinには機能追加の方法が3つありました。ネイティブ機能はコマンドとproviderを登録し、信頼済みscript commandは外部プログラムを実行し、実験的Wasm runtimeはkeyword、制限付きdata protocol、少数のhost actionを提供しました。Wasmはguest用toolchainが必要でhost importもなく、ロールアウトstep 4で削除済みです。agentがテキストだけで作成、実行、調査、testできる小型の型付きpackageはありませんでした。

native launcherを小さく保ち、Raycast風の型付きview、hot reload、有用な診断を作者に提供します。入力処理を拡張機能の実行から切り離します。新規拡張機能はqueryとlistから始めます。組み込み機能は空設定でも一通り使え、上級者は拡張機能と組み合わせられます。view描画とシステムアクセス仲介はDupinが担います。[現在の拡張機能](../features/extensions.ja.md) · [Script commands](../features/scripts.ja.md) · [Raycast開発者向けドキュメント](https://developers.raycast.com/)

<a id="decision-summary"></a>

## 決定事項

- **guest runtimeはrquickjs経由のQuickJS-ngに統一。** packageはdupin keyをmanifestとするpackage.json、JavaScript ES module、任意のローカル素材を含むdirectory。既定entryはmain.js。loaderは相対importとhostのdupin moduleを解決します。名前、version、keyword、search(query)が最低限の構成です。
- **guestはQuickJSを-O3でbuildし、sandbox化された停止可能なhelper processでcompile・実行。** process内制限では全guestを封じ込められないため、Dupin実行ファイルをextension-host modeで起動します。helperは常駐しUnix socketでappと通信、既定拒否sandbox下で起動します。compile／callの期限超過はapp側watchdogが終了。App Sandbox entitlementはDupin.appまで制限するので使わず、起動時にsandbox_initで隔離しresource limitを下げます。heap上限だけでは物理memoryが超過するためwatchdogで制限。後続helperは未検証bytecodeをloadするので、packageごとにcompile専用helperを起動します。常駐helperは同一trust domainの検索とmain-search catalogueを一度に1 call実行し、終了しても進行中callだけが失敗。keyword用catalogueは専用helperでloadするため、遅い初回readがメイン検索の計算を止めません。broker要求には実行中packageの権限を使います。脆弱性が悪用されると同じhelperで後に実行する全packageが影響を受けるため、Dupinに封入されたbundled packageのみhelperを共有し、それ以外は各packageを分離。network／programを長く待つaction／eventも専用helper。中断可能性はengineでなくprocess境界が提供するため、-Ozの遅延との交換に利点はありません。wasmi削除でengine増加分を相殺します。
- **型消去で足りるTypeScriptはそのまま実行し、それ以外は作者側でbuild。** hostはsandbox内compile時に.tsの型を消去。npm依存または変換が必要なsyntaxは、作者自身のRolldownでdupin ext dev／build時にbundleします。各packageにdupin.d.tsを用意し、hostは型検査しません。
- **host contractを統一。** sourceがitemを作り、filterが照合・sort・変換し、kindがactionを提供。app／file検索などnative組み込み機能はRustでinterfaceを実装し、native API不要の組み込み機能はTypeScript拡張機能として同梱（[同梱拡張機能](#built-ins-as-bundled-extensions)）。command登録、navigation、描画、許可はDupin管理。Settingsにfeature switchとkeywordを表示し、[advanced]で再構成。
- **wasmiを削除。** Wasm実装にはrelease互換性の義務がありません。JavaScriptで同等になった後、例を移植しWasm loader、runtime、guest ABI、extension.tomlを削除（step 4）。有用なhost schema、制限、敵対fixtureは引き継ぎます。任意言語の自動化には信頼済みscript commandが残ります。
- **Gitのみで配布。** dupin ext installはtag／commitを取得しinstalled extension listに記録。GitHubのdupin-extension topicで検索し、registry／審査済みstoreは設けません。[パッケージングと配布](#packaging-and-distribution)参照。
- **macOSのみ。** Windowsは対象外。Linux移植は設計で考慮しますが計画は保留です。[Platform範囲](#platform-scope)参照。

3案はQuickJS-ngに収束しました。FableとOpusは同等機能でwasmiを削除し、Astraは計算guest向けに保持する案でしたが、所有者に互換性維持義務はありません。[採用実験](../../experiments/js-runtime/README.md)ではnative process内QuickJS-ngが両最適化levelで隔離基準に失敗。大きな文字列へのnative String.prototype.indexOfはinterrupt handlerを呼ばず10秒超動作しました。heap上限はQuickJS自身の割り当てだけを数え、16 MiB上限に対し実memoryは18.4 MiB。1 MiBのサイズ基準を満たす-Ozはwarm遅延が-O3の約2倍でした。process内の停止callはworkerを無期限に占有し、engine／bindingのmemory safety欠陥はDupin processとOS accessを侵害し得ます。helperならappが任意の命令位置で終了でき、sandboxがapp権限を遮断します。brokerはappに残りcapabilityを許可・検査します。[Runtime議論](https://github.com/dupinapp/dupin/issues/6) · [拡張機能方針](https://github.com/dupinapp/dupin/issues/96)

<a id="runtime-comparison"></a>

## Runtime比較

FableはApple M5 Max上でsize重視fat LTOを使ったstrip済み単独Rust binaryのsize差を測定。process内測定は400候補から50行を返すmoduleを2,000回実行。Astraの別FFI測定は同Mac modelで簡単な式のp95、subprocess測定はpipeでJSON 1行を交換。Opusは2 compiler profileの単独sizeと素のprocess起動を測りました。workloadとmemory指標は異なります。過去のwasmi値だけが署名済みDupin appの差です。採用実験の署名済app、ZIP、process内値は[実験](../../experiments/js-runtime/README.md)参照。

| 候補                                 | size                                                                                                                                | 初回／warm                                                                                                            | memory                                                         | authoring、隔離、保守                                                                                                                                                                                                                                                                                                                                                                     |
| ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| JavaScriptCore（system C API）       | macOSでengine約0 byte、Fable binding 688 B。                                                                                        | Fable 0.61／0.049 ms。JIT利用可能時は未署名。Astra簡易test p95 0.046／0.0030 ms、初回VM 3.68 ms。                     | 初回結果までpeak RSS +3.45 MiB。                               | 一般的なJS／Promise。module adapterとresource制御が必要。macOS更新はAppleが提供。LinuxはJavaScriptCoreGTK、Windowsは同等system frameworkが必要。[Apple](https://developer.apple.com/documentation/javascriptcore) · [JavaScriptCoreGTK](https://webkitgtk.org/reference/jsc-glib/stable/index.html)                                                                                       |
| **QuickJS-ng（native）**             | Fable +0.59 MiB、Opusはsize重視+0.59 MiB／速度重視+1.06 MiB、Astra dylib 1.09 MiB。                                                 | Fable 0.87／0.25 ms、25 KB moduleのsource初回起動2.12 ms。Astra p95 0.145／0.0029 ms、初回VM 3.92 ms。                | Fable稼働context 209 KB。Astra初回結果までpeak RSS +0.77 MiB。 | ECMAScript module／Promise、TSは作者側compile。heap／stack／interrupt制御とhost Promise bridge。移植可能だがC engine更新はDupin担当。[ECMAScript](https://quickjs-ng.github.io/quickjs/es_features/) · [Runtime制御](https://docs.rs/rquickjs/latest/rquickjs/struct.Runtime.html)                                                                                                        |
| deno_core経由のV8                    | 計画上+20〜40 MiB、Opus推定+25〜35 MB。                                                                                             | Opus推定初回5〜20／warm 0.05 ms。                                                                                     | Opus推定5〜20 MiB。                                            | 一般的なJSと成熟tooling。host API／I/O許可はDupinが用意。移植可能だがnative buildとJIT連携が大きくsize予算超過。[Deno Core](https://github.com/denoland/deno_core)                                                                                                                                                                                                                        |
| mlua経由Lua 5.4                      | Fable +0.30 MiB。                                                                                                                   | 0.36／0.12 ms。                                                                                                       | 約0.25 MiB。                                                   | 小型runtimeで最も近い代案。standard libraryを制限しallocator limit、instruction hook、coroutine bridgeを使う。別言語とtable-to-JSON契約が作者／agentに必要。[Lua](https://www.lua.org/about.html) · [mlua](https://docs.rs/mlua/latest/mlua/)                                                                                                                                             |
| mlua経由Luau                         | Fable +1.23 MiB。                                                                                                                   | 0.56／0.13 ms。                                                                                                       | 約0.7 MiB。                                                    | sandbox、interrupt、coroutine、gradual typing付きportable VM。size重視QuickJS-ngより大きく、別方言とtoolが必要。[Luau sandbox](https://luau.org/sandbox/)                                                                                                                                                                                                                                 |
| wasmi／Wasmtime                      | 過去のwasmiは署名済app +1,136,272 B／ZIP +396,414 B（現docsで約1.2 MiB）。Wasmtime単独host 7.27 MiB、wasmi 1.99 MiB。               | wasmi module load約1〜6.5 ms、warm 0.1〜1.2 ms。Wasmtime/Craneliftは766 KB電卓compile 373 ms、warm 0.017〜0.130 ms。  | 電卓2件のpeak physical footprint 22.1／40.6 MiB。              | 強いmemory隔離。wasmiはfuel／limitを持ち製品ABIにimportなし。guest toolchain／broker接続はauthor負担。Wasmtime componentはWIT toolと新host contractが必要。Hardened RuntimeのJIT要検証。[Wasm app size](../../experiments/wasm-app-size/results/2026-11-22-aarch64-darwin.json) · [電卓比較](../../experiments/wasm-calculator/results/2026-11-22-runtime-comparison-aarch64-darwin.json) |
| Wasm内JavaScript                     | Javyは静的guest ≥869 KB、共有動的engineで1〜16 KB。ComponentizeJSのSpiderMonkeyは約8 MB。Opusは共有QuickJS-ng約1 MiB＋wasmiと推定。 | 統合比較なし。Opusはengine初回compileに加えcold 2〜8 ms、warm 0.4〜1.5 ms。Fable推定約14／4 ms。                      | host割当を除くlive guest線形memoryをOpusは2〜6 MiBと推定。     | 馴染みのあるJSと強い隔離だがWasm buildが必要。共有engine import／Component Model hostは現ABIを変更。遅延値は電卓比率からの推定で直接測定要。[Javy](https://github.com/bytecodealliance/javy) · [ComponentizeJS](https://github.com/bytecodealliance/ComponentizeJS)                                                                                                                       |
| JSON経由Bun／Node／Python subprocess | user提供なら同梱interpreter 0 byte。                                                                                                | Astra初回reply p95 19.9／67.0／89.6 ms。resident IPC p95 0.071／0.042／0.049 ms。Fable初回reply 38.6／72.3／37.6 ms。 | Astra子process peak RSS中央値21.8／39.6／15.0 MiB。            | 一般的言語／ecosystem。別sandboxなしでは子processがnative user権限を持ち、runtime検出／監視／cleanupはplatformごとに異なる。信頼済みscript command向けに維持。                                                                                                                                                                                                                            |

<a id="typescript-strategy"></a>

## TypeScript方針

| 方法                           | 作業とコスト                                                                                                                                                                                                                                                                                                                                                                                                                         | 決定                                                                                                                                   |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------- |
| A. Rolldownによるauthor側build | dupin ext dev／buildはpackage内Rolldown（node_modules/.bin/rolldown、なければPATH上）で任意source map付き単一ES moduleを生成。dupin ext new --bundleはdevDependency pinと共通rolldown.config.tsを作成。設定はESM、platform neutral、code splittingなし、dupin external、Node builtin拒否hook。ひな形にdupin.d.tsを含み、TS作者はtsc --noEmitを実行可。純JS依存をbundleでき、DupinはRolldownをdownloadせずlauncherのTS tool費用なし。 | **所有者決定。** npm依存／変換構文にはesbuildやbun buildでなくRolldown（--bundle）。通常JSはbuild不要。[Rolldown](https://rolldown.rs) |
| B. oxcでhost側型消去           | 消去可能syntaxのみ。Fableはparser＋空白化骨格+0.43 MiB／完全変換+1.06 MiB。Opusはoxc変換+1.08 MiB、swc_ts_fast_strip +0.92 MiB。独自消去器には正確性／診断testが必要。                                                                                                                                                                                                                                                               | **Aと併せ決定。** 依存なしpackage向け。[Host側型消去](#host-side-erasure)。                                                            |

<a id="host-side-erasure"></a>

### Host側型消去

helperはoxc parser／AST（oxc_parser、oxc_ast、oxc_ast_visit、oxc_allocator、oxc_spanを0.157.0固定。正規表現featureなし）だけで.ts、.mts、.tsxをparseし、型だけのspanを同長の空白に置換、改行を保持します。QuickJSは元module名でcompileするため診断／stack frameはauthorの行列に対応しsource map不要。消去したstatement／class memberにはセミコロンを置き、次行が括弧、角括弧、templateで始まるas Tにも追加してstatement結合を防止。複数行arrow戻り値型は閉じ括弧を=>の隣、型parameterは開き括弧を<の隣へ移し、return、yield、asyncとarrowを同じ行に保ちます。

変換を要するsyntax（enum、declare const enum、値付きnamespace、parameter property、decorator、JSX、import =、export =）はfile、line、columnを示すtypescript-needs-buildで拒否。消去すると値前でreturnが終わり得る<T>value assertionもerasableSyntaxOnly同様に拒否します。oxc parserはnest上限なしで再帰するため括弧1,000階層超のmoduleは解析前にstack-limit。括弧なしの!!!…などでoverflowしないようsource size相当stackのthreadでparseします。消去はDupin process外。Dupinはfileを読むだけで、content hash／bytecode再利用はJSと同じくtextに対して動作。TypeScript fileはdupin.main指定時だけmodule扱いで、bundle package sourceはcompileしません。

2026-11-24、Blacksmith macOS arm64 runnerでrelease profile（opt-level z、fat LTO、strip、QuickJS -O3）を測定。

| 測定                                  |                        値 |
| ------------------------------------- | ------------------------: |
| 型消去前release dupin binary          |          17,202,672 bytes |
| 型消去後release dupin binary          |          17,485,296 bytes |
| 増加                                  | 282,624 bytes（0.27 MiB） |
| 2,000行・86 KB module消去（p50／p95） |             1.34／1.46 ms |

増加は所有者許容の約1 MiB以内で、Fableのparser／空白化骨格の見積もり0.43 MiBも下回ります。

<a id="architecture"></a>

## Architecture

source、filter、kindの用語はShougo Matsushita氏の[unite.vim](https://github.com/Shougo/unite.vim)、[denite.nvim](https://github.com/Shougo/denite.nvim)、[ddu.vim](https://github.com/Shougo/ddu.vim)に倣います。finderはsource、filter（matcher／sorter／converter）、action付きkindのpipelineで、ユーザーが組み替えます。

| 概念              | Dupinでの配置                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Source            | 現行Providerを共通interfaceで包みます。items() sourceは初回使用、無効化、期限切れ時にcatalogue更新し、Rustが入力ごとにcache候補をfilter。search(query) sourceは電卓／OS indexのようにqueryごとの照合を担います。native providerはplatform APIを維持。native sourceはfeature登録に名前、応答command、初期matcherを登録。apps／folderは自分の候補を照合し、files／files.contents（Spotlight）／recentはmatcherなし。                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Filter            | sourceごとにmatcher、sorter、表示converter。native fuzzy scorer／使用履歴を再利用しguest stageは上限付きbatchのみ。matcherはrow ID／highlightを選び、sorterは既存IDを並べ替え、converterは表示fieldを編集。ID、payload、action権限はhost保持。truncate前に非対応matcher上書きを拒否。native matcherはfilter::Matcherを実装し名前登録。builtin.fuzzyはqueryで始まるtext／wordを使用履歴加点より上にrank、builtin.prefixはqueryで始まる語を探します。sorterは使用履歴で再rankするsource順builtin.relevanceと、scoreを外して使用履歴にも順序を保たせるtitle順builtin.title。matcher未登録sourceへのadvanced指定は無効。provides.filtersのpackage matcher／sorter（filters[name]）は<package>/<name>としてnative stage上にcomposeし、native側が実行できないときだけ呼びます。最大1,000件、title各512 bytesのbatchを受け、matcherはqueryも受け取って250 ms／512 KiB内にbatch indexで回答。host service不可。候補がbatch超過ならtruncate一覧への上書きを許さず既存matcherを維持。converterは未使用のため未実装。 |
| Kind              | 型付きpayloadとactionを登録。text／URL／file kindでprovider個別のaction listを共通化。hostは現row、install、pageに照らしてactionを解決し、file actionはhost検証済resource参照を使います。native kindはtext、url、file、app。sourceが型付きsubjectをrowに付け、kindがaction、Enter／⌘Enter、Send to…を提供。advanced.kinds.<kind>.actionsでscript command（実行時にrow valueを唯一引数として渡す）またはvalueをpercent-encodeするHTTP(S) URL templateを追加。Appはfile action（Open with…、Rename…、Move to Trash等）がないため独立kind。extension rowのtext／urlはappのtext／URL kindで解決し、先頭copy／openに設定済actionを適用。実行はユーザーのみでguestには見えない。extension fileはguestが選んだ未検証pathなので表示参照に限り、file／app actionなし。provides.kinds.<kind>で宣言するpackage actionはDupin自身のsourceが見つけたrowだけに現れ、宣言fieldだけ受け取ります。移植対象のnative kind actionと事前条件は[こちら](./native-kind-actions.ja.md)を参照。                                     |
| Host UI／commands | feature既定値とadvanced上書きを既存command registryにcompile。Sessionが結果統合、表示上限、focus、戻る際の選択復元、古いgeneration破棄を担います。Runeは組み込み機能とextensionに同じ上限付きview modelを描画。                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |

features::MANIFESTはconfigure、prepare、start、reloadを管理。registrationはprovider、対応composition、既定route、既存permission使用記録を提供します。native機能は段階移行しcommand ID、keyword、使用履歴、固定Web結果、fallback順、空query routeを維持。guest adapterはtop-level search／itemsを自動登録。advanced extensionはdupin keyのprovidesとsources／filters／kinds map exportで寄与を宣言し、Dupinは名前にinstall package IDを付与。[ddu.vim構造](https://raw.githubusercontent.com/Shougo/ddu.vim/main/doc/ddu.txt) · [Feature manifest](../../crates/dupin/src/features/mod.rs) · [Dupin構造](../architecture.ja.md)

command registryは唯一のkeyword一覧です。keywordは組み込み／package command、bundled Web Search packageのWeb検索、または[aliases]が示すapp／fileへ届きます。registryがrouting、競合、main検索queryがkeywordまたは先頭部分かを示すrowを決め、Sessionはproviderを呼ばずそれを追加します。[Keywords](../features/keywords.ja.md)

既定config.tomlは空でも構いません。[advanced]なしではfeature manifestが全体を構成し既存Settings switchが機能参加を決定。files routeはnative file actionを維持し、main searchはbuilt-in app matcherを使う例です。上級者は他の既定を変えずstatic bookmark list、app prefix matcher、actionを追加できます。

```toml
[advanced.commands.default]
append_sources = ["files"]

[advanced.sources.apps]
matcher = "builtin.prefix"

[[advanced.kinds.file.actions]]
title = "Open in Zed"
script = "open-in-zed"
```

設定scriptはユーザーinstall済commandに解決し、実行時に選択fileを受け取ります。不正参照、keyword競合、payload不整合時は前の有効compositionを維持。[advanced]もconfig.toml全体と検証され、不明key／source／matcher／sorter、source非対応stage、不正actionは箇所を報告してfileを無効にし、reload後も前設定を維持。append_sourcesはnative source用です。extension catalogueはmanifestが求めた場合のみmain searchへ加わるため、未宣言routeは追加できません。[Advanced composition](../features/advanced.ja.md)

一般queryを受けるextensionには別同意が必要。他producer結果をfilter／操作するextensionへ明示承認fieldだけ渡します。private payload／file handleはhost保持。guest filterに外部副作用や永続stateなし。brokerがscope強制。queryはmatcher構成箇所の入力文字列、rows:<kind>はfilter／kind actionへ渡す種類別row field（titleとtext、url、name、pathのいずれか）。packageが見られるproducerはDupin自身のsourceのみ。他packageのrowは別packageへ渡りません。filterには対象kindのtitleを含むrows、matcherにはqueryも必要。各batch前にquery triggerで確認し、回答も利用前に検証します。kind actionのfieldはuserが選択したactionとして確認。拒否時はsource独自stageを使うかactionを実行せず理由を表示し、requestはSettings → Extensionsに残します。

<a id="built-ins-as-bundled-extensions"></a>

## 同梱拡張機能としての組み込み機能

native APIを必要としない組み込み機能は、repositoryのextensions/<name>/に置くbundled extensionにできます。TypeScriptはhostが型消去後に実行し、JavaScriptは// @ts-checkを使います。どちらもsdk/dupin.d.tsに基づき、CIでtsc --noEmit検査します。Nix packageは各folderをDupin.app/Contents/Resources/extensionsへ読み取り専用でコピーし、code signature内に含めます。scripts/package-app.nuはそのコピーを署名します。source treeからのbuildはextensions/を直接読みます。crates/dupin/build.rsは各package folderのcontent hashをbinaryへ埋め込み、登録されていない／内容が一致しないfolderは無効にします。bundled packageへの信頼はfolderの配置先でなくbinaryに基づきます。実行hostとlimitは他のextensionと同じです。

| 判断     | 規則                                                                                                                                                                                                                                                                                                                                                                                                                     |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 発見     | bundled packageは常にscanします。有効なextensions folderに同じnameのpackageがあれば置き換わり、削除するとbundled版が復帰。bundled packageを先に登録しfolder packageはscan完了後に読むため、ユーザーpackageが一時的にもbundled keywordを奪いません。dupin ext installはbundled name／keywordを拒否。                                                                                                                      |
| Identity | revisionはmanifest byteとguest codeのhash。brokerはbundled packageをbundled:<name>として認識し、revisionごとにbundled機構で登録します。そのrevisionの間は既定有効で宣言capabilityを事前許可。配布時と同じrevisionのcopyは同package。変更copyは通常名の別revisionとなるthird-partyであり、folder package同様、事前許可もbundled grant／consent／switchも引き継ぎません。                                                  |
| 編集     | dupin ext eject <name>はbundled packageを書き込み可能な状態でextensions folderへcopy。Settings → Extensionsは未変更／変更済みcopyを表示。                                                                                                                                                                                                                                                                                |
| Switch   | Settings → Extensionsにbundled／user packageごとのswitchを表示し、brokerが暗号化storageのextension-grants namespaceに保存。bundledはbrokerで有効な間、folder packageはfolderが有効で個別switchがoffでない間に実行。bundled grantはmacOS accessを意味しません。初期無効のbundled packageを有効にすると、代替元feature switch同様に必要なOS許可を要求します（[権限の方針](https://github.com/dupinapp/dupin/issues/12)）。 |

native feature移植後も既存feature switchとcommand IDを維持し、各移植がswitchをpackage enableに対応させます。core対象外と所有者が決定したbuilt-inはbundling条件を満たせば任意bundled extension、満たさなければexample extensionとします。任意bundled extensionは専用feature switchを持たず、初期無効でSettings → Extensionsの個別switchを待ち、package全体が機能です。[議論](https://github.com/dupinapp/dupin/issues/218)

| 組み込み機能                                 | 実装                            | 理由                                                                                                                                                                                                                                                                                                                                                                                                                       |
| -------------------------------------------- | ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| App／file検索                                | native source／kind             | LaunchServices、Spotlightなどのplatform indexを毎key照合し、default routeを担います。                                                                                                                                                                                                                                                                                                                                      |
| Recent items／folder閲覧                     | native source                   | Recent itemsはDupin自身の使用履歴で空query routeを所有。folder閲覧はhost検証済file rowとしてfilesystemを列挙し、guestならfolderごとに選択するfiles scopeが必要です。                                                                                                                                                                                                                                                       |
| File action／Send to…                        | native kind                     | file、app、text、url kindの共通action listです。packageもadvanced kind actionとして追加できます。bundled移行対象と前提条件は[native kind actionの説明](./native-kind-actions.ja.md)を参照。                                                                                                                                                                                                                                |
| Script command                               | native host機構                 | package用exec／@script brokerがユーザー自身の権限でscriptを実行し、host runnerがそれを起動します。                                                                                                                                                                                                                                                                                                                         |
| 選択文字検索、hotkey、Settings検索、snapshot | native host機構                 | Accessibilityで選択文字をqueryへ読むhotkey、global shortcut、Settings pane、保存結果などDupin自身を動かす機能です。packageが回答するrow sourceではありません。                                                                                                                                                                                                                                                             |
| System command                               | native                          | Macのsleep、display sleep、lock、appearance変更、restart／shutdown／logout／Trash空にするApple Event等のnative操作です。broker service化してもpackageには8つの名前しか見えず、hostから処理を移さず不要なrestart／logout capabilityを追加します。                                                                                                                                                                           |
| Calculator                                   | 既存設定配下のbundled extension | 式評価はcalculator service（fendと欧州中央銀行rate）。guestはbackground実行できませんがDupinは従来どおりrateを更新。計算判定と表示にnative API不要。main searchへ応答するためquery scope下で数字を含むinputだけ受け取り、配布copyはqueryを事前保持、変更copyにはgrantが必要です。                                                                                                                                          |
| Maps                                         | bundled Web searchの一部        | Apple Mapsは既定Web検索mapsであり、他のnative機能は不要。                                                                                                                                                                                                                                                                                                                                                                  |
| Calendar検索                                 | 既存設定配下のbundled extension | calendar serviceでeventを読み、整形／分類にnative APIは不要。                                                                                                                                                                                                                                                                                                                                                              |
| Clipboard history                            | 既存設定配下のbundled extension | clipboard serviceでcopyを監視し、保持期間設定に基づいて画像もpackage独自暗号化storageへ保存。Dupinがcatalogueをnative照合し、guestに渡さず保存imageからthumbnailを描画。                                                                                                                                                                                                                                                   |
| Dictionary                                   | 既存設定配下のbundled extension | dictionary serviceで検索しentry整形にnative API不要。                                                                                                                                                                                                                                                                                                                                                                      |
| Snippets                                     | 既存設定配下のbundled extension | Dupinはconfig.tomlとhost snippets namespace（[同期設計](./sync.ja.md#snippets)、現時点ではlocal）のsnippetをsource付きpreferencesとして配布copyへ渡します。両者が同keywordを持つ場合はconfig.tomlを優先。items()で列挙し、activation必須snippets: ["write"] scope経由formから保存分を追加／編集／削除。copy／paste時はDupinがtemplate placeholderを展開。Settings → Snippetsも編集可能。config.tomlはread-only宣言source。 |
| Web search                                   | 有効状態のbundled extension     | config.tomlのweb_searches／web_fallbacksをpackageに渡し、aliasを持つWeb search itemとして列挙。Dupinがalias照合とURL補完をnative処理するので入力はguestを待ちません。                                                                                                                                                                                                                                                      |
| Emoji & Symbols                              | 有効状態のbundled extension     | static catalogueで置き換えるnative機能はありません。                                                                                                                                                                                                                                                                                                                                                                       |
| Dupin                                        | 有効状態のbundled extension     | Dupinのdocs、issue、sourceへのlinkを提供し、置き換えるnative機能はありません。                                                                                                                                                                                                                                                                                                                                             |
| Running Apps                                 | 任意bundled、初期無効           | appのhide／quitは検索でなくactionで、Accessibility／Automation不要。apps serviceがNSWorkspaceで通常appを列挙し、NSRunningApplicationでhide／quitします。controlにはactivationが必要。Hide、Quit、Force Quit…は実行中app rowのdefault kind actionとなり、quit keywordは実行中appを列挙。coreにはdefault kind actionとaction panel表示時の実行可否確認だけを残します。                                                       |
| Contacts                                     | 任意bundled、初期無効           | contacts serviceがmacOS Contacts許可の下Contacts.frameworkから統合cardを列挙しmailto／tel／facetime／addressbook linkを作成。Dupinにnative contacts検索はありません。個人情報を読むため初期無効。linkはreadを返したviewからのみ開くためcatalogue rowはviewへpushします。                                                                                                                                                   |
| Window management                            | example extension               | 以前は任意bundledでしたがbundling ruleにより移動。commandはactionでframeはguestが計算し、focused windowのread／moveだけをcoreのwindows serviceで提供。arrange scopeはactivation必須。scopeはinstallでもuser許可なのでbundlingによる利点がありません。                                                                                                                                                                      |
| Repositories／Processes／Ports               | example extension               | 以前は任意bundled。表示を続けて使うlistで、ghq／Git／ps／lsofのexec profileやRepositoriesのpath-bound files scopeが必要なため、bundleでもほとんど事前grantできません。Processes／Ports間のenter effectはbundled packageだけが他package commandを指定できるため、example版から削除。                                                                                                                                        |

SSH hostを対象に検索するRemote extensionは短期間optional bundledでしたが再度除外され、[#385](https://github.com/dupinapp/dupin/issues/385)で追跡しています。

packageをbundledにするには次の3条件をすべて満たす必要があります。

1. Alfred／Raycastから移行する人が、初期設定でも使えると期待する。
2. 一度の操作で終わる。hotkey、数文字、Enterで終了し、見続けるlistではない。
3. built-in setting、main search／kind actionとの統合、事前許可capabilityなど、installでは得られない価値をbundlingが提供する。

3つ目を機械的に判定する方法として、execまたはpath-bound files scopeに価値が依存するpackageは、どちらも個別許可が必要でbundlingの利点がないため同梱しません。cargo test -p dupin no_bundled_package_declares_exec_or_filesで全bundled packageを検査します。条件を満たさないpackageはexamples/extensions/に置き、cargo test -p dupin every_example_with_fixtures_passes_themでfixtureを再生してSDK変更の破損を防ぎます。以前bundled時に有効化していたユーザーの設定はbundled:<name>に残りますが対応packageがなくbrokerは読み込みません。Home Manager moduleもbundling対象外nameを拒否します。ps／lsofでcoding agentを列挙したCoding Agents（agent）も同じ方法で除外し、exampleにはしません。

入力に応答するnative featureを移植する場合、置き換え後のlatencyをnative同等に保ちます。native削除前にLatency workflowが最後のcommitで計測した値をscripts/latency/native-baseline.jsonへ記録。bundled extensionのp95がbaselineよりmax（10%、0.5 ms）以上悪化するとworkflow失敗します。全key入力でmain searchに応答する移植はCalculatorのみで、式／単位変換を入力するscenarioと、数字なしでguest callをしないnative searchをcontrolにします。

## 拡張機能の例

### Queryからlistを返す

package.json

```json
{
	"name": "word-count",
	"version": "0.1.0",
	"dupin": { "title": "Word Count", "keyword": "wc" }
}
```

main.js

```js
export function search(query) {
	const input = query.trim();
	if (!input) return [];
	const count = input.split(/\s+/u).length;
	const title = String(count) + ' words';
	const text = String(count);
	return [{ title, text }];
}
```

wc two wordsと入力すると2 wordsを表示し、Enterで2をcopy。上記2 fileが拡張機能全体です。

### List source

同形式manifestでname=bookmarks、title=Bookmarks、keyword=bmとし、entryをitems()に置き換えます。Dupinはidごとにrowをcacheし、URL actionとnative matchingを提供。

```js
export function items() {
	return [
		{ id: 'dupin', title: 'Dupin', url: 'https://github.com/dupinapp/dupin' },
		{ id: 'rune', title: 'Rune', url: 'https://github.com/x-ryoppippi/rune' },
	];
}
```

### Capability付きpush view

bookmarksのdupin keyにcapabilitiesを追加し、handlerをentryに加えます。Dupin rowにRepository statusのpush actionを追加するとhost描画Detail pageが開きます。HTTP accessは宣言origin／methodだけです。

```json
"capabilities": {
	"http": [{ "origin": "https://api.github.com", "methods": ["GET"] }]
}
```

```js
import { http } from 'dupin';
export const views = {
	async repository() {
		const response = await http.fetch('https://api.github.com/repos/dupinapp/dupin');
		if (!response.ok) throw new Error('GitHub returned ' + response.status);
		const repo = await response.json();
		return {
			type: 'detail',
			title: 'Dupin',
			markdown: repo.archived ? '**Archived**' : 'Active repository',
		};
	},
};
```

offline fixtureでactionを実行し、archived falseの合成200 responseを返せます。期待viewはActive repository。同fixtureでGitHubへ接続せず拒否／取消も確認できます。

## APIとUI component

| API                            | 契約                                                                                                                                                                                                                                                                                                                                                               |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| search(query, ctx)／items(ctx) | 同期／async item arrayまたは任意sectionと空状態text付きListを返します。itemはtitle、任意安定ID、subtitle、icon、keywords、kind dataを持ち、hostがschemaと出力上限を適用。既定ではquery結果の相対順を保持。                                                                                                                                                         |
| views[name](ctx)               | List／Detail／Formを返す。ctxにread-only preferences、現在pageのquery、上限付きJSON state。新規呼び出しでmodule globalは一時的。                                                                                                                                                                                                                                   |
| actions[name](data, ctx)       | form submitを含む明示起動時に実行し、push／pop／refresh／state置換／toast／field error等の上限付きeffectを返します。handlerとdataはactive pageに解決。Copy／Paste／Open URL／Pushはdataとして直接宣言可能。Pasteにはgrant済clipboard:pasteとAccessibilityが必要で、条件を満たさない場合はcopy。                                                                    |
| Preference／state              | manifest preferenceは既定値付きcheckbox、select、number。built-in Settings rowがpackage値を渡す。text fieldは予定。必須値不足はSettingsへ誘導。Sessionがpage別stateを所有し現generationだけcommit。保存presentationは非操作。page再開時にpackage identity、state互換性、grantを再検証。永続dataはstorage capability。secret preferenceは機能が必要とするまで延期。 |

初期component setは小さく、全て出荷済み（rollout step 7）。push action／effectはviews[name]を開き、page titleはaction／effect由来。Sessionのnavigation stackは最大8 page、1 pageあたりJSON 16 KiBを保持します。effectは選択元pageがまだ表示中の場合のみ適用し、画面移動後に終わった処理や同じpageの競合を解決します。push／pop／refresh／replaceStateにはtoastを付けられます。action ctxにpage query／stateが入るのは自packageのpageだけで、main検索入力は見えません。2値answer rowはsearch／view itemのtitle横のanswerで、native照合catalogueにはありません。viewは検索と同じくquery trigger下のresident helperで実行します。dupin ext test／renderはpage／form／effectを再生し、renderは製品panelを使います。

| Component    | 対応範囲                                                                                                                                      |
| ------------ | --------------------------------------------------------------------------------------------------------------------------------------------- |
| List         | label付きsection、title／subtitle、built-in icon、最大3つのtext／tag／freshness／state accessory、2値answer row、任意の選択item Detail pane。 |
| Detail       | title、label付きmetadata、見出し、段落、強調、list、inline／fenced code、HTTP(S) linkを含む上限付きMarkdown。link起動はDupinが処理。          |
| Form         | text、複数行text、checkbox、single select。draft、Tab順、必須検証、submit／cancelはDupin管理。guest validationはsubmit時。                    |
| Action panel | 主／副action、itemごと最大8 guest action。Enterは主action。右／⌘Kで開き破壊的操作はDupinが確認。                                              |
| Status       | 空状態text、host loading／error、アクセス復帰、action後一時toast、panelを閉じる短いHUD。                                                      |

Grid、chart、独自style、JSX／React、webview、HTML、remote mediaは描画／network面を増やします。background実行、menu bar item、任意key binding、guest focus制御は別lifecycle／操作policyが必要なので延期。新componentにはkeyboard操作と決定論的renderer fixtureが必要です。[Viewとstateの議論](https://github.com/dupinapp/dupin/issues/7)

## Capabilitiesと同意

brokerはhttp、exec（@script対象含む）、files、storage、clipboard（read／write／watch／paste）、dictionary、calculator、snippets（write、ユーザー保存snippet、activation必須）、calendar、contacts（read）、windows、context（frontmost／document）、apps（read／control、activation必須）、bluetooth（ペア済みdeviceのread／connect、activation必須）を提供。[Capability broker](../capability-broker.ja.md)にscope詳細。manifestは上限scopeを宣言し、Dupin管理storeがinstall／承認revision単位にgrantを保持。manifest／config reloadだけでgrantは増えません。brokerはdispatch時／結果返却前に有効状態とscopeを検査。query handlerは許可済み上限付きreadが可能。変更や信頼済native tool実行にはhost検証済みuser activationが必要。user向けerror、cancel、出力上限もbroker管理。

| Capability | scope／強制方法                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| exec       | 名前付きprofileはユーザー選択実行fileかprogram指定絶対pathを引数template／作業directoryに束縛。型付きinput検証、shellを介さないargv、最小environment。sshAgent宣言profileはSSH_AUTH_SOCKを渡しguestにkeyを見せずsshからユーザーagentを使用。script-runner process cleanupを再利用。@script:<name>は特定install済みscript commandを信頼済runnerで起動。出力をguestへ返すには明示許可。どちらもnative user権限で動き資格情報／hookを使い得るため同意時にcommandと影響を表示。background宣言なしはactivationからのみ実行。宣言時はscope拡大を同意に明示。command timeoutはcall deadlineより先に終了。 |
| http       | 明示HTTPS origin／methodのみ。redirect／解決先を検査しprivate addressを既定遮断。時間・response size制限。ambient cookie／認証なし。                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| files      | ユーザー選択file／directory scope、またはmanifest path（絶対path／~/以下）指定scope。後者は同意画面に示し許可時に束縛。未決定scopeのpathが存在しなければpromptせずnot-found。まずread／list。files.rootは許可root内のpathを返す。symlink／競合も含め許可root内を検証。writeは必要時に別途追加。                                                                                                                                                                                                                                                                                                    |

通常HTTP(S) Open／Copy actionは既存host検証と明示選択を使います。OS連携（clipboard、dictionary、calendar、reminders、contacts、windows、bluetooth）、calculator、snippets、storageは[Extensions](../features/extensions.ja.md)参照。将来のoutbound mcpはuser設定serverの特定toolを承認済server identity／schemaに束縛し、各callにactivation、input検証、output／期間上限を課します。credential／transportはhost管理。main-search input／他producer fieldの公開には別scope consentが必要。

1. **有効化。** 新installは無効。意図的に有効化すると要求scopeを示して個別許可。選択scopeに必要な未確定macOS accessはDupin.appが要求。Settings外での初回意図的使用でも要求可能。起動、Settings表示、reload、background検索、fixtureは状態を調べるだけです。
2. **説明。** features::permission_uses()と検証済みextension宣言からSettings → Permissionsを生成。OS許可を各1回表示し利用者／grantを列挙。Request Accessはfeature無効でもmacOSへ要求可能ですが、それだけではextension authorityになりません。拒否後はOpen System Settingsを案内し、focus復帰／prompt完了時に再読込。
3. **取消。** grantはinstall packageと承認revision単位。無効化／取消を即時適用し可能なら作業cancel、pending completion破棄、派生cache／action無効化。再許可しても古いcompletionは復帰しません。完了済み外部処理は残る場合があります。既存policy invalidationをbroker内で再利用。install ID／revisionはauthor APIに公開しません。[Permission policy](../features/permissions.ja.md) · [Capability broker](../capability-broker.ja.md) · [所有者決定](https://github.com/dupinapp/dupin/issues/12)

## Agent workflowとpackage化

| interface                  | 内容                                                                                                                                                           |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| dupin ext new <dir>        | manifest、JS／TS entry、dupin.d.ts、fixtureを生成。                                                                                                            |
| dupin ext dev／build <dir> | JS検証またはauthor-side TS build。devはsource変更を監視し有効な置換版を開発catalogueへatomic反映。失敗時は前revision維持。buildはinstall可能directoryを出力。  |
| dupin ext check／run <dir> | 実行可能manifest／moduleを検査または起動し、検証済みview dataを出力。JSON診断はcode、file／field、可能ならsource位置と修正hintを含み失敗はnonzero終了。        |
| dupin ext test／render     | 入力、action、合成broker replyを再生。clock、random seed、locale、font、寸法、themeを固定しcanonical JSON比較後、固定platformの製品rendererでPNG出力。         |
| dupin mcp                  | 選択workspaceのbuild済packageへext_check／run／test／renderをoffline fixture runner経由で提供。build hook、live grant、OS promptなし。outbound mcpは将来候補。 |

[パッケージングと配布](#packaging-and-distribution)参照。[CLI](../../crates/dupin/src/cli.rs) · [MCP方針](https://github.com/dupinapp/dupin/issues/34)

<a id="packaging-and-distribution"></a>

## パッケージングと配布

manifestはpackage.jsonのdupin keyです。静的JSONなのでDupinはguest codeを実行せず要求capability、keyword、entryを読みます。作者は既存JS toolingのfileを使えます。別manifestやcode生成manifestは不要です。npm依存は自由に使えますがbuild時にbundleします。install entryは自己完結した単一ES module。fs／netなどguestにないNode builtinを必要とする依存があるとbuild失敗。

| Source | 例                                                     | 動作                                           |
| ------ | ------------------------------------------------------ | ---------------------------------------------- |
| Git    | dupin ext install github:user/repo@v1 または @<commit> | tag／commitを取得し解決commit SHAを記録。      |
| Local  | dupin ext install ./word-count／dupin ext dev ./…      | 開発／非公開extension用にdirectoryを直接読込。 |

- **build済JSをcommit。** 通常JSと型消去可能TSはbuild不要。bundle packageはbuild済entryをcommitし、dupin ext new --bundle scaffoldのGitHub Actionsはpush時に再build／commit。install時にpackage manager、install script、buildを実行しません。entryなしは診断。
- **固定。** 暗号化storageのinstalled listはsource、解決commit SHA、content hash、要求scopeを記録し、grantはbrokerが保持。内容更新はdupin ext updateのみで最新tagへ、tagなしならdefault branchへ移動。scope追加は再許可、削除scopeは取消。
- **Nix。** Home ManagerはfetchFromGitHubでpackage／grantを宣言。read-only baseとし、local grant選択は暗号化storage上に重ねます。read-only config.tomlへSettings編集を重ねるのと同様。
- **検索。** GitHub APIでdupin-extension topicのrepositoryを一覧表示。審査済store、host index、publish accountなし。default branchのpackage.jsonから要求capabilityを表示します。brokerが審査の代わりに保護。未審査と明記し文言は未信頼の上限付きplain text。一覧表示でinstallしません。

npm公開、curated index repo、審査済storeは必要性が実利用で示されるまで対象外。

<a id="performance-budget-and-gates"></a>

## Performance予算／gate

既存provider workerとgeneration検査を利用。初回guest利用時にappがextension hostを起動し常駐させます。QuickJS parser／bytecode emitterはsourceから到達でき、parse中interruptなしのためappはguest JSをparse／compile／実行しません。revision読み込み時はappがmanifest／sourceを読み、size制限後compile専用helperへ送ります。helperはcall同様のdeadline、limit、watchdog下で全moduleをcompileしbytecode／診断を返します。appはpackage revision／content hashをkeyにopaque bytecodeをcacheし解釈せずqueryと共に返す。bytecodeは未検証なのでhelperだけがloadし、packageは提供不可。helperはcompile／callごとにambient file／process／network APIなしの新QuickJS runtime／contextを使いOS sandboxでも拒否。検証済static resultはhost view formatでcache。

初期上限はcallごとheap 16 MiB、stack 512 KiB、app全体の同時guest call 4。request／result／job queueも上限付き。compile、module load、実行、Promise job、result encodeに単調deadline。外側上限は既存検索deadlineの2秒から始めactive execution budgetはprototypeで調整。通常超過はQuickJS interruptで停止。外側期限超過のcompile／callはapp watchdogがhelperをkillして失敗させ、次回guest利用でhelper再起動。broker operationは非同期。superseded jobを集約しpending operationをcancel、古いrevisionのlate resultも破棄。guest負荷はnative providerと独立して抑えます。

| 指標            | 初期基準                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 入力／local検索 | input dispatch p95 ≤1 ms、guest処理待ちなし。helper往復、host検証、filter込みwarm pipeline p95 ≤5 ms／p99 ≤10 ms。static listはkeyごとguest callなし。keypress-to-frameを別計測しnative baselineと比較。                                                                                                                                                                                                                                                                         |
| Helper往復      | resident helperの空guest callはrequestから検証済replyまでp95 ≤1 ms。warm pipeline独立stageとして報告。                                                                                                                                                                                                                                                                                                                                                                           |
| Cold／I/O       | helper起動、sandbox設定、helper内compile込み初回local result p95 ≤20 ms。broker latency別測定。I/O停止中も入力／native resultが進むことを確認。                                                                                                                                                                                                                                                                                                                                  |
| Size／memory    | gateではなく参考値。engine、adapter、helper modeで署名済app約1 MiB増を許容。wasmi同梱時QuickJS -O3は署名済app +1,057,328 B、step 4のwasmi削除で633,584 B減。拡大変更は署名済app／ZIP差分を報告。idle contextなし。helper idle／peak実memory、cache eviction、生成／破棄反復を測定。                                                                                                                                                                                              |
| 隔離            | busy loop、高負荷native-backed JS、allocation急増、Promise storm、過大値が上限内に終わると証明。実験fixtureとcompile用大／深source fixtureをhelper上で実行し、app processがQuickJS runtimeを作らないことをtest／配布appで確認。interrupt不能なnative-string-searchは外側上限でkillしhelper再起動、次queryはcold基準内、app footprint不変。sandboxのfile／network／process拒否、cancel、deny、stale action、実行中revokeも確認。第三者packageはstep 3で構築した制御下でのみ実行。 |

experiments/wasm-app-sizeを参考に固定実験を追加。同host、toolchain、設定の署名済release buildを比較し、word counter、現実的mock broker flow、大規模cache listを再生。warm call 1,000件以上、新規process cold call、extensionなし／64 installのidleを測定します。p50／p95／p99、dispatch、queue、execution、validation、render、peak footprint、bundle bytesを報告。scaffold、declaration、diagnosticのみのclean-checkout agent作業も含めます。[測定前例](../../experiments/wasm-app-size/README.md)

<a id="platform-scope"></a>

## Platform範囲

Dupin対象はmacOS。Windows対象外、Linux移植保留。guest contract、helper mode、socket protocol、fixture、limitからmacOS依存を除きますが今は計画なし。sandboxはmacOS sandbox_init専用。他platformではsandbox-unavailableとしてcompile／実行を拒否し、移植にはextension実行前のhelper隔離が必要。実行file解決、file handle、process cleanup、clipboard、許可はplatform adapterに置き、macOSのTCCにはDupin.appを使います。[Linux PR #166](https://github.com/dupinapp/dupin/pull/166)

<a id="sync"></a>

## Sync

所有者のMac間同期はdupin-storage namespaceのhost service。ユーザー指定同期folderを使いDupin serverなしでend-to-end暗号化。Snippets／Clipboard historyなど組み込み機能はnamespaceにsync modeを宣言。extension storage namespaceは各Macでgrantするstorage.sync scopeが必要。extension listはextensions namespaceで同期しgrantはMacごとに再同意。[同期設計](./sync.ja.md)

<a id="rollout"></a>

## Rollout

1. experiments/js-runtimeでnative QuickJS-ng測定。完了。process内実行が隔離不合格となりguestをhelperへ移行。
2. 既存row／push動作、JS scaffold、directory-based check／runを備えたkeyword付きsearch(query)を提供。敵対fixtureとword-count移植を追加しcopy、URL open、push list／detail、navigation、diagnosticの互換性を確認。完了。push list／detailは唯一のguestだったWasm削除時にstep 7へ移動。
3. guest compile／実行をwatchdog付きsandbox helperへ移し、appはopaque cache bytecodeのみ保持。QuickJS -O3。compile fixture、helper往復、kill／再起動込みで隔離fixture／latency gate再実行。完了。Blacksmith M4でhelper起動＋400候補package compile p95 12.0 ms、warm 50-row query p95 1.8 ms。macOSはNix build sandbox内sandbox_initを拒否するためCI helper testはsandbox外。
4. 残るWasm例／fixtureを移植後、互換／release gate通過でwasmiとguest ABIを削除。完了。word counterとstartup-loop／startup-allocation fixtureをJS化し、Wasm loader、runtime、extension.toml、dupin ext check／renderのmodule形式を削除。残存extension.tomlは削除済みと報告。push viewに他guestなしのためstep 7へ。Blacksmith M4でnix buildのad-hoc署名app binaryが633,584 B減（17,236,336→16,602,752 B）、ZIPが309,860 B減。
5. author側dev／build pipelineとdeclaration追加。rendererをrenderと共有しfixture-driven testを別PRで追加し、安定後MCP公開。完了。fixtureは実broker配下全host serviceを代替するreplyを持つversion format。testは固定clock／seed／timezoneでsandbox host再生、renderは製品panelをheadless描画、dupin mcp --workspaceが両方を提供。renderもbroker経由fixture replyを返し、testはlauncher matcherでitems() catalogue更新を再生。Rune headless toolはrelease appに同梱されBlacksmith M4でapp +33,488 B（ZIP +19,314 B）。作者は利用中Dupinで描画可能。
6. app／fileをnative source／kindへ移行、cache items()、共通matcher、default route回帰coverageを追加し組み込み機能を個別移植。完了。Dupinはpackage revisionごとのcatalogueをmemory保持しapps matcher／使用順位で照合。ttl、部分更新、ID更新、action／event handler無効化、メイン検索表示manifest flagを実装。ttl後も既存rowを返し専用threadで再取得、無効化／置換がなければ反映するため既知listで入力を待たせません。専用helperなのでpsを使うpackageがresident helper共有package検索を止めません。panel表示中はttl後に更新し、結果で再検索。panelを離れたら停止。Processes (proc)／Ports (port)はこの方式で開発、以前bundled／初期無効、現在example extension。各々/bin/ps、/usr/sbin/lsof、/bin/killをprogramとして宣言しkeyword表示中2／5秒ごとにlisting profileのみbackground実行、outputBytes 1 MiB上限。signal前に確認しpsで同programのPID稼働を再検証。同梱時はenter effectでproc／port間移動。headlessではexecでprogramを使えないためlatency scenarioはextension folder内.headless-fixture.jsonを再生。catalogueもquery trigger下でbroker経由host serviceへ接続し、読取generation無効で破棄。clipboard historyはstorage catalogueをclipboard.watch handlerで更新。catalogue自体は永続化せず、再起動後も必要なpackageは自身のstorageに保存。5,000 item latency fixture／parity helperを用意。

Calendar検索を最初に移植。bundled calendar packageが既存switchの背後でcommand／keywordに応答しcalendar serviceでeventを読みます。guestにIntlがないためMac localeの日付整形をservice側で実行。native parity後にnative検索を削除。次にClipboard history。bundled clipboard-historyは監視copyをstorageに保存し、Dupinへword match用catalogueを渡す。先頭追加／削除で更新し5,000件履歴でnative parity後にnative historyを削除。

続いてSnippets。bundled snippetsはitems()でconfig.toml snippetを列挙し、Dupinは検証後、同梱packageだけにctx.preferencesでmanifest preferenceと共に渡します。copy／paste actionはtemplateでDupinが選択時にplaceholderを展開。keywordはaliasとして名前同様にrankされnative provider削除前にparity確認。ユーザー追加snippetはhost snippets namespaceに保持し、同期設計に従いsource付きconfig.toml分と一緒に渡します。packageはactivation必須snippets: ["write"] scopeを通じformで追加／編集／削除。keyごとのpathを維持。Blacksmith macOS testboxのsnippets.sig p95 1.49 ms、上限2.16 ms（同run control補正後native baseline 1.42 ms）。Dictionaryも同様に移植。bundled dictionary packageはdictionary capability経由でcommand／aliasに応答し、native layoutのMarkdownも返します。native providerを削除しlatency scenarioは削除前native値を基準。Window managementはcoreから移動。window-management packageはbundled・初期無効からexample extensionとなり、displayからframe算出しactivation必須windows serviceのarrange scopeでfocused windowを移動。command選択時のみ実行のためlatency scenarioなし。5,000 item fixtureで10 catalogue rowのmain-search costを上限化。Web search完了。catalogue itemはalias／URL templateを持ちDupinがnative match／補完。同梱web-search packageにconfig.tomlのweb_searches／web_fallbacksをctx.preferences経由で渡してnative provider削除。削除前Blacksmith M4のweb.rust p95はnative 2.05 ms／extension 2.06 ms。

app／fileも完了。app検索、Spotlight file／content検索、folder browsing、recent itemはfeature registrationに名前、初期matcher、応答commandを記すnative source。row action／Send to…はfile／app kind、extension row copy／openはtext／url kindが提供。action list、default route、rankingは維持。Blacksmith macOSでメイン検索scenarioを交互3回測定しp95はrun内変動幅（中央値：search.saf 2.28→2.49 ms、search.term 2.51→2.60 ms。変更なしsearch-catalogue.termも3.14→3.34 ms）。file row構築1.41→1.36 µs。runnerのSpotlight indexing無効でfile検索latency scenarioなし。Calculator完了。bundled calculator packageは既存switchの背後でmain searchのcalculator.evaluateに応答しcalculator capability経由でfend／Dupin保持為替rateを使用。main search応答の移植組み込み機能はsearchのみ実行し、query scope保持中は数字を含むqueryだけ受信。結果に質問／失敗を表示しません。換算rate日付など回答は2行の場合あり。移植直前native p95は12*3入力1.66 ms、5 km to mi完了1.55 ms（各Latency run 2回中央値）。移植packageは全keyでguest callを実行し1.47／1.40 ms。残り組み込み機能はnativeで、理由は[同梱拡張機能](#built-ins-as-bundled-extensions)参照。 7. 固定UIを小分けにしてsection／Detail、host保持page state、Form、action結果を実装。完了。list section、選択item Detail pane、画像、package icon（dupin.icon。package内画像またはsf:<name>）をkeyword chip／Settings見出し／main-search rowへ表示。SF Symbol row icon、item action、toast付きrun action、push page上のlist／detail／form、host保持state、push／pop／refresh／replace-state／toast／field-error effect、最大3つのtext／tag accessory、2値answer rowを実装。Formはtext、複数行、checkbox、single selectを受け、draft、focus順、必須検査、submit、cancelはDupin管理。fixtureはpage／formを再生しrenderは製品panelを描画。sdk/dupin.d.tsはapiVersion 3で宣言しplanned namespaceなし。examples/extensions/notes-jsが機能を使用。dupin ext newはquery／listから開始。

process／portなどlive-state list向けにapiVersion 5で2 accessoryとeffectを追加。freshnessはdata取得時刻を表し、Dupinが自身のclock（test／renderはfixture clock）で描画ごとに経過時間を書き直すため、保持catalogueでも古い値を示しません。stateはoffline／staleをDupin独自の文言と色のlabelで示します。enter effectはpageを離れalias／binding／built-in名／package名で指定した別commandにquery入力。processから関連portなどへkeywordと同じ経路で選択を渡し、対象packageに見えるfieldのみ渡します。自身へのenterは可能ですが他package宛はbundled packageだけ。そうしないと第三者packageが読み取ったdataを送信許可済みpackageへ渡せるためです。

8. scope付きHTTP read broker、同意、cancel、revoke、Permissions pageを出荷。files scope／@scriptを含むexec profileは別PRで追加。完了。brokerはhttp、files、exec、@scriptを許可し移植機能はstorage、clipboard、dictionary、calendar、windowsを追加。同意はpanel／Settings → Extensionsで求め、後者でrevoke。files path／exec profile programを宣言すると選択なしで許可時に束縛。background宣言profileはactivationなしにsearch、items、eventから実行し同意に明示。Git repository一覧のRepositoriesが最初に利用しexample化前はbundled。要望は「PATH上のghq」でしたがappにユーザーPATHはないため、Repositoriesは選択profileをユーザーに求めます。Home Managerはbundled packageのfiles／exec grantとbindingを宣言できましたが現該当packageなし。contextはユーザー状況に応じた検索向け。frontmostはpanelを開いた時の前面app（Dupinはwindows用に記録）、documentはfocused windowのローカルfile。Accessibility許可済み時だけpanel後初回要求でAXDocumentから読み次回panelまで保持。macOSに新たな許可を要求せず、packageが問わない限りreadしません。全callのctx fieldでなくhost serviceなのでbroker consent／revoke／fixture reply／errorを通し、要求しないpackageに状況を渡しません。outbound mcpは未計画。exec profileのsshAgentは選択programにSSH_AUTH_SOCKを渡し同意にも示します。これなしのgrantはsshAgentを求めるrevisionに適用されません。現bundled packageには利用なし。以前使ったものは[#385](https://github.com/dupinapp/dupin/issues/385)。

9. native filter／actionからadvanced設定を実装。producer横断scope／limitの強制後にthird-party kind／filterを有効化。Git install、lock、update、Home Manager、topic検索を追加。完了。dupin ext install／update／removeとlock、programs.dupin.extensionsを持つHome Manager moduleを出荷。lock／local grantはfileでなくなり、installed listは暗号化extensions／extensions-local namespace、grantはextension-grants namespaceに保存。稼働launcherが管理しdupin extはcontrol socket経由でアクセス（[同期設計](./sync.ja.md#extensions)）。CLI topic検索も完了。dupin ext search [QUERY]はGitHub search APIのdupin-extension repositoryからstar上位最大20件を表示し、owner、説明、star、最終push、default branch package.jsonの要求scope、install commandを示します。Settingsに検索一覧なし。

native [advanced]設定ではadvanced.sources.<source>がapps／folderのmatcher（builtin.fuzzy／builtin.prefix）とsorter（builtin.relevance／builtin.title）を選択。advanced.commands.defaultのappend_sourcesはmain search自身の後にnative sourceを追加し、advanced.kinds.<kind>.actionsはtext／URL／file／app kindへscript／URL template actionを追加。extension rowのtext／URLは対象だがfileは対象外。全source／rowは単一compositionから作りreload時に置換。未指定時はmanifestどおり。Settings → Searchにread-onlyで表示しHome Managerはsettings.advancedで設定。

third-party kind／filterも完了。説明済みrows:<kind>／query scope、batch、size、deadline limitを適用。package providesはfiltersからmatcher／sorter、actionsからkind actionをexportしadvancedで<package>/<name>としてcompose。dupin.d.tsはapiVersion 4。kind actionはtitle、confirm、app actionのwhen: "running"、defaultを宣言可能。有効packageのdefault kind actionはconfig.tomlの後にkind全rowへ追加し<package>/<action>名で使うためadvanced不要。advanced.kinds.<kind>のhide／orderはkind本来actionと同様。defaultSearchはadvanced entryなしにcatalogueをmain searchへ加えます。confirm／whenはcompose後も維持。whenはaction panel表示時に実行中appを一度確認するため入力時row構築コストは増えません。package catalogue追加などthird-party source同士はcomposeせず、自packageのdefaultSearchでのみmain searchへ参加。

## 未解決の問い

- Renovateはrquickjs pinとQuickJS-ngを更新し、autofix.ci／RenovateはRuneとformatを維持。上流未修正のQuickJS-ng脆弱性は誰が修正するでしょうか。
- 実extensionで大規模／差分更新型static catalogue、安全なcredential参照、topic検索を超えるcurationが必要でしょうか。利用例から次のAPI境界を決めます。

<a id="appendix-agreement-and-differences"></a>

## 付録 · 合意点と相違点

| 論点        | Fable                                       | Astra（改訂版）                                                                | Opus                                                                               | 統合                                                                                                         |
| ----------- | ------------------------------------------- | ------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Runtime     | Native QuickJS-ng、同等機能でwasmi削除。    | Native QuickJS-ng、既存／計算guest用Wasm維持。                                 | rquickjs経由QuickJS-ng -O3、release前にwasmi削除（TS stripper込み純増+0.84 MiB）。 | process内隔離gate不合格後、sandbox helper上のQuickJS-ng -O3。同等機能でwasmi削除。                           |
| TypeScript  | host側oxc消去。                             | author側build／固定declaration。                                               | swc_ts_fast_stripでhost側消去。                                                    | 消去可能TSはhost側oxc、依存ありはauthor側Rolldown／dupin.d.ts。                                              |
| View／state | 名前付きview／action、host保持context。     | broker完了相関付き任意event reducer。                                          | 名前付きview／action、host保持JSON、guest job queue。                              | 名前付きhandler、Session内state、上限付きPromise bridge。                                                    |
| Authority   | 単純manifest grant、信頼tool、inbound MCP。 | scope付きexec profile、resource binding、producer横断grant、任意outbound MCP。 | policy無効化再利用、名前付きexec、inbound MCP。                                    | V1はHTTP、script込みexec、files。Dupinがinstall単位でgrantを保持し実行中処理を無効化。outbound MCPは後回し。 |
| 製品構成    | host所有data viewとnative built-in。        | 明示field projection／追加式advanced設定も同様。                               | cache静的list／共通native filterも同様。                                           | 単純entry、cache items()のnative照合、feature別Settings、opt-in構成。                                        |
