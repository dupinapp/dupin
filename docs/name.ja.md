# 名前の由来

<p align="center"><img src="../assets/logo/dupin.svg" alt="Dupin のロゴ：緑色の眼鏡" width="128" height="128" /></p>

> **<span class="japanese-quote" lang="ja">温故知新</span>**（_onko chishin_）：古きをたずねて新しきを知る。[_論語_](https://en.wiktionary.org/wiki/%E6%B8%A9%E6%95%85%E7%9F%A5%E6%96%B0)・為政篇第11章より。

Dupin は Alfred の系譜を引き継ぎながら、その出発点にあたる人物から名前を取りました。Mac の検索ツールやランチャーには、Sherlock → Watson → Alfred という名前の流れがあります。探偵、その相棒、執事です。[C. Auguste Dupin](https://en.wikipedia.org/wiki/C._Auguste_Dupin) は [Edgar Allan Poe](https://en.wikipedia.org/wiki/Edgar_Allan_Poe) が生んだ探偵で、[Sherlock Holmes](https://en.wikipedia.org/wiki/Sherlock_Holmes) より先に登場しました。Holmes の作者が探偵小説の着想を得たのも Poe からです。

Dupin はフランス語の名前で、発音は /dy.pɛ̃/ です（[Wiktionary](https://en.wiktionary.org/wiki/Dupin)）。Dupin が目指すものと、ここに挙げるランチャーから受け継いだものは[設計方針](./philosophy.ja.md)に記載しています。

<a id="the-detective-at-the-source"></a>

## 出発点となった探偵

Poe は C. Auguste Dupin を主人公にした3つの物語を書きました。パリに住む素人探偵が推理で事件を解決します。語り手は同じ部屋に住む、名前の明かされていない友人です。

- 「[The Murders in the Rue Morgue](https://en.wikipedia.org/wiki/The_Murders_in_the_Rue_Morgue)」：_Graham's Magazine_、1841年4月。
- 「[The Mystery of Marie Rogêt](https://en.wikipedia.org/wiki/The_Mystery_of_Marie_Rog%C3%AAt)」：_Snowden's Ladies' Companion_ に3回に分けて掲載。1842年11月、12月、1843年2月。
- 「[The Purloined Letter](https://en.wikipedia.org/wiki/The_Purloined_Letter)」：1845年版 _The Gift_ 向けに書かれ、1844年に発表。

Dupin は一般に、フィクションに登場した最初の探偵とされています。E. T. A. Hoffmann の _Das Fräulein von Scuderi_（1819年）を先行例として挙げることもあります。

[Arthur Conan Doyle](https://en.wikipedia.org/wiki/Arthur_Conan_Doyle) も Poe から受けた影響を認めています。Holmes 初登場の [_A Study in Scarlet_](https://en.wikipedia.org/wiki/A_Study_in_Scarlet)（1887年）では、Watson が Holmes に Poe の Dupin に似ていると話します。Holmes は Dupin を「ひどく劣った人物」と評しますが、Doyle 自身はその意見に賛同していません。1909年3月1日、ロンドンで開かれた Poe 生誕100周年の晩餐会で、Doyle は「Poe が命を吹き込むまで、探偵小説はどこにあったのか」と問いかけました。

## Dupin から Alfred までの名前

| 年        | 名前                                                                                |
| --------- | ----------------------------------------------------------------------------------- |
| 1841–1844 | Poe の3作品に登場する [Dupin](#the-detective-at-the-source)                         |
| 1887      | [_A Study in Scarlet_](#sherlock) の Holmes。Dupin を「ひどく劣った人物」と評します |
| 1998      | Mac OS 8.5 に登場した Apple の [Sherlock](#sherlock)                                |
| 2001      | Karelia の [Watson](#watson-and-sherlocked)                                         |
| 2010      | パブリックベータ版として登場した [Alfred](#alfred)                                  |
| 2026      | ランチャー Dupin。最初のコミットは11月21日                                          |

### 名前の由来について記録されていること

名前の由来について、開発者が実際に説明していることは、名前の系譜から想像するほど多くありません。Dupin の作者による解釈を除き、記録に残っているのは次のとおりです。

- **Dupin から Holmes：記録あり。** Conan Doyle は Poe の Dupin を探偵小説の起点として挙げ、最初の Holmes 作品で Holmes と Watson に Dupin を語らせています。
- **Holmes から Sherlock：名前に限って関連あり。** Apple の説明では、Find File を拡張して Sherlock に改名したとされています。名前を選んだ理由を Apple が説明した記録は見つかっていません。名前と、虫眼鏡を持つ探偵帽のアイコンに Holmes とのつながりがあります。
- **Sherlock から Watson：記録あり。** Karelia の FAQ は、Watson を Sherlock の「相棒」アプリとして構想したと説明しています。製品ページも Holmes をもじって「Making the Web Elementary!」としています。Dan Wood が Watson という名前を選んだ理由は記録にありません。
- **Alfred は執事：よくある解釈ですが、記録はありません。** Running with Crayons は名前の由来を説明していません。初期のサイトではロゴを執事の帽子と呼び、報道でも名前を執事に結び付けていました。[Butler](https://manytricks.com/butler/) というランチャーを作った Peter Maurer は、Alfred を Butler への敬意と捉えています。ただし、開発者が、Maurer が自分の叔父にちなみ Butler を内心で「Alfred」と呼んでいたことを知るはずはなかったとも述べています。リリースノートによると、Another Launcher は機能をよりよく表す名前として Butler に改名されました。
- **Sherlock → Watson → Alfred → Dupin：Dupin の作者による解釈です。** 順にたどると、探偵、相棒、執事へと続きます。Dupin はその流れをさかのぼり、出発点となった探偵に戻ると同時に、Alfred の使い方を引き継ぎます。

<a id="sherlock"></a>

### Sherlock

Apple の Mac 用検索ツールには Holmes の名前が付いていました。[Sherlock](<https://en.wikipedia.org/wiki/Sherlock_(software)>) は1998年、Mac OS 8.5 とともに登場しました。Finder の検索を拡張し、1つのウィンドウからファイル検索とウェブ検索を行えるツールでした。Sherlock 2 は1999年の [Mac OS 9](https://en.wikipedia.org/wiki/Mac_OS_9) とともに登場し、channels を導入しました。

Sherlock 3 は2002年8月24日に公開された [Mac OS X 10.2 Jaguar](https://en.wikipedia.org/wiki/Mac_OS_X_Jaguar) とともに登場し、channels をウェブサービスを利用する小さなアプリに変えました。Pictures、Stocks、Movies、Yellow Pages、eBay、Flights、Dictionary、Translation、AppleCare などがありました。

2005年4月の Mac OS X 10.4 Tiger では、ファイル検索が Spotlight に移りました。Sherlock は Tiger にも含まれていましたが、Apple 独自の channel の大半は動作しなくなっていました。2007年の Mac OS X 10.5 Leopard では削除されました。

<a id="watson-and-sherlocked"></a>

### Watson と「Sherlocked」

Dan Wood が開発し、2001年11月に公開した [Karelia Software](https://www.karelia.com/) の [Watson](https://en.wikipedia.org/wiki/Karelia_Watson) は、Sherlock 2 の channels を Mac OS X アプリとして発展させました。それぞれの機能がウェブサービスから特定の情報を取得し、独自のネイティブ画面に表示します。2002年の Apple Design Award では、最も革新的な Mac OS X 製品として受賞しました。

数カ月後、Sherlock 3 もよく似た機能を提供しました。Ars Technica の Jaguar レビューは、両者に正式な関係はないとしながらも、Sherlock 3 を「Watson そっくり」と評しました。Apple は Sherlock 3 を Sherlock 2 の自然な進化と捉えていました。2004年、Watson の技術は Sun Microsystems に渡りました（Karelia は Sun が買収したと説明し、Wikipedia はライセンスしたと記載しています）。Karelia は Mac アプリの開発を止め、無料にしました。

この出来事から、Mac 開発者の間で「Sherlocked」という言葉が生まれました。サードパーティーアプリが先に実現していた機能を Apple が自社ソフトに取り込むことを指します。

## LaunchBar から Raycast までのランチャー

Sherlock と Watson は検索ツールでした。ランチャーは、自分の Mac 上にある目的のものを見つけ、キーボードから操作します。

| 年   | ランチャー                                                                              |
| ---- | --------------------------------------------------------------------------------------- |
| 1996 | NeXTSTEP 版 [LaunchBar](#launchbar) が初公開。2001年には Mac OS X 版 LaunchBar 3 が登場 |
| 2003 | [Quicksilver](#quicksilver)。2007年にソースコードを公開                                 |
| 2004 | [Butler](#butler-and-quick-search-box) が登場                                           |
| 2005 | Mac OS X 10.4 Tiger に [Spotlight](#spotlight) が登場                                   |
| 2009 | Mac 向け Google [Quick Search Box](#butler-and-quick-search-box)                        |
| 2010 | [Alfred](#alfred) のパブリックベータ。1.0 は2011年11月                                  |
| 2020 | [Raycast](#raycast) のパブリックベータ。2021年にストアを開始                            |

<a id="launchbar"></a>

### LaunchBar

Objective Development の [LaunchBar](https://www.obdev.at/products/launchbar/index.html) は NeXTSTEP から始まりました。構想は1995年、初公開は1996年です。ホットキーも当初からありました。Norbert Heger によると、同僚の Johannes Tiefenbrunner が1995年に Command-Space を考案しました。現在 Spotlight を開き、Dupin でも初期設定になっているキー操作です。2001年に Mac OS X 向け LaunchBar 3 が登場しました。短い略称を入力すると項目を選べます。選択に使った略称を学習し、次回はその項目をより上位に表示します。

<a id="quicksilver"></a>

### Quicksilver

Nicholas Jitkoff が Blacktree で2003年から開発した [Quicksilver](https://qsapp.com/) は、操作に文法を持ち込みました。ウィンドウには、文の主語、動詞、目的語のように、オブジェクト、アクション、任意の2つ目のオブジェクトを表示する3つの領域があります。ファイルを選び、メールで送るなどのアクションを選び、宛先を指定します。trigger でコマンドをホットキーに割り当て、プラグインでオブジェクトとアクションを追加できます。Jitkoff は2007年に Apache License 2.0 でソースを公開し、その後は[コミュニティ](https://github.com/quicksilver/Quicksilver)が保守しています。

<a id="butler-and-quick-search-box"></a>

### Butler と Quick Search Box

Peter Maurer の [Butler](https://manytricks.com/butler/) は、当初 Another Launcher という名前で、2004年には同時代のランチャーとして登場していました。現在も Many Tricks から販売されています。Jitkoff は Google に移り、Dave MacLachlan とともに2009年1月、Quicksilver と同じ考え方のオープンソースランチャー [Quick Search Box](https://en.wikipedia.org/wiki/Google_Quick_Search_Box) を Mac 向けに公開しました。最後のビルドは2010年で、未完成のまま開発が終わりました。

<a id="alfred"></a>

### Alfred

Andrew と Vero Pepperrell が運営する Running with Crayons の [Alfred](https://www.alfredapp.com/) は、2010年2月にパブリックベータを開始し、2011年11月29日に1.0を公開しました。執事の名前と山高帽のアイコンを持つランチャーです。短いキーワードからさまざまな機能を呼び出します。`in` はファイル内検索、`define` は単語の検索、ウェブ検索のキーワードはウェブ検索を実行します。よく使う項目を上位に表示し、入力した検索語と選択結果を結び付けるため、次回は同じ検索語でその結果が先頭に出ます。

有料の Powerpack では、クリップボード履歴、スニペット、そして2013年3月に Alfred 2 で加わった workflow を利用できます。workflow は共有され、[Alfred Gallery](https://alfred.app/)で拡張されています。Alfred 3 は2016年5月、Alfred 4 は2019年5月、Alfred 5 は2022年7月、Alfred 6 は2026年11月に登場しました。

<a id="spotlight"></a>

### Spotlight

[Spotlight](<https://en.wikipedia.org/wiki/Spotlight_(Apple)>) は2005年、Mac OS X 10.4 Tiger でメニューバーから使うファイル検索として登場し、ランチャーへと成長しました。現在は Command-Space で開きます。2014年の OS X 10.10 Yosemite では画面中央のウィンドウに移り、Wikipedia、Maps、ウェブの検索結果を表示するようになりました。2025年の macOS 26 Tahoe では、アプリのアクション、クイックキー、クリップボード履歴が追加されました。いずれもサードパーティーのランチャーが以前から提供していた機能です。

<a id="raycast"></a>

### Raycast

Thomas Paul Mann と Petr Nikolaev が2020年に設立した [Raycast](https://www.raycast.com/) は、同年10月にパブリックベータを開始しました。[拡張機能](https://developers.raycast.com/)は React を使った TypeScript プログラムで、Node 上で動き、独自の画面を描画します。2021年11月以降は Raycast Store で公開され、拡張機能は[公開 GitHub リポジトリ](https://github.com/raycast/extensions)に保存されています。

## ロゴ

Holmes は鹿撃ち帽や虫眼鏡、Alfred は山高帽で描かれます。Dupin のモチーフは「The Purloined Letter」で大臣を訪ね、人目につかず部屋を見渡すためにかけた緑色の眼鏡です。Dupin のロゴは眼鏡を抽象化し、暗いタイルの上に緑色のレンズをブリッジでつないでいます（[`assets/logo`](../assets/logo)）。

## 参考資料

- Wikipedia：[C. Auguste Dupin](https://en.wikipedia.org/wiki/C._Auguste_Dupin)、[The Murders in the Rue Morgue](https://en.wikipedia.org/wiki/The_Murders_in_the_Rue_Morgue)、[The Mystery of Marie Rogêt](https://en.wikipedia.org/wiki/The_Mystery_of_Marie_Rog%C3%AAt)、[The Purloined Letter](https://en.wikipedia.org/wiki/The_Purloined_Letter)、[Sherlock Holmes](https://en.wikipedia.org/wiki/Sherlock_Holmes)。Wiktionary：[Dupin](https://en.wiktionary.org/wiki/Dupin)（フランス語の発音）
- Edgar Allan Poe Society of Baltimore：[Rue Morgue](https://www.eapoe.org/works/info/pt030.htm)、[Marie Rogêt](https://www.eapoe.org/works/info/pt040.htm)、[The Purloined Letter](https://www.eapoe.org/works/info/pt051.htm)。[The Purloined Letter 本文](https://poestories.com/read/purloined)
- Arthur Conan Doyle, _A Study in Scarlet_, chapter 2、[Project Gutenberg #244](https://www.gutenberg.org/ebooks/244)
- Arthur Conan Doyle Encyclopedia：[Lecture in memory of Edgar Allan Poe](https://www.arthur-conan-doyle.com/index.php/Lecture_in_memory_of_Edgar_Allan_Poe)（1909年3月1日）
- Wikipedia：[Sherlock (software)](<https://en.wikipedia.org/wiki/Sherlock_(software)>), [Mac OS 9](https://en.wikipedia.org/wiki/Mac_OS_9), [Karelia Watson](https://en.wikipedia.org/wiki/Karelia_Watson)
- Apple：[Apple Introduces Jaguar](https://www.apple.com/newsroom/2002/07/17Apple-Introduces-Jaguar-the-Next-Major-Release-of-Mac-OS-X/)（2002年7月17日）、[Sherlock 3 in Jaguar](https://web.archive.org/web/2002id_/http://www.apple.com/macosx/jaguar/sherlock.html)（アーカイブ）
- Ars Technica：[Mac OS X 10.2 review, Sherlock 3](https://archive.arstechnica.com/reviews/02q3/macosx-10.2/m-macosx-10.2-13.html)
- TidBITS：[Apple Names 2002 Design Award Winners](https://tidbits.com/2002/05/13/apple-names-2002-design-award-winners/)
- Karelia Software：[company history](http://staging.karelia.com/company/press/karelia-company-history.pdf)（PDF）
- O'Reilly：[interview with Norbert Heger of Objective Development](https://web.archive.org/web/20090124155702/http://www.oreillynet.com/pub/a/mac/developer/2003/09/25/innovators.html)（2003年、アーカイブ。Command-Space ホットキーについて）。Wikipedia：[LaunchBar](https://en.wikipedia.org/wiki/LaunchBar)
- Wikipedia：[Quicksilver](<https://en.wikipedia.org/wiki/Quicksilver_(software)>)。TUAW：[Quicksilver goes open source](https://web.archive.org/web/20110519083936/http://www.tuaw.com/2007/11/06/quicksilver-goes-open-source/)（2007年、アーカイブ）
- Peter Maurer：[blog](http://petermaurer.name/blog/)。Wired：[Software Makes a Tiger of Panther](https://www.wired.com/2004/07/software-makes-a-tiger-of-panther/)（2004年）
- Google Mac Blog：[Search without effort: Quick Search Box](https://googlemac.blogspot.com/2009/01/search-without-effort-quick-search-box.html)（2009年）
- Running with Crayons：[About Alfred](https://www.alfredapp.com/about/)、[Powerpack](https://www.alfredapp.com/powerpack/)、[Alfred v2 is here](https://www.alfredapp.com/blog/announcements/alfred-v2-is-here/)（2013年）、[Alfred 3 is here](https://www.alfredapp.com/blog/announcements/alfred-3-is-here/)（2016年）、[Alfred 4 is here](https://www.alfredapp.com/blog/announcements/alfred-4-is-here/)（2019年）、[Alfred 5 is here](https://www.alfredapp.com/blog/announcements/alfred-5-is-here/)（2022年）、[Alfred 6 is here](https://www.alfredapp.com/blog/announcements/alfred-6-is-here/)（2026年）、[Understanding result ordering](https://www.alfredapp.com/help/kb/understanding-result-ordering/)、[Accessing Alfred's preferences](https://www.alfredapp.com/help/kb/access-preferences/)（山高帽について）。[alfredapp.com in March 2010](https://web.archive.org/web/20100303234129/http://alfredapp.com/)（アーカイブ、ベータ版）、The Next Web：[Alfred, the personal butler for your Mac, hits version 1.0](https://thenextweb.com/news/alfred-the-personal-butler-for-your-mac-hits-version-1-0-with-new-features)（2011年11月29日）、Lifehacker：[Behind the App: The Story of Alfred](https://lifehacker.com/behind-the-app-the-story-of-alfred-1624424125)（2014年）、Wikipedia：[Alfred](<https://en.wikipedia.org/wiki/Alfred_(software)>)
- Apple：[Apple Announces OS X Yosemite](https://www.apple.com/newsroom/2014/06/02Apple-Announces-OS-X-Yosemite/)（2014年）、[macOS Tahoe 26](https://www.apple.com/newsroom/2025/06/macos-tahoe-26-makes-the-mac-more-capable-productive-and-intelligent-than-ever/)（2025年）、[Search with Spotlight](https://support.apple.com/guide/mac-help/search-with-spotlight/mchlp1008/mac)
- TechCrunch：[Raycast raises $2.7M](https://techcrunch.com/2020/10/29/developer-productivity-tools-startup-raycast-raises-2-7m-from-accel/)（2020年）、[Raycast raises $15M](https://techcrunch.com/2021/11/30/developer-productivity-tools-startup-raycast-raises-15m-from-accel-and-coatue/)（2021年）
- 名前に関する資料：512 Pixels、[The Brushed Metal Diaries: Sherlock](https://512pixels.net/2013/12/the-brushed-metal-diaries-sherlock/)。Vintage Mac Museum、[Searching for information about Sherlock](https://vintagemacmuseum.com/searching-for-information-about-sherlock/)。Karelia、[Watson FAQ](https://web.archive.org/web/20031205010903/http://www.karelia.com/watson/watsonFAQ.html) と [Watson](https://web.archive.org/web/20021204094301/http://www.karelia.com/watson/)（アーカイブ）。[alfredapp.com in 2011](https://web.archive.org/web/20110101161516/http://www.alfredapp.com/)（アーカイブ）。Many Tricks、[A Butler named Alfred](https://manytricks.com/blog/?p=817)（2010年）、[Butler release notes](https://manytricks.com/butler/guide/releasenotes.html)
