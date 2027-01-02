<!-- english: 8f861a645ebc -->
# リスト

行が追加、削除、リサイズされても、読んでいる位置を保つ長いリストについて説明します。

[履歴の例](../../examples/counter/src/lib.rs)は、100,000 件のメッセージのリストを、バインドした入力欄の隣に置きます。リストは、レコードと、一意な `u64` のキーの索引を持ちます。各プラットフォームは、行を実際に作るときに要求します。String か静的な文字列スライスを返すと、再利用されるネイティブのラベルに直接書き込みます。操作できるコントロールのツリーには、View を返します。レンダラーは複数回実行されることがあるので、構築中にリストのデータを変えてはいけません。

%%code 1%%

届くメッセージには `.follow_end(Follow::WhenAtEnd)` を使います。ユーザーが下書きを送ったときは、会話の途中を見ていてもそれが見えるように、`handle.append_with_follow([message], Follow::Always)?` を呼びます。ネイティブのアダプタは、1 回の挿入と移動先のオフセットを受け取ります。次の普通の `append` は、リストの元の方針に従います。`Follow::Never` は現在の位置を保ち、これが既定です。

ビューポートの既定は 300 × 192 論理単位です。最初の寸法は `.min_width()` と `.min_height()` で設定します。行の高さは 48 から始まります。既存と追加のレコードの最初の高さを変えるには、`.key(...)` と `.render(...)` の間に `.row_height(76)` を置きます。後から測った高さは `set_height(key, height)` で適用します。ハンドルが持つのは弱参照です。最初のキーの重複をエラーとして扱うには、`try_render` を使います。

| やりたいこと | リストのハンドル |
| --- | --- |
| ページを読み込む | `prepend(items)`、`append(items)` |
| 自分が送ったメッセージを、1 回の更新で追加して見せる | `append_with_follow(items, Follow::Always)` |
| キーの隣に挿入する | `insert_before(key, items)`、`insert_after(key, items)` |
| 既存のレコードを編集する | 同じキーで `replace(key, item)` |
| 測った高さを保ったまま行を並べ替える | `move_before(key, target)`、`move_after(key, target)` |
| レコードを削除する、リストを空にする | `remove(key)` は項目を返し、`clear()` はすべて削除する |
| 移動する | `scroll_to_start()`、`scroll_to_key(key)`、`scroll_to_end()` |

## 引っ張って更新

