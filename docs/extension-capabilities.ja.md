# 拡張機能の機能：files と exec

`dupin-host-services` は、[拡張機能プラットフォームの設計](./design/extension-platform.md#capabilities-and-consent)にある `files` と `exec` の機能をホスト側で実装します。ゲストは `dupin` module の `files` と `exec` から、[broker bridge](./capability-broker.md#the-broker-bridge)経由でアクセスします。bridge はインストール時の許可を確認してから機能を呼び出し、同意、保存、取り消し、実行時の確認を担当します。`files` の各 scope は Settings で選んだパス、または manifest に記載されたパスに結び付けます。`exec` の各 profile は宣言をもとに作成します。`{input}` placeholder は1行のテキスト入力として扱い、実行するプログラムは Settings で選ぶか manifest に指定します。この crate が同意を求めたり、許可を保存したり、macOS のアクセス許可を要求したりすることはありません。どちらの機能もユーザー自身の権限で動作するため、同意画面には各 scope や profile の `describe()` の内容をそのまま表示します。

## files

許可では、manifest の scope 名を、ユーザーが選んだファイルまたはフォルダーに結び付けます。あるいは `path` で manifest に記載されたパスに結び付けます。パスは絶対パス、または `~/` 以下のパスです。`~/` のパスは scope を許可するときに bridge がホームフォルダー内の絶対パスに解決し、どちらの場合も許可には絶対パスを記録します。フォルダーを指定する scope がまだ未決定で、そのフォルダーが存在しない場合は、同意を求めず `not-found` を返します。`files.root(scope)` は許可された scope に結び付くパスを返します。ユーザーが対象を選んだため、Dupin は選択時にシンボリックリンクを一度だけ解決します。

フォルダー scope はフォルダーの device と inode を記録します。ファイル scope は親フォルダーとファイル名を記録するため、エディターがアトミックに保存しても許可を使い続けられます。フォルダーが後から移動、削除、置き換えられた場合（シンボリックリンクへの置き換えを含む）、再び選択するまで操作を失敗させます。

拡張機能は読み取りと一覧表示だけできます。書き込みはできません。パスは scope からの相対パスで、区切りには `/` を使います。Dupin はディスクに触れる前に `..`、絶対パス、NUL、255 byte を超える名前、4 KiB を超えるパス、64階層を超えるパスを拒否します。scope のフォルダー descriptor から `O_NOFOLLOW` を使って一つずつ開きます。scope 内を指すものも含め、パス上のシンボリックリンクをたどりません。一覧にはシンボリックリンク、FIFO、device も表示しますが、handle は付けません。読み取りは通常ファイルのみ受け付け、FIFO が worker を停止させないよう non-blocking で開きます。

パスをたどる2つの処理の間に、構成要素が置き換わる可能性があります。これを検出するため、Dupin は読み取り前に、開いた各 descriptor と、親の中にある同名の entry を照合します。scope 外へ移動されていた場合は `Escaped` を返します。照合後に変更があっても、照合時点で scope 内にあったファイルのデータだけを対象にします。

| 操作   | 上限                                                                                                                        |
| ------ | --------------------------------------------------------------------------------------------------------------------------- |
| `read` | 先頭から `limit` byte。最大4 MiB、初期値256 KiB。結果にファイルサイズと切り詰められたかどうかを含めます                     |
| `list` | 最大 `limit` 件。最大1,000件、初期値200件。file system が返した順に取得してから名前順に並べます。切り詰めた場合は通知します |

結果はパスの代わりに `3.1f` のような不透明な handle を含みます。handle は発行したインストールの table 内でのみ有効です。また、entry の device と inode が同じ間だけ使えます。ファイルが置き換えられると `StaleHandle` を返します。scope の許可を取り消すか、再選択すると handle を無効にします。table には最大4,096件の handle を保持し、古いものから削除します。Open や Quick Look のようなホストアクションは `Files::open` で handle を解決します。パスをたどって検査し直し、descriptor とその path を返します。

## exec

profile は、名前、target、引数の template、型付き入力、オプションを結び付けます。ユーザーが target を選んで profile を許可し、ゲストは入力値だけを渡します。

- **Target：** ユーザーが選んだ executable の絶対パス、または許可時に選択せず使用できるよう manifest の `program` に記載したプログラムです。`@script:<filename>` を指定すると、scripts フォルダーにインストール済みの[スクリプトコマンド](./features/scripts.md)を使います。
- **Template：** 各要素が argv の1項目になります。`{name}` は入力値に置き換わります。`--count={count}` のように固定文字列の prefix／suffix と組み合わせられます。1要素につき placeholder は最大1つです。`{{` と `}}` で波括弧そのものを記述します。値のない任意入力は、その要素全体を削除します。そのため、`-o` などの直後に任意入力を単独の要素として置くと、次の要素が option に渡る可能性があります。代わりに `--output={out}` または `-o{out}` と書いてください。宣言した入力はすべて template に含める必要があります。固定文字列、prefix、suffix、選択肢、target、作業フォルダーには、制御文字、改行区切り文字、bidi override などの不可視な書式制御文字を含められません。同意文を偽装したり並べ替えたりできないようにするためです。
- **Inputs：** `Text` は最大16 KiB の byte 上限を持ち、制御文字を拒否します。改行は明示的に許可できます。`Integer` は両端を含む範囲を持ち、`Choice` は列挙された文字列だけを受け付けます。引数の先頭に置く Text は、`option_like` と宣言するか、template 内で固定の `--` の後ろに配置しない限り `-` で始められません。値が option として解釈されるのを防ぐためです。同じ位置にある負の `Integer` も拒否します。不明な値、必須値の不足、型違いの値は拒否します。生成する argv は最大64項目、64 KiB です。
- **Options：** 作業フォルダー（初期値はホームフォルダー）、最大5分の timeout（初期値30秒）、各 stream の最大1 MiB の出力上限（初期値64 KiB または宣言の `outputBytes`）、`return_output`、`ssh_agent` を指定します。bridge はコマンドを実行する呼び出しの残り時間から0.25秒を引いて timeout を設定します。呼び出し全体の deadline に達する前にコマンドを timeout で終了させるためです。
- **Background：** 通常はユーザーが選んだアクションからのみ profile を実行できます。manifest で `background` を宣言すると、broker が scope に記録します。この profile を許可すると、ユーザーが入力中の `items` 呼び出しや event handler から実行される可能性があります。同意画面でもそのことを伝えます。

Dupin は shell を介さず argv を直接実行します。そのため、値に含まれる引用符、`$(…)`、glob、`;`、redirect は通常の文字として扱います。実行ファイルの target には `PATH=/usr/bin:/bin:/usr/sbin:/sbin` と `HOME`、`TMPDIR`、`LANG`、`USER` だけを渡します。profile で `"sshAgent": true`（`ssh_agent`）を宣言した場合は Dupin の `SSH_AUTH_SOCK` も渡します。拡張機能に鍵を見せず、`ssh` などのプログラムが SSH agent 内の鍵を使えるようにするためです。同意画面にも表示します。この宣言がない profile の許可は、後から追加した revision には適用されません。

script target は Dupin の環境で実行するため `ssh_agent` を要求できません。script catalog が filename から target を解決し、生成した値を script の宣言済み引数と照合します。その後、ランチャーから実行するときと同じように、ホームフォルダーと Dupin の環境を使います。script target に作業フォルダーは指定できません。

どちらの target も stdin を閉じ、Dupin が所有する process group で script runner を通じて実行します。timeout またはキャンセル時に group へ TERM を送り、leader が終了したとき、または2秒後に KILL を送ります。leader が終了した後に group 内にプロセスが残っていれば停止します。Dupin 終了時にはすべての group を停止し、その方法で終了させたコマンドには Dupin が終了することを報告します。拡張機能コマンドは最大4件まで同時実行でき、8件分の script slot とは別枠です。Script Output には表示しません。コマンドの完了まで broker worker は呼び出し中のままになります。

許可に `return_output` がなければ、Dupin は stdout と stderr を破棄し、ゲストに終了結果（code、signal、timeout、cancel）のみを伝えます。`return_output` があれば、各 stream を出力上限まで lossy UTF-8 として返し、切り詰めた場合は flag を付けます。`Profile::describe()` は、プログラムと各引数の入力型、複数行入力や option としての使用可否、作業フォルダーと環境を説明します。また、コマンドがユーザーと同じ全権限で実行され、独自の認証情報、設定、hook を使えること、timeout、拡張機能に返す出力も記載します。
