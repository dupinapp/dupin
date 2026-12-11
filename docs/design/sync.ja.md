# Mac間のDupin同期

<a id="problem-and-goals"></a>

## 課題と目標

所有者は複数のMacでDupinを使い、同じスニペット、設定、拡張機能、順位付け、必要ならクリップボード履歴も共有したいと考えています。現在はMacごとに設定、使用履歴、インストール済み拡張機能がローカルデータ領域にあり、手作業でコピーすると別のMacでの変更を上書きします。

Dupinサーバーやアカウントなしで同期でき、同期先の提供者から内容を読めないようにし、一般的な同期ツールの挙動にも耐える必要があります。組み込み機能や拡張機能が独自同期を作らず、host経由で同期できる拡張機能プラットフォームに統合します。[暗号化ストレージ](https://github.com/dupinapp/dupin/pull/230)（dupin-storage、docs/features/storage.mdに記載）、[設定のレイヤー](../configuration.ja.md)、[extension lock file](https://github.com/dupinapp/dupin/pull/229)を基盤にします。[拡張機能プラットフォーム](./extension-platform.ja.md) · [追跡Issue](https://github.com/dupinapp/dupin/issues/218)

**状態：** 承認済み、実装中。storage format変更、dupin-sync engine／vault、dupin syncを含むsync host service、使用履歴が実装済みです。完了項目は[ロールアウト](#rollout)、未決定だった設計項目は[実装時の決定](#decisions-made-while-building)を参照してください。

<a id="decision-summary"></a>

## 決定事項

- **サーバーを使わずfolderで同期。** Dupinはユーザーが選んだfolderを読み書きし、iCloud Drive、Dropbox、Syncthingなど他のツールが同期します。Dupin serverもCloudKitも使いません。CloudKitにはiCloud container entitlementが必要でad-hoc／Nix buildには付与できず、Linuxでも利用できません。Dupinの対象はmacOSで、Windows対象外、Linux移植保留ですが、folder方式ならLinuxにも同じ仕組みを移植できます。
- **vault keyでend-to-end暗号化。** ランダムな256-bit keyで同期データを暗号化します。keyは同期可能なiCloud Keychain itemで共有するか、iCloud Keychainを使わない場合はpassphraseからArgon2idで導出したkeyでwrapします。folderに置くのはciphertextと小さな平文vault headerだけです。
- **各deviceは自分のfileだけを書き込む。** recordはdevice別directoryに置き、blobは決定的暗号化を使うcontent-addressed形式なので同一blobは同じfileになります。削除はtombstoneです。同一pathへ複数deviceが書くことは同一blob以外にないため、sync toolが実際の競合を解決する必要はありません。
- **recordごとのlast-writer-wins。** 順序付けにはhybrid logical clockを使います。使用履歴だけはdeviceごとのlogを保持し、読み手が統合します。
- **dupin-storage namespace上のhost serviceとして同期。** namespaceがsync modeを宣言します。組み込み機能（設定、snippets、使用履歴、clipboard history、拡張機能）は直接使い、third-party extensionのstorage namespaceは各Macで許可後に同期します。
- **各Macのsource of truthはlocal store。** sync folderはlocalデータをexport／importするmirrorです。検索はfolderを待たず、folderがoffline／evictされても遅れるのは同期だけです。
- **#230がデータを書き込む前にdupin-storageを変更。** record identity、version stamp、tombstone、blob nonce、key derivation／tag、key check、store全体のstate fileを先に変更します（[dupin-storageの必須変更](#required-changes-to-dupin-storage)）。後から同期を有効にしてもformat migrationが不要です。

<a id="where-the-folder-lives"></a>

## Folderの場所

設定 → Sync → **Turn On Sync**では、利用可能ならiCloud Drive（~/Library/Mobile Documents/com~apple~CloudDocs/Dupin）を提示し、その他の場所には**Choose Folder…**を使います。将来Linuxへ移植しても既定値はなく、Dropbox、Syncthingなどのfolderを選びます。pathはdevice-localの[sync] folderに保存します。

Dupinは自分のdata directory内、storage/内、atomic renameに対応しないnetwork filesystem上（SMB／AFPは拒否、NFSはoverrideなしでは拒否）、または別vaultのvault.dupinが存在してこのMacで開けないfolderを拒否します。

<a id="keys"></a>

## Key

<a id="vault-key"></a>

### Vault key

最初のMacで同期を有効化するとvaultを作ります。random 256-bit vault keyとrandom 128-bit vault IDを生成します。vault keyは既存device data keyとは別で、後者はthis device onlyのまま同期しないnamespaceを保護します。同期namespaceはlocal／folderともvault key由来のkeyで暗号化するため、record exportは再暗号化ではなくbyte copyになります。

| Mode                    | Vault keyの保存場所                                                                                                                                                                                                                                                                                                                                                                  | 使用条件                                                                                                                                                                                                          |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| iCloud Keychain         | data-protection keychainのgeneric password item。service app.dupin.Dupin.sync、account vault-<vault id>-<epoch>、kSecAttrSynchronizable=true、初回unlock後アクセス可能（ThisDeviceOnlyではない）。iCloud Keychainがownerの他Macへend-to-end暗号化で共有します。itemにはkeyだけを入れ、参加後は各Macがlocal copyも保持します。iCloud logout／Keychain無効化後もlocal dataが読めます。 | buildにkeychain-access-groups entitlementがありiCloud Keychainが有効。provisioning profileなし（ad-hoc、Nix、profileなしDeveloper ID）のbuildは同期できないlogin keychainへfallbackするためpassphraseを使います。 |
| Passphrase              | vault.dupinにvault keyを保存し、Argon2id導出keyでXChaCha20-Poly1305 wrap。各Macは参加時にpassphraseを一度入力し、unwrap後のkeyをlocal copyとして保持。keychain利用時はvault-<vault id>-<epoch>.localをThisDeviceOnly／非同期属性で保存。keychainのない将来Linuxではstorage.key隣の0600 vault.keyにepochごとに保持し、FileKeyと同じ規則を使います。                                   | iCloud Keychainなし、またはユーザーが選択した場合。                                                                                                                                                               |
| iCloud Keychain＋backup | 同期itemに加えvault.dupinにpassphrase-wrapped copyを保存。iCloud Keychainをoffにしたり全Macを失ったりしたときのvault喪失を避けるためSettingsで推奨します。                                                                                                                                                                                                                           | iCloud Keychain利用中にrecovery passphraseを設定。                                                                                                                                                                |

vault key自体はrandomなままにし、passphraseから直接導出しません。これにより再暗号化なしでpassphraseを変更できます。

**KDF：Argon2id（RFC 9106）、m=256 MiB、t=3、p=4、random salt 16 byte、output 32 byte。** Apple silicon Macで約0.5秒かかりますが、参加／passphrase変更時の各Macで一度だけです。日常操作を遅らせずoffline推測を難しくします。parameterとsaltはvault.dupinに保存されるため、将来wrapし直して強化できます。参加時にはm=64 MiB、t=3未満を拒否し、改ざんheaderによるKDF downgradeを防ぎます。SettingsはEFF long word listから生成する6語（約77 bit）を提案し、12文字以上で同梱common-password listにないユーザー指定passphraseも受け付けます。

<a id="device-identity"></a>

### Device identity

各Macはrandom 128-bit device IDを持ち、hardware identityのhashとともにstorage.stateへ保存（[必須変更](#required-changes-to-dupin-storage)）。macOSではIOPlatformUUID、将来Linuxなら/etc/machine-idを使います。保存hashとmachineが違えば新IDを発行するため、Migration Assistantや別hardwareへのbackup restore後に旧Macとして書き込みません。検査対象はhashです。ThisDeviceOnly keychain itemではありません。access groupなしbuildではlogin keychainがaccessibility classを無視しMigration Assistantで移動するためです。storage.stateには再発行前のIDも保存します。device IDはsecretではなくdirectory名とtie-break用です。

<a id="what-derives-from-vault-key"></a>

### Vault keyから導出するもの

HKDF-SHA256を使います。saltはdupin-storage v2、infoには用途、vault ID、key epoch、namespace名を指定します。

- namespace seal keyとblob MAC key（#230でdata keyから導出していたもの）;
- blob nonce key（決定的blob nonce用）;
- name key（namespace名をfolder IDへ、logical record keyをkey IDへ変換し、folderに実名を出さない）。

**Key epoch**は1から始まり、vault keyをrotationすると増加します。

<a id="folder-layout"></a>

## Folder構成

```text
<folder>/
  vault.dupin                         平文header：format、vault ID、epoch、key mode、KDF parameter／salt、
                                      passphrase modeのwrapped key、vault keyでsealしたcheck値
  devices/<device id>.dev             seal済みdescriptor。書き込めるのは該当deviceのみ
  ns/<namespace id>/
    <device id>/<key id>.rec          deviceが書いたrecord最新版、tombstone、またはadoptしたrecord
    <device id>/0000…0000.rec         namespace clear marker（予約key ID）
    blobs/<blob id>.blob              content-addressed blob（決定的ciphertext）
  tmp.nosync/<device id>/             localにstageできないwriteの仮置き
```

IDはすべて小文字16進数32文字です。大小文字を区別するfilesystem間で同じ名前になり、sync toolも書き換えません。grammarに完全一致しない名前は無視し、sync toolの残したfileを通り越します。例外はvault header（[競合vault](#files-sync-tools-leave-behind)）。

**Device descriptor**はseal済みJSON recordです。表示名（Work MacBook Pro）、platform、Dupin version、format version、再seal先key epoch、参加namespace、最終full import時のhybrid logical clockであるseen_at、folder内で開いて適用したtombstoneのkey ID／stampをnamespaceごとに記録するacks、離脱namespaceのleaving、離脱deviceのfileを引き継いだdeviceごとのadopted、削除対象に指定されたretired deviceを含みます。full import後に最大1分ごと書き換えます。vault keyでsealされるのでdevice自身のkey checkも兼ね、descriptorを開ければ両者が同じkeyを持つと確認できます。

**Record。** deviceはlogical recordごとに、自分が書いた最新版fileを自身のdirectoryに保持します。新version書き込み時は自分のfileを置換。読み手は各device fileから最新版を選びます。他deviceからの新versionをimportして自分のfileが古くなれば削除するため、各keyは最新recordとtombstone最大1つに収束します。離脱deviceからadoptしたversionもadopter directoryに置き、origin stampを保持します。その後のcleanup責任はadopterになります。

**Blob。** #230同様、plaintextのkeyed hashを名前にし、blob nonce keyとhashから導出するnonceでseal。2台が同じimageを保存すれば同pathに同一byte fileを書きます。sync toolは同じ内容を維持します。conflict copyを作るtoolでも有効なfileが2つでき、同plaintextの余分なcopyは無視して後で削除。決定的暗号化で漏れるのはblobの等価性だけで、content-addressed名から既に分かります。

<a id="versions-and-conflicts"></a>

## Versionと競合

<a id="hybrid-logical-clock"></a>

### Hybrid logical clock

version stampは(hlc, device id)。hlcは64 bitで、上位48 bitがUnix milliseconds、下位16 bitがcounterです。各Macは全namespace共通のclockをstorage.stateに保存し、再起動時にwall clockが戻っても既に書いたversionより小さいstampを生成しません。

- **Local writeのstamp:** hlc=max(last+1, now_ms << 16)。counter overflowはmillisecondへ繰り上げ。
- **Import:** last=max(last, imported hlc)。他deviceのwriteを見た後は自分のwall clockが遅れていても次のwriteを後のstampにします。
- stampはinteger比較しtieはdevice IDで解決。全deviceが同じ勝者を選びます。

**Clockずれの上限。** local wall clockより5分以上未来のstampは保留し、適用もlastへの取り込みもしません。Settings → Syncに進みすぎたdeviceを表示します。local clockが5分以内に近づくと適用します。上限がないと未来stampが全deviceのclockを永久に進め、後続writeも未来時刻となりage limitが全Macで機能せず、まだimportしていないMacで実時間上後に行った編集も負けます。保留により影響をずれたdevice自身のwriteに限定。自分のlastがwall clockより5分以上未来で、時計修正済みならlastをwall clockへ戻し、自分の超過stamp versionを付け直して再exportします。他Macでは保留versionを置換します。

<a id="why-last-writer-wins"></a>

### Last-writer-winsを使う理由

同期recordはsettingひとつ、snippetひとつ、clipboard entryひとつ、extension pinひとつといった全体値です。1 sync interval内に同recordを複数Macで同時編集することはまれで、起きた場合は後の編集を望むと考えられます。field-level CRDTはownerごとのmerge formatを増やす一方、利用者に見える利点がありません。使用履歴は別で、各deviceがcount／visit時刻を加算するため、片方の値を採ると他Macの訪問を失います。device別logをmergeします（[Merge mode](#merge-modes)）。

<a id="merge-modes"></a>

### Merge mode

namespaceは次のいずれかを宣言します。

- **off（既定）:** Macから出ず、device data keyでseal。
- **lww:** logical keyごとのrecordで、全device中の最新版を採用。
- **per_device:** 各deviceが自分のkey下にのみ書き、ownerが全device recordを読みmerge。hostはどれかを選びません。

<a id="deletions-and-tombstones"></a>

### 削除とtombstone

同期namespaceのrecord削除は、bodyなし、headerにdeleted=trueを持つtombstone versionを書きます。tombstoneも新しいversionとして勝つため、遅れて届く古いcopyが復活しません。

deviceは以下をすべて満たすとき、自分のdirectoryからtombstoneを削除できます。

1. 30日以上経過。
2. namespace参加中でretiredでない他device全てが、そのtombstoneのkey ID／stampをdescriptorのacksに記録。deviceはtombstone file自体を開いてからackします。file到着順は任意で、開けないfileをskipし後続を適用することもあり、deviceはkeyあたり1 fileだけなので、同writerのより新しいstampだけでは古いfile適用の証明になりません。
3. どのdevice directoryにもそのkeyの古いversionが残っていない。

Macが数か月後に戻ってもrecordを復活させないため、それまではtombstoneを保持します。90日見えないdeviceは回収を妨げるためSettings → Syncでinactiveとして**Remove This Mac**を提示しretireします（[離脱と再参加](#leaving-and-rejoining)）。

**Clear History**は予約key ID 0000…0000のclear markerを書き、clear_before=<stamp>を保持します。全device中の最新markerより古いversionを個別tombstoneなしで削除します。clear後に作られたcopyは残ります。

<a id="leaving-and-rejoining"></a>

### 離脱と再参加

deviceがnamespace switchをoffにするかextensionのstorage:syncをrevokeするとそのnamespaceから離れます。retireされた場合は全namespaceから離脱します。他deviceは自分の古いfileを削除し、import内容を再exportしないため、勝者versionや自分が書いたtombstoneのfolder内唯一のcopyが離脱device directoryに残ることがあります。他deviceが引き継ぐまで削除しません。

1. 離脱deviceはそのnamespaceのimport／exportを止め、descriptorのleavingに記録。retireはRemove This Macを押したMacがretiredに記録し、稼働deviceが各自descriptorへ転記します。
2. 参加中の残り各deviceは離脱directoryをfull importし、そこだけにある勝者version／tombstoneを自分のdirectoryへcopyし、adoptedに離脱deviceを記録。複数deviceがcopyしても同versionとして収束。per_device namespaceでは最低IDの残存deviceがowner mergeで離脱device recordを自分へ統合します。
3. 残りの参加deviceすべてがadoptedに記録後、全deviceは離脱directoryを無視。離脱device自身がdirectory削除し、retired deviceなら最低IDの稼働deviceが削除します。開けないfileがstep 2を止めます。Settings → Syncはfileを示し、保持データ喪失を受け入れる**Remove Anyway**を提示します。

離脱deviceはtombstone collectionの対象から外れるので、離脱中の削除を取り逃がします。namespace再有効化時またはretiredと判明した時はlocal stateをexportせず再参加します。retired deviceはまず新device IDを発行します。folderをimportし、他deviceが書いたversion、または自分が離脱前に書いたversionのうち、folderに同versionかそれ以降があるkeyだけlocalに残します。それ以外は他所で削除済みなので破棄。離脱後に自分が書いたversionは旧IDから再発行した場合adoptedとしてexportします。離脱時stampはstorage.stateに保存。retired deviceではadopterが取得した最大stampをretirement entryに記録します。

<a id="retention-and-quotas-with-several-devices"></a>

### 複数deviceでの保持期間と容量

limitはmerge済みviewだけから決まる純粋関数です。全deviceが同じrecordをevictし、互いに通知する必要はありません。

- **Age:** 勝者version stampの実時間部分から算出。上記clock上限で実時刻から5分以内。期限切れimport recordは表示しません。 [clock driftの規則](#hybrid-logical-clock)も参照してください。
- **Entry／byte limit:** merge済みrecordを(stamp, key id)で並べ古い順にevict。表示前にlimit適用するため他deviceがまだ掃除していないrecordも復活しません。
- 保持期間処理はtombstoneを書きません。deviceは自分の古い／evict済みfileだけ削除。他deviceのdirectory fileはownerが掃除するかretireされるまで無視。
- 同期namespaceのlimit自体も同期recordなので全deviceで同じ。clipboard sync時はmax_entries／max_entry_bytesをそのrecordへ移します。

**Blob**にownerはいないためどのdeviceも削除できます。全device recordから未参照と7日連続で観測した後だけ削除。削除とrecord参照が競合した場合、recordを書いたdeviceがfolderからblob消失を検知しlocal copyを再upload。local blobを持ちlive recordから参照を確認したdeviceもmissing blobを再uploadします。

<a id="partial-sync"></a>

### 部分同期

同期toolはfileを任意の順番／時刻で届けます。Dupinはすべての組み合わせに耐えます。

- **Blob未着のrecord**はimportするが非表示。blob到着時に表示します。24時間後はコピー不可の「Waiting for <device>」placeholderを表示。#230のopen-time missing blob record削除規則は同期namespaceには適用しません。
- **開けないfile**（途中書き込み、placeholder、破損等）はskipし次回scanで再試行。開けないfileをfolderからDupinが削除することはありません。削除できるのはwriter自身のfileだけです。
- **Descriptor／vault header未着**の場合は参加を保留し、推測で進めません。

<a id="files-sync-tools-leave-behind"></a>

### Sync toolが残すfile

| File                                                                                                              | 処理                                                                                                                                                                                                                     |
| ----------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Conflict copy（iCloudのname 2.rec、Dropboxのname (… conflicted copy …).rec、Syncthingのname.sync-conflict-….rec） | grammarに合わないため無視。canonical fileが開けた後なら自device directory／blobs内の該当copyを削除。自directory内にconflict copyがあるのは2台が同device IDで書いた証拠なので新IDを発行（[失敗ケース](#failure-modes)）。 |
| iCloud placeholder（.name.icloud stub、macOS 14以降のFile Provider dataless file）                                | 未着として扱う。読む前にstatでSF_DATALESSを確認し、blockするworkerでreadせずstartDownloadingUbiquitousItem(at:)でdownload要求。Finderでfolderの**Keep Downloaded**を推奨。                                               |
| 書きかけfile／同期toolの一時名（.syncthing._.tmp、~syncthing~_、.dropbox*）                                       | 一時名はgrammar外。正式名での途中fileはauthenticationに失敗し再試行。                                                                                                                                                    |
| 「version history」やundeleteから戻ったfile                                                                       | 古いversionまたはtombstoneの復活。最新stampを優先し、保持versionより古いものはadoptしません。                                                                                                                            |
| .DS_Storeなど無関係file                                                                                           | 無視。                                                                                                                                                                                                                   |

**Atomic write。** Folderと同じvolumeにあるかst_devを比較し、可能ならlocal storage/tmp/でstageしてrename。そうでなければfolder内tmp.nosync/<device id>/を使います。iCloud Driveは.nosyncで終わるnameをuploadせず、他toolが途中tempをuploadしてもreaderは開きません。rename後は#230同様directoryをflush。起動時に自分のtmp.nosyncを掃除します。

**競合vault。** vault.dupinはexclusive createしますが、iCloudで数秒、Syncthingで数時間見えないMac同士がそれぞれvault作成する場合があります。sync toolは一方をvault.dupinに残し他方をconflict copy化します。これはgrammar外の名前を読む唯一の箇所で、各scan時rootのvaultで始まり.dupinで終わる全fileを読みます。作成から時間が経ってもheaderが複数見つかれば、vault IDの小さい方が勝ちます。

- 勝者vaultのMacが敗者headerをvault.dupinで見つけたら勝者headerに書き換え、vault.dupinが勝者を保持した後conflict copyを削除。
- 敗者Macはexport停止して勝者へ参加（passphrase modeなら入力）。同期namespaceを勝者keyで再sealし、自分のversionとして再exportしてlast-writer-wins mergeさせ、敗者vault file削除後にexport再開。
- Folder参加Macはすべてのheaderを確認して勝者へ参加し、敗者には参加しません。

<a id="when-sync-runs"></a>

## 同期の実行タイミング

Sync engineはapp process内の専用workerで動き、UI threadでもextension-host helperでも実行しません。最後のwriteから2秒後に変更recordをexportします。folderのfilesystem event（FSEvents、inotify）でimportし、5分ごとのfull scanとwake時にも実行します。full importはdevice directoryを列挙し、前回scan後にsize／modification timeが変わったfileのheaderだけを開き、勝者をlocal storeに適用します。scanは検索を止めません。

<a id="what-syncs"></a>

## 同期対象

| Data              | Namespace／mode         | 方針                                                                                                                                                                                   |
| ----------------- | ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Settings          | settings、lww           | 共有top-level keyごとにrecord（[theme]等のtableも現在のlayeringと同様ひとつのkey）。device-local keyは同期しないsettings-local。config.toml自体は同期しません。[Settings](#settings)。 |
| Snippets          | snippets、lww           | snippetごとのrecordでkeywordをkeyにします。[Snippets](#snippets)。                                                                                                                     |
| Extensions        | extensions、lww         | installed extensions list内のGit packageごとsource、ref、commit、content_hash、version、keyword、requestedを保存。grantは同期しません。[Extensions](#extensions)。                     |
| Usage history     | usage、per_device       | deviceごと1 recordでfrecency entryを記録しreaderがmerge。[使用履歴](#usage-history)。                                                                                                  |
| Clipboard history | clipboard、lww          | opt-in、既定off。clipboard history自体の有効設定とは別。[Clipboard history](#clipboard-history)。                                                                                      |
| Extension storage | ext.<package>、宣言mode | 各Macでpackageのstorage.sync scopeを許可した場合だけ。[Platform統合](#how-it-plugs-into-the-platform)。                                                                                |
| 同期しないもの    | —                       | macOS permission／TCC、extension grant、device-specific hotkey、display選択、sync設定自身、vault key以外のkeychain item、snapshot、log、cache、extensions folderの内容。               |

各namespaceには設定 → Syncのdevice-local switchがあります。syncを有効にするとsettings、snippets、extensions、usage historyはon、clipboard historyはoff。namespace offのMacはimport／exportせず、tombstone回収の参加deviceにも数えません。switchをoffにすると離脱し、再度onにすると[離脱・再参加](#leaving-and-rejoining)に従います。

<a id="settings"></a>

### Settings

各設定keyはfeature manifestで**shared**または**device-local**に分類します。未分類keyはdevice-localなので、新しいkeyが意図せず同期することはありません。device-local keyはhotkey（hotkey、selection_hotkey、[bindings]）、display設定（display、position、input_source、backdrop。local WGSL fileを参照する場合あり）、このMacでmacOS access／authorityを要求するkey（calendar、system_automation、snippet_paste、extensions、[clipboard]。Settings → PermissionsもMac単位で扱う）、auto_update（Nix Macへ継承させない）、telemetry（このMacについての選択）、[sync]、script folder等のpathです。

それ以外の[theme]、[web_searches]、web_fallbacks、keyword list、calculator、calculator_currency、show_recent、file_limit、file_demotionsなどはsharedです。

各Macの優先順位は現状どおり、config.toml（Nix base）に明記されたkeyが固定されて最優先、次にoverlay、最後にdefault。overlayはfileではなく暗号化storageに保存し、top-level keyごとのrecordにします。sharedはsettings、device-localはsettings-local（分類関数はdupin_core::config::is_shared。不明keyはdevice-local）。同期値をsettingsへ直接importするためoverlay自身のwriteとなり再度edit扱いにはなりません。Settingsは値が変わったkeyだけ保存し、値を変えないeditに新stampを付けません。layeringを2点変更します。

- **同期中はoverlayがshared keyを保持。** writable config.tomlの場合も同様です。同期有効化時にwritable config.tomlからshared keyをoverlayへ移す選択肢を表示。config.tomlに残したkeyはそのMacでlockされ同期されません。
- **baseに隠れたoverlay entryを消してもtombstoneを作らない。** baseにkeyがありoverlayにもある場合、次回saveでoverlay entryを削除するのが現在の動作です。同期時はこの削除をlocalだけに適用し、synced recordを残すため、Nix baseがthemeをlockしたMacがlockなしMacのthemeを削除しません。

<a id="snippets"></a>

### Snippets

ユーザーsnippetはconfig fileでなくsnippets namespaceへ保存します。record keyはkeywordのため、2台で同じkeywordを作ると1 recordとなり後の編集が勝ちます。keyword renameは旧recordを削除し新recordを作成。[snippets]がread-only config.tomlにあればbaseとして残り、exportせず同keywordの同期snippetより優先。sync有効化時、writable config.tomlまたはSettings overlay内snippetをnamespaceへ移す選択肢を一度提示し、残したsnippetは同期しません。namespaceはkeywordごとに{ keyword, name, text }を持ちます。hostはsync前mode off、sync有効時lwwで開きます。同梱Snippets packageだけがactivation必須snippets: ["write"] scope経由で到達し、storageを直接読みません。

<a id="extensions"></a>

### Extensions

Installed extensions listはlocal storageにpackage名ごとのupsert recordを保持します。Git sourceはextensions namespace（syncまでoff、後にlww）、folder sourceは同期しないextensions-localです。Grantは同期しないextension-grantsです。全て稼働launcherが所有し、dupin extはlauncher稼働中にcontrol socketから依頼します。dupin extによるGit package install／update／removeはrecordを書きます。他Macではengineがlocked commitをfetchしcontent hashを確認して、dupin ext syncと同様に配置します。package codeは実行しません。到着packageは**grantなし・無効**で、Settings → Extensionsに「Installed from <device>」と表示し、有効化時にこのMacで要求scopeすべてを尋ねます。他MacでのupdateでこのMacのcodeを勝手に切り替えません。新commitをfetch／検査しても承認revisionを実行し続け、「Update from <device>」と表示。こちらで承認すると新commitへ切替え、local du pin ext update同様にscopeを調整。継続scopeのgrant維持、削除scope取消、追加scopeは同意待ちです。grantはinstallと承認revisionに紐付き、同期updateはこのMacでのユーザー操作ではありません。他Macでremoveするとこちらのpackageとgrantも削除し通知。

Folder source packageはpathが別Macで意味を持たないため同期しません。Nix宣言packageはinstalled list外で同期されません。同期package名がNix packageと一致するMacでは無視して通知します。Settings → Syncで**Install extensions added on other Macs**をoffにできます。record同期は継続し、手動install用に一覧表示します。

<a id="usage-history"></a>

### 使用履歴

history.jsonをlocal storeのusage namespaceへ移すため、保存時も暗号化します。以前history.jsonがあると表示しなかったwelcome画面はusage namespaceの有無を見ます。

deviceごとにdevice IDをkeyとする1 recordを書き、自身のitem別count、最新visit、queryで最後に選択した時刻を保持。sync初回有効時はlocal履歴全体がそのdeviceのlogです。rankingは既にその履歴に依存します。以前のIDにusage recordがfolder内にある状態で新IDを発行したMac（clone、restore、conflict copy後のID再発行）は新しい空logで開始します。引き継いだvisitは旧IDのrecordに既にあり、そのdeviceをretireしてlive deviceへ統合するまでmergeに残るためです。deviceは5分ごと、およびDupin終了時にrecordを更新。rankingは全device recordのmergeでcountは加算、queryの最新選択は全device中の最新、visitはitemごとの最新10件のunion、最も頻繁な500 itemを保持。

home以下のpathを持つitem IDは~からの相対pathで保存。mergeはfilesystemへアクセスしません。他Mac由来itemはlocal sourceが同itemを返した時だけrankingへ影響し、別Macのpathを確認したりmacOS privacy promptを起こしたりしません。

<a id="clipboard-history"></a>

### Clipboard history

Clipboard syncは独立switchの**Sync clipboard history**で、既定off。設定 → Syncにあり、clipboard history自体がonの時だけ表示。onにした後のcopyだけexportし、clipboard historyもon後のcopyだけ記録します。非表示、transient、auto-generated、ignored-app規則は記録前に適用するため除外copyは保存も同期もしません。

Clipboard syncにより約束が変わります。現状clipboard historyは同梱clipboard-history packageのnamespace内でMacのみ暗号化保存します。sync時はfolderにも保存され他Macから見えます。switch有効化時にその旨を示し、出荷時にdocs/features/clipboard.mdを更新します。offならこのMacにのみ保存。

**Sync clipboard history**またはclipboard history自体をoffにすると、このMacのcopyを撤回します。書き込んだclipboard recordをcontentなしのtombstoneへ置き換え、他Macのentryも削除。自recordだけが参照したblobとlocal clipboard namespaceも削除します。他Macのcopyは残ります。その後[namespaceを離脱](#leaving-and-rejoining)。

- **Text**は同期。各entryはrandom key IDを持ち、seal bodyにtextのkeyed equality hashを含めます。同じtextは最新entryだけ表示され、2台で同じ文字列をcopyすると一つにまとまり上位へ移動。再copy時は新recordを作り、自分の古いrecordをsupersedeとして削除。folder filenameから同じtextかどうかは分かりません。
- **File**は参照情報だけを同期。home-relative path、表示名、size、modification timeのみで内容は送りません。rowには「On <device>」と表示しfilesystemには触れません。Enterした時だけpathを解決し、同sizeのfileがあればfileをcopy、なければpath文字列をcopy。import／表示時に他Macのpathを検査せず、macOS privacy promptを起こしません。
- **Image**はclipboard historyが記録対応した後、追加switchの**Include images**がonの時だけ同期（既定off）。1件8 MiBまで。超過imageはcopyしたMacに残ります。imageはblobなので同じscreenshotを複数回copyしても1つだけ保存。
- **Rich text**はclipboard historyが記録するまで対象外。記録後はimage同様に扱います。

<a id="how-it-plugs-into-the-platform"></a>

## Platformへの統合

同期は新crate dupin-syncのhost serviceで、dupin-storageに依存しOS依存はありません。platform adapterはvault key provider（Keychain／file）、filesystem event、iCloud download requestを提供します。namespace ownerがopen時にsync modeを選びます。ownerにfolder、device directory、stampは見えません。読み取り専用fieldで勝者versionを書いたdeviceを示し、per_device modeでは全device recordを見せます。

組み込み機能はnamespaceを直接openします。extensionはbrokerのstorage capability（#230）経由でのみaccessし、syncは別scopeです。

```json
"capabilities": {
	"storage": { "sync": true }
}
```

- sync指定がなければnamespace mode off。指定時、installed extension listはrequestedにstorage:syncを記録し、このMacでユーザーが許可した後だけnamespaceを同期します。grantは各Macで再同意。consentはextension保存dataが暗号化されてsync folderとユーザーの他Macへcopyされると説明します。
- namespace名はinstallation IDでなくpackageのlock sourceと名前から作るため、2台の同packageは同namespaceを使います。Folder source／Nix packageは移植可能なidentityがなくstorage:syncを許可できません。
- scope revoke時に即時import／export停止し、deviceはnamespaceを離脱。他Macがadopt後にfolder内fileを削除します（[離脱と再参加](#leaving-and-rejoining)）。他MacのdataはそのMacもrevokeするかpackageを削除するまで残ります。
- extension merge modeはlww。per_deviceはextension需要が出るまでbuilt-in用に維持。

<a id="required-changes-to-dupin-storage"></a>

## dupin-storageの必須変更

#230のstorage formatを変更します。#230またはデータ書き込みrelease前に反映すれば、後のsync時にdevice keyからvault keyへ再sealするだけでformat migration不要です。

1. **Format version 2**とHKDF salt dupin-storage v2。
2. **Record identityを安定した128-bit key IDにしversionと分離。** 現状IDは作成時刻(millis, seq)で、各putが新recordを作ります。owner指定logical keyからupsertするput(key, …)を追加し、namespace name keyからkey IDを作ります。keyなしならrandom ID。local fileはrecords/<key id>.recに勝者versionを格納。
3. **全recordにseal済みversion header。** stamp（hybrid logical clock＋origin device ID）、created_at（wall milliseconds、update間で維持）、deleted、blob list。list順は(stamp,key id)、before cursorも同pair。順序には時計巻き戻し対応のhybrid clockを使い、created_atはlocal-only namespaceのage limitに使います。
4. **Associated dataはpathでなくidentityを束縛。** format version、kind、key source（device keyまたはvault ID／epoch）、namespace ID、origin device ID、record key ID。blobにはblob hash。同bytesはrecords/とns/<namespace id>/<device id>/両方で開けます。他namespace／keyへ移すと#230同様open失敗。
5. **Key derivationにkey sourceを含める。** namespace keyはdevice data keyかvault keyから導出しinfo stringにsource、vault ID、epochを含めます。blob nonce key／name keyを追加。
6. **Blob nonceを決定的に生成。** HMAC(blob nonce key, blob hash)の先頭24 byte。record fileは常に1 deviceだけが書くのでfresh random nonce。
7. **Tombstone。** deleteはunlinkでなくtombstone versionを書く。local-only namespaceはwrite durable後すぐtombstone破棄し従来挙動を維持。同期namespaceは上記規則で保持。Clear History用予約clear markerも追加。
8. **Key tagとkey sourceごとのkey check。** record／blob／key.checkの先頭に暗号化key（device keyまたはvault ID／epoch）のplaintext tag。associated dataにも含め改ざん不可。fileはtag記載keyでopenできず、そのkeyのkey.checkも開けない場合のみdamage扱い。Macが持つ別key（device key／旧epoch）tagのfileは再sealし削除せず、持たないkeyならskip。device keyからvault key、勝者vault、新epochへの途中再seal停止でnamespaceに複数keyのfileが混在しても次回openで失いません。key.checkはdevice-localで非同期。folder側checkはvault.dupinと各descriptor。
9. **同期namespaceでは確信なしに削除しない。** blob missing recordは削除せずpending保持。importでopen失敗したfileはskipし削除しない。local-only namespaceのdamage handlingは#230どおり。
10. **Namespace ID。** folder名はname keyで変換したnamespace名。同期folderからfeature／extension名を隠します。local storage/<namespace>/は通常名を維持。
11. **Namespaceごとのitem size上限。** 最大64 MiB。local上限512 MiB未満で、巨大blobがconsumer syncを止めないようにします。
12. **Store全体state file。** storage.keyの隣のstorage.stateをdevice data keyでseal。namespaceでなくdeviceに属するhybrid clock、hardware hash付きdevice IDとprevious ID、namespaceごとの離脱stamp、最終scan情報を保持。storage/下は引き続きnamespaceのみ。

<a id="threat-model"></a>

## Threat model

**資産:** 最も機密性の高いclipboard history、secretを含み得るsnippets、習慣を示すusage history／query、settings、extension list。

**保護するもの**

- sync provider、folder read権限者、folder backupから内容、namespace名、logical keyを隠します。vault keyなしではciphertextとvault.dupinのwrapped keyのみです。
- folder write権限者による改ざんは検出されます。変更、切り詰め、移動fileはopen失敗しskip。
- passphrase wrapped vault keyのoffline推測耐性はpassphraseとArgon2id parameterの強さに依存。
- iCloud KeychainではiCloud DriveのAdvanced Data Protectionの有効／無効に関係なく、vault keyをKeychain自身のend-to-end暗号化で保護。

**保護しないもの**

- **Metadata:** device数、namespace／deviceごとのrecord／blob数とsize、file変更時刻。blob同一性も見えます。
- **Availability:** folder管理者はfileを削除／保留し同期停止可能。
- **Rollback:** folder write権限者が本物の古いversionを戻す可能性。Macは一度見たversionより古いものを採らないため、影響はまだ新versionを見ていないMac（新規参加等）だけ。
- **Vault keyを持つdevice:** 全dataを読め、任意deviceが書いたようにrecordを書けます。deviceごとの署名はありません。同一所有者のMacであり侵害Macはkeyも持つためです。
- **紛失Mac:** removeでdirectory読込は止められますが既同期dataは保持しています。Settings → Syncの**Rotate Vault Key**でepoch n+1の新random keyを作り旧keyでwrapせず、紛失Macを締め出します。
  - iCloud Keychainでは新しい同期item vault-<vault id>-<n+1>で共有し、先に紛失MacをApple Accountから削除します。
  - passphrase modeではrotation Macが新passphraseを要求し、新epoch／wrapped keyでvault.dupinを書き換えます。他Macは新epochを検出してpassphraseを要求。
  - 各Macは同期namespaceと自身のfolder fileを再sealするまでepoch n local copyを保持し完了後削除。同期epoch n itemは全device descriptorがn+1を示してから削除し、即時全Macへ影響するのを防ぎます。新keyをまだ持たないMacはlocal動作を続けexportしません。
  - 紛失Macはrotation前dataを読めます。
- #230のlocal storage同様、同Mac上の同一user codeからのアクセス。

<a id="failure-modes"></a>

## 失敗ケース

| 失敗                                             | 結果                                                                                                                                                               |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Folder欠落、未mount、offline                     | local使用を継続。Settings → SyncにFolder unavailableと表示しevent／5分ごとに再試行。local dataを削除しません。                                                     |
| iCloudがfileをevict                              | 未着扱いでdownload要求。local dataに影響なし。                                                                                                                     |
| Vault key利用不可（iCloud Keychain off／未同期） | 参加Macは参加せずvault.dupinにbackup passphraseがあれば要求。参加済みMacはlocal copyを保持するため同期item喪失でlocal dataを失いません。                           |
| Passphrase不一致                                 | 何も変更せず拒否。脅威となる攻撃者はofflineのため試行回数制限なし。                                                                                                |
| 全Macでvault key喪失、passphrase backupなし      | vaultを開けません。各Macはlocal copyを保持し新vault開始可能。旧folder内容は読めず、Start Overで削除。                                                              |
| 同時にvaultを2つ作成                             | 競合発見時はvault IDが小さい方を採用しheader書き換え。敗者Macは参加、再seal、再export。                                                                            |
| Clone Macが他deviceとして書く                    | hardware hash不一致、自device directoryのconflict copy、または自分で書かずadoptもしないversionを見つけたら新device ID発行し再export。旧ID directoryは元Macのもの。 |
| Clockずれ                                        | 5分超の未来versionを保留し他Mac clock／age limitへの影響を防ぐ。Settingsに該当device表示。時計修正後に再stampして適用。                                            |
| 30日超offline                                    | deviceがackするまでtombstone維持。removeまたはnamespace offなら回収可能。復帰時に再参加し不在中に削除されたdataをdrop。                                            |
| Folder容量不足／quota超過                        | write失敗後に再試行。namespace sync limit超過時はexport停止しSettingsに表示。                                                                                      |
| Folderに未知の新format                           | 古いDupinは理解可能versionだけ読みexport停止、Settingsでupdateを案内。                                                                                             |

<a id="rollout"></a>

## Rollout

1. #230またはrelease data保存前に[format変更](#required-changes-to-dupin-storage)。
2. history.jsonをusage namespace、snippetsをlocal snippets namespaceへ移し、docs/features/settings.mdのwelcome判定を更新。**Snippets完了:** launcher／Settingsで追加したsnippetをkeywordごとにlocal namespaceへ保存しconfig.toml項目と併存、同keywordではconfig.tomlを優先。Settings／launcherはread-only config.tomlを書き換えません。未releaseで移行dataもありません。**Usage history完了:** usage namespaceはdeviceごとのrecordを保持し、history.jsonを一度移行。namespace存在時はwelcomeをskip。
3. Folder layout、hybrid clock／drift上限、import／export、tombstone／ack、離脱／再参加、保持期間、sync tool残存file対応を持つdupin-syncを追加。file順序入替、遅延、重複、切り詰め、conflict copy／placeholder、clockずれ、namespace off／on、retire、再seal中断を起こす決定論的multi-device simulationをtestし、全device収束、削除data不復活、live data喪失なしを確認。**完了。ただしkey rotation（epoch 1以降未作成）とiCloud placeholder download要求（platform hook未提供）は除く。** dupin-storageはvault key下のnamespaceを開き、保持key間で再sealし、同期namespaceのtombstone、clear marker、pending recordを保持。他device versionはstampが新しい時だけimport。testは各device別storeを同一machineのfolderで共有し、改ざん／切断／garbage／再生file、folder内link、conflict copy、clockずれ、leave／rejoin／retire、data directory clone、競合vault、編集／削除／切断／copy／数週間の時刻移動を含むrandom interleavingを検証し、収束します。
4. まず全buildで使えるpassphrase vault、次にaccess group entitlement付きbuild向け同期Keychain itemを追加。dupin sync init|join|status|remove-device|rotateと--json。**Vault／CLI完了。ただしrotate除く。** CLIはdupin sync status|now|on|join|off|remove-deviceと--json。設計のinitに相当するvault作成はon。稼働launcherのsync workerがvault／engineを所有し、CLIはそこへ通信。passphrase modeと、keychain-access-groups entitlementを持つ場合のiCloud Keychain（dupin-mac::keychain::ICloudKeychain::available）に対応。release buildにはentitlementがなくpassphraseを使います。このMacのlocal copyはVaultKeychainによるvault-<vault id>-<epoch>.local。vault.keyはLinux移植待ち。

   **Settings → Sync完了:** iCloud Driveまたは選択folderでTurn On Sync。生成passphraseは一度だけ表示するか、ユーザー指定をsecure promptで2度入力。Join…はsecure prompt passphraseまたはiCloud Keychain。status、last sync、Sync Now、他Mac一覧とRemove This Mac、問題表示、Turn Offを提供。welcome最終stepで案内するが質問しません。Rune text fieldにsecure modeがないためpassphraseは常にAppKit NSSecureTextField alertで入力しSettings windowへ入力しません。

5. shared／device-local分類とlayering変更を伴うsettings同期。**一部完了:** read-only config.toml上のSettings overlay（settings namespace、dupin_core::config::is_shared）はregistry経由で同期し、変更pass後settings workerがlayerを再読込。未完了はwritable config.toml時もshared keyをoverlayに持たせ、そのMacの設定も同期すること。**Local部分完了:** read-only config.toml上overlayはsettings／settings-local namespaceで保持しis_sharedで分類、settings.tomlは作りません。launcher settings workerが両方を所有し他processはlauncher経由（ConfigOverlay）で参照。
6. snippetとextension recordを同期しMacごとにreinstall。**Snippets完了。** 同期対象built-in namespaceは一つのregistry（crate::synced）経由で開き、sync中vault key、非同期時data keyでseal。ownerがstoreを登録しsync on／off時に開き直し、他Mac version import後に再読込。**Extensions local部分完了:** installed listはGit packageのextensions、folder packageのextensions-localにpackageごとrecord。grantはextension-grantsにpackageごとrecord。unreleased appなのでextensions.lock／grants.tomlなし、移行対象なし。launcherが全て管理しdupin extは稼働中control socket経由。extensionsをlwwにしrecord同期／Mac別reinstallは未完了。
7. Usage historyを同期。**完了:** per_device、device ID keyで各device 1 record。rankingで全recordをmerge（count加算、query最新選択、各item最新10 visitsのunion、frecent上位500）。home pathは相対化。最低IDの残存Macがretired Mac recordを自分に統合。各pick時にlocal recordを書き、他namespace同様最後のwriteから2秒後export。folder FSEventsがquiet後0.5秒でimport開始。wakeは5分pass以外のtriggerとして未実装。

   **Usage history、snippets、settings switch完了:** [sync] usage／snippets／settingsは既定on、Settings → Syncに表示。off namespaceはdata key下で開き、[離脱と再参加](#leaving-and-rejoining)に従って離脱。

8. textとfile参照のopt-in clipboard sync、次にimageを実装し、docs/features/clipboard.mdのdisk保存に関する説明を更新。
9. consent付きstorage.syncをextensionへ追加。**完了。** scopeはstorage:sync、manifestはstorage.sync: true。namespaceのlocal directoryはinstallation名で維持し、同期名ext-s-<Git sourceとpackage nameのhash>を使いkey／folder名を導出（Storage::open_synced_as）。grant前保存dataも再sealで移動。bridgeはgrantがありpackageがGit sourceの間だけsynced open。hostのsynced::ExtensionSyncはvault下にopen／registerし、sync on／off時に再open、grant revoke時にnamespaceからleave。

LinuxでSyncthing／Dropbox folderを使うtest suite実行は保留中Linux portを待ち、現時点で予定なし。

<a id="decisions-made-while-building"></a>

## 実装時に決めたこと

設計で選択肢が残った項目は、より制限的な側を採用します。

- **KDF parameterの上限。** Argon2idは下限に加えm=1 GiB、t=16、p=16超を参加時に拒否し、改ざんheaderが無制限memory／数分の処理を要求するのを防ぎます。algorithmはArgon2id v1.3必須。未知field付きheaderも無視せず拒否し、将来formatでheader byteを更新。
- **iCloud Keychain modeでもpassphrase backupを常に作成。** DupinはKeychainがonか判定できないため、同期itemで作成するvaultもpassphraseでwrapします。backupなしmodeは作りません。
- **data directoryを内包するfolderも拒否。** 内側だけでなく、syncでsettings.tomlやlocal storeをfolderに入れないためです。SMB、AFP、WebDAV、CIFS、FTP mountを拒否。NFSはoverride時だけ許可。
- **folder内pathをlink経由で追跡しない。** directory／fileをO_NOFOLLOW付きで各componentごとopen。read時linkはskipし、書き込み先linkは置換し、link自体を削除します。自directoryがlinkに置換されたdeviceは別場所へ書かずexport失敗。
- **writeは常にfolder内tmp.nosync/<device id>/へstage。** folderと同volumeのstorage/tmp/がある場合でも使いません。他toolがstaged fileをuploadすることがありますがreaderは参照しません。
- **vault作成Macは検査済みpassphraseを必要とする。** 生成かユーザー設定passphraseを検証。既存vault unlockに入力するpassphraseは強度評価しません。
- **他deviceに影響するdescriptor変更**（namespace、leaving、adopted、retired）は即時write。seen_at／ackだけの変更は1分ごとの更新を待ちます。
- **参加済みMacの情報をsync.jsonに保存。** storage root隣でvault ID、key epoch、folderを保持し、[sync] folderには保存しません。folderを選択するsync workerがUI save pathなしでsettings.tomlを書けないためです。Home Manager指定のconfig.toml [sync] folderはfolder選択として優先。
- **Syncをoffにすると**Macの同期namespaceを即座にdevice keyで再sealし、[離脱と再参加](#leaving-and-rejoining)通りfolder内へ残します。他Macがいない場合も後から参加するMac向けにfileは残り、離脱処理はすぐ完了。
- **upsert recordはseal header内にlogical keyを保持。** 再sealで新key由来のkey IDへ移せます。format変更でなくoptional header fieldを追加。

<a id="open-questions"></a>

## 未解決の問い

- Release buildにkeychain-access-groups entitlement／provisioning profileを付けてiCloud Keychain modeを使うか、それともpassphraseを標準にするか。
- Tombstone 30日、inactive device 90日、未参照blob 7日は、所有者のMacがofflineになる頻度に適切か。
- iCloud Driveはnamespace内の小file数千件を処理できるか。遅ければone-writer規則を保ちつつdeviceごとのsegment fileにまとめるか。
- Nix宣言extensionにportable identity（moduleのoptional source等）を与えてstorage同期を許可するか。
- script commandとそのfolderも同期するか。user authorityで実行されるため別途同意が必要です。
