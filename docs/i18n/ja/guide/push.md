<!-- english: 6a80d11d9462 -->
# プッシュ通知

自分のサーバーから各プラットフォームのサービスを通してメッセージを送り、タップするとアプリの画面が開きます。`rnkit-push` パッケージは、サーバーが必要とするトークンを取得し、アプリの実行中に届いたメッセージを知らせ、タップされたメッセージのリンクをほかのリンクと同じようにアプリへ渡します。

| プラットフォーム | サービス | トークンの中身 |
| --- | --- | --- |
| iOS、macOS | Apple Push Notification service | デバイストークンと、サンドボックスのものかどうか |
| Android | Firebase Cloud Messaging | Firebase のインストール ID |
| Windows | Windows Push Notification Services | チャネルのアドレス。パートナーセンターの ID を持つ MSIX だけで使える |
| Web | Web Push | ブラウザの購読情報 |

デバイス上で予約する通知なら、このパッケージは要りません。[`device::Notice`](./device.md) を参照してください。

## 準備する

%%code 1%%

- **iOS**: `push = true` が、プッシュの機能を追加します。Apple のデベロッパポータルで識別子の Push Notifications をオンにし、サーバーが署名に使う APNs の鍵を作ります。App Store、アドホック、エンタープライズ向けの `rnkit build ios --signed` は本番のサービスを使い、それ以外のビルドはサンドボックスを使います。自分で選ぶには、`[package.metadata.rnkit.ios.entitlements]` に `"aps-environment"` を設定します。
- **macOS**: macOS は、プロファイルなしでプッシュを宣言したアプリを起動しません。そのため、開発用のビルドでは Apple のエラーが返ります。`rnkit build macos --signed` を使うには、プッシュ通知付きの Developer ID プロファイルを作り、`[package.metadata.rnkit.macos]` に `profile = "Notes.provisionprofile"` を設定します。
- **Android**: Firebase コンソールで、自分の識別子のアプリを追加し、`google-services.json` をダウンロードします。ビルドはアプリの識別子に合う項目を読むので、そこに追加したすべての[環境](../start/settings.md)に 1 つのファイルで対応できます。デバイスには Google Play 開発者サービスが必要です。
- **Windows**: パートナーセンターでアプリを予約し、`[package.metadata.rnkit.windows]` に `identity`、`publisher`、`publisher_name` を設定します。その ID を持つ MSIX から入れたものでなければ、`PushError::Unsupported` が返ります。Microsoft は、このチャネルを UWP アプリ用と説明し、デスクトップアプリには Windows App SDK の通知マネージャーを勧めています。しかしそちらは、すべての自己完結型アプリで動くわけではなく、キットが作るのは自己完結型のアプリです。
- **Web**: Web Push のライブラリで VAPID の鍵の組を作り、公開鍵を `PUSH_WEB_KEY` に入れます。秘密鍵はサーバーに置いておきます。プッシュには `https` か `localhost` が必要です。iPhone では、先にアプリをホーム画面へ追加してもらう必要があります。

## トークンを取得する

%%code 2%%

`register` は許可を求めるので、最初はボタンから呼び出してください。その後は起動のたびに呼び、トークンをサーバーに送り直します。サービスがトークンを替えることがあるためです。`Token` は、サービス名の入った JSON にシリアライズされます。

%%code 3%%

`unregister` は、サインアウトの後などに、このデバイスへのメッセージを止めます。`show_while_open(false)` は、アプリが開いている間はメッセージを表示せず、知らせるだけにします。画面に出ている会話などに使います。ブラウザでは、どちらの場合も表示されます。

## メッセージを送る

`link` に画面のアドレスを入れます。タップすると、ほかのリンクと同じ [`on_open_url` とルート](./navigation.md)を通って、アプリのその画面が開きます。アプリの `schemes` か `domains` のどれかを使ってください。

**APNs**: `api.push.apple.com` に POST します。`sandbox` が true なら `api.sandbox.push.apple.com` です。トピックはアプリの識別子です。`link` は `aps` の隣に置きます。

%%code 4%%

**FCM**: HTTP v1 API を使い、インストール ID を `fid` に入れます。`data` だけを送ってください。そうすると、アプリが開いていても閉じていても、アプリ自身が、アプリのアイコンで同じように表示します。

%%code 5%%

`notification` の部分があると、閉じているアプリのメッセージは Firebase が表示します。その場合も、リンクは `data` から読み取られます。アプリの単色アイコンを使うには、`android.notification.icon` に `rnkit_notification` を設定します。

**WNS**: ヘッダー `X-WNS-Type: wns/toast` を付けて、トーストをチャネルに POST します。リンクは Windows が直接開くので、アプリの `schemes` のどれかが必要です。

%%code 6%%

**Web Push**: この JSON をライブラリで暗号化します。`link` は、同じサイトのアドレスです。`tag` が同じなら、前のメッセージと入れ替わります。

%%code 7%%

Apple と Android では `link` の隣、Web では `data` の下に置いたほかの文字列は、`message.data` に届きます。タイトルと本文は、配信するサービス側からも読めます。知られて困る内容は書かないでください。

## 含まれないもの

- 何も表示せずに、閉じているアプリを起こすメッセージ。アプリが閉じている間、Android はメッセージのために Rust のコードを動かしません。
- 通知の中の画像、ボタン、返信。
- アプリがバックグラウンドにある間にシステムが表示したメッセージの `Event::Message`。