`.refresh(refreshing, load)` を使うと、[スクロールビュー](scrolling.md#pull-to-load-again)と同じように、リストを下に引っ張って更新できます。引っ張ると `load` が実行され、`refreshing` が true の間、プラットフォームの更新中の表示が出ます。

%%code 2%%

このジェスチャーがあるのは iOS と Android です。デスクトップとブラウザにはなく、`load` は呼ばれません。

## セクション

リストには、高さの違う複数の種類の行を入れられます。セクションの見出しを行と同じデータに入れ、種類ごとに描き分けてください。

%%code 3%%

キーは、見出しも含めてリスト全体で一意にします。`.into_node()` を使うと、2 種類の行が 1 つの型になります。見出しは行と一緒にスクロールし、リストの上端に留まりません。

独自のリストアダプタの作者へ: `Change::Append.follow` の型が `Follow` になりました。行を適用するのと同じ更新の中で、`Never`、`WhenAtEnd`、`Always` を処理してください。`WhenAtEnd` では、挿入前のビューポートの位置を使います。

挿入は、イテレータの順序を保ちます。基準のキーがない場合や、入ってくるキーが重複している場合は、操作全体が失敗します。レコードを今と同じ場所に移動しても、ネイティブの更新は送られません。端への挿入には、対応するページの操作が使われます。

既定では、最初に見えているレコードと、その中でのオフセットが保たれます。そのレコードを移動すると、表示も付いていきます。削除すると、次のレコードが上端に現れます（リストの端の制限には従います）。スクロール位置を固定したいなら、`.preserve_scroll_position(false)` を設定します。追加したときに末尾へ追従するのは、明示的に有効にしていて、すでに末尾が見えていた場合だけです。セルはネイティブ側で再利用され、ローカルの状態が失われることがあるので、長く残す編集内容はモデルに置いてください。[編集のシナリオ](../../scripts/layout/README.md#edit-rows-in-place)を参照してください。

| ターゲット | アダプタ | 例または検査の実行方法 |
| --- | --- | --- |
| macOS | NSScrollView の中の NSCollectionView | `cargo run --locked -p counter-native --example appkit_history` |
| iOS と iPadOS | UICollectionView | 付属の Xcode アプリを `-history` で起動します。シミュレータのプローブ `uikit_input` も履歴を試します。 |
| Android | LinearLayoutManager を使う AndroidX RecyclerView | CounterActivity を `--es screen history` で起動するか、デバッグ APK に対して `python3 examples/counter/hosts/android/check.py emulator-5554 --history` を実行します。 |
| Windows | ScrollViewer の中の WinUI ItemsRepeater | 操作できるデスクトップで、WinUI の例を `--history --check` で実行します。 |
| Web | DOM を使い回すブラウザのスクロールコンテナ | [履歴の画面](http://127.0.0.1:4173/#history)を開きます。ブラウザのテストでは、IME の変換と、繰り返しの破棄を試します。 |

Apple 向けのビルドは、Swift のコレクションアダプタを Cargo でコンパイルします。Android の例は、どちらのバリアントにも、キットの Kotlin アダプタと RecyclerView を含みます。Windows では、Rust で作った画面をマウントする前に、C# のリピーターのファクトリをディスパッチャに入れます。これらのリストは、ネイティブのビューの経路を使います。もう一方のコマンドをパックして送るホストでは、Rust の行のクロージャを使えません。

共通の仕様は `cargo test --locked -p rnkit-list` で、Rust のデータ操作は `cargo run --locked --release -p rnkit-list --example measure` で確かめます。macOS では、`RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` が、ハンドルを通した同期のラベル書き込みと、AppKit の直接の呼び出しを比べます。どちらの時間にも、後で行われる描画は含みません。Grow アクションは、遅れて起きる高さの変化を再現します。ダウンロードとデコードの検査は、[ネットワークの画像](images.md#network-images)にあります。デバイスでのフレーム時間の計測は、別に行う必要があります。

## 操作できる行

[カードの例](../../examples/counter/src/lib.rs)は、2 つのラベルと 1 つのボタンを持つ、再利用できるコンポーネントを作ります。行は、スタックを直接返すこともできます。

%%code 4%%

- 配置、スクロール、再利用は、プラットフォームが行います。ホストは、要求されたセルごとに独立したコンポーネントのツリーをマウントします。プラットフォームは、ビューポートの外のセルをキャッシュに残すことがあります。
- ローカルの `state` と `updater()` は、行の割り当てが外れると無効になります。残したい選択状態は、項目の変わらないキーと一緒に画面側に保存してください。`model_by` の項目はルートの寿命の間ずっと残るので、大きなフィードではよく考えて使います。最後の利用者と一緒に消えてよい共有の値には、`scoped_model_by` を使います。
- よく変わるフィールドには、リアクティブなプロパティを使います。既存のコントロールがそのまま更新されます。`handle.replace(key, value)` は、その項目が実際に作られていれば、中身を組み立て直します。レコードを挿入すると、見えている行を OS がもう一度要求することもあります。行の高さは自動では変わりません。中身の大きさが変わったら、`set_height` を呼んでください。
- 例を実行するには、`RNKIT_CARDS=1 cargo run --locked -p counter-native --example appkit_history`、iOS の起動引数 `-cards`、Android の `--es screen cards`、WinUI の `--cards --check`、または [Web の例](http://127.0.0.1:4173/#cards)を使います。Android のデバッグプローブは `--cards` を受け付けます。
- 寿命、状態、破棄の検査は、`cargo test --locked -p rust-native-kit --test rows` で実行します。macOS では、`RNKIT_CARDS=1 RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` が、ラベルへの直接の書き込み、状態の更新、行全体の差し替えの時間を測ります。これらは UI スレッドでの同期のコストです。レイアウトと表示は、バッチの間に行われます。

## 画像、ページ読み込み、画面遷移のある会話

[Inbox](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) は、メインの会話、アーカイブのタブ、型付きのメッセージ詳細を、1 つの Rust の画面で扱います。100,000 行と 1 つの下書きから始まります。遅れて届くリクエストが 100 件のメッセージを先頭に追加し、最初のサムネイルの画像を変えます。その間も、エディタはネイティブのオブジェクト、カーソル、変換中の文字を保つはずです。詳細から戻っても、タブを切り替えても、下書きと見えている位置は同じままのはずです。投稿すると、メッセージが 1 つ増え、末尾に追従します。

ローカルの画像を使うには、アプリを動かすマシンで `python3 examples/counter/photos.py` を実行します。この例はメッセージをメモリに保存し、外部のチャットサービスは使いません。

| プラットフォーム | 例またはその検査の実行方法 |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_inbox` または `sh examples/counter/hosts/macos/bundle.sh run --inbox` |
| iOS と iPadOS | 起動引数 `-inbox` を使います。実際の UI 操作は `testInbox` で試します。別のシミュレータのプローブ `uikit_input` は、変換中の範囲を直接試します。 |
| Android | デバッグ APK を使い、`adb -s emulator-5554 reverse tcp:18637 tcp:18637` の後に `python3 examples/counter/hosts/android/check.py emulator-5554 --inbox` を実行します。 |
| Windows | サインイン中のデスクトップセッションで `Counter.exe --inbox --rust --check` を実行します。 |
| Web | 例のサーバーで `/#inbox` を開きます。Chromium のテストは自前の画像レスポンスを使い、差し替えの画像が現れてから古い写真を解放します。 |

生成されたホスト、クロスプラットフォームのシナリオ、最適化した Android APK には、[単独の会話のフィクスチャ](../../scripts/inbox/README.md)を使ってください。

Android の検査は、2 つのアクティビティを動かします。通常のアクティビティは、システムの入力を受け付けます。デバッグプローブは、1 つのテスト用の入力元だけで実際のエディタの接続を動かします。システムのキーボードが、同じ範囲を並行して確定しないようにするためです。Windows の検査が扱うのは、フォーカスと選択範囲です。Windows の IME は再現しません。
