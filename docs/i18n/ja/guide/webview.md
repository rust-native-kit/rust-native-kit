<!-- english: c25815b49d5c -->
# アプリの中の Web ページ

`rnkit-webview` パッケージは、各プラットフォームの Web ビューを使って、Web ページや自分の HTML を画面の一部として表示します。

| プラットフォーム | ビュー |
| --- | --- |
| iOS、macOS | `WKWebView` |
| Android | `android.webkit.WebView` |
| Windows | `WebView2` |
| Web | `<iframe>`。できることが少ない。[ブラウザの場合](#in-a-browser)を参照 |

ユーザーを Web サイトに案内するだけなら、`device::open_link` で十分です。パッケージは要りません。なお、Google は Web ビューの中でのサインインを許可していません。

%%code 1%%

## ページを表示する

%%code 2%%

Web ページには決まった大きさがないので、ビューに大きさを与えてください。ソースは関数です。中で読む状態が変わると、ビューが新しいページを読み込みます。`WebSource::html(html)` はアプリの HTML を表示し、`.base(url)` は相対リンクの起点を設定します。

`page` は、ハンドラにコピーして使う小さな値です。`back`、`forward`、`reload`、`stop` があります。ビューが画面にない間は `WebError::NotShown` を返します。

## ページの状態を追う

| `WebEvent` | いつ |
| --- | --- |
| `Started { url }` | ページの読み込みが始まった |
| `Finished { url, back, forward }` | 読み込みが終わった。2 つのフラグは、戻る先と進む先があるかどうか |
| `Failed { url, message }` | ページ自体が読み込めなかった。画像が足りないだけなら知らせない |
| `Title(text)` | タイトルが変わった |
| `Message { text, origin }` | ページがメッセージを送った |
| `Outside(url)` | ルールにより、ビューの中では開かないリンク |

## ビューの中で開くリンクを決める

- `Links::all()` は、すべての Web アドレスをビューの中で開きます。これが既定です。
- `Links::only(["example.com", "*.example.com"])` は、これらのホストだけをビューの中で開きます。`*.` はサブドメインに当てはまり、ホスト自体は含みません。
- `.report_only()` は、ほかのリンクを開かずに `WebEvent::Outside` として渡します。

ルールに合わないリンクは、`http`、`https`、`mailto`、`tel`、`sms` で始まるならブラウザで開きます。ほかのアドレスは知らせるだけです。そうしないと、ページがどんなアプリでも起動できてしまうからです。新しいウィンドウを求めるリンクは、同じビューで開きます。

## ページとやり取りする

`evaluate` は JavaScript を実行し、最後の値を JSON で返します。

%%code 3%%

ページが `rnkit.postMessage("saved")` で文字列を送ると、`WebEvent::Message` が届きます。ビューが開いたページならどれでも呼べるので、メッセージに従って動く前に `origin` を確認してください。

スクリプトが例外を投げると、iOS、macOS、Windows と、ブラウザでの自分の HTML では `WebError::Script` になります。Android では `null` が返ります。Android でメッセージを使うには、Web メッセージリスナーに対応した Android System WebView が必要です。古いものでは、ページに `rnkit` オブジェクトがありません。

## ブラウザの場合

ブラウザでは、あるサイトから別のサイトの中身にはアクセスできません。別のサイトのアドレスでは、`back`、`forward`、`stop`、`evaluate` は `WebError::Unsupported` を返します。`Title`、`Failed`、リンクのルールは働かず、`reload` は最初のアドレスに戻ります。このようなページは、`parent.postMessage("saved", "https://your-app.example")` でメッセージを送ります。サイトがフレームでの表示を拒否することもあります。

自分の HTML は、自分のサイトにはアクセスできないサンドボックスの中で動きます。その中でも、`evaluate`、タイトル、メッセージ、リンクのルールは使えます。

## 画面が閉じるとき

ビューはページを止め、メモリを解放します。Android では、アプリがバックグラウンドにある間もページを一時停止します。ほかのプラットフォームでは、システムが自動で一時停止します。

Cookie はアプリの保存領域に残り、ブラウザのものとは別です。Windows では `%LOCALAPPDATA%\rnkit` の下にあります。Windows 11 には WebView2 ランタイムが入っています。それより古い Windows では、[Microsoft のインストーラー](https://developer.microsoft.com/microsoft-edge/webview2/)が必要なことがあります。
