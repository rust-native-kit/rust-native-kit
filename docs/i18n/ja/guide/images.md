<!-- english: c92bd4926c8a -->
# 画像

アプリのバンドルとネットワークの画像を表示します。

公開してよいリソースを、アプリの Cargo.toml の `[package.metadata.rnkit.app]` に宣言します。パスは、アプリのルートからの相対パスで書きます。

%%code 1%%

%%code 2%%

どちらの場所でも、つづり、大文字と小文字、スラッシュをまったく同じにしてください。パスは `assets/` の下に置きます。隠しファイルや隠しフォルダ、シンボリックリンク、出力の重複、16 MiB を超えるファイルは、ビルドが拒否します。PNG、JPEG、GIF、WebP のシグネチャは調べますが、それだけで画像として正しいとは限りません。デコードできるかどうかはホストによるので、どこでも表示したいなら静止画の PNG か JPEG を選んでください。リソースがないか読めない場合は、確保した枠が空のまま残ります。

RNKit は、一覧にあるファイルを、どの環境でも使える名前で `rnkit-images/` にコピーします。画像コンポーネントは必要になったときにデコードし、キャッシュから追い出されるか、メモリが足りなくなるか、明示的に消されるまで共有します。ネイティブアプリでは、ネットワークの権限なしでパッケージのリソースを使えます。Web のビルドでは、画像は Wasm と別になります。`rnkit-images/` も含め、サイト全体を 1 つのオリジンから配信してください。リソースの名前はパスから決まります。同じパスで中身を差し替えるときは、ファイルを再検証させるか、バージョン付きのファイル名を使います。ブラウザでは、画像に最初にアクセスするときにサイトからの配信が必要です。

リリース版を調べる方法と、同じ画面を複数のホストでテストする方法は、[オフラインの画像の検査](../../scripts/pictures/README.md)にあります。

## パッケージの中の画像

ライブラリのパッケージには、専用の画像を含められます。依存するアプリは、ファイルをコピーしなくても、その画像をバンドルします。`app` の下ではなく、パッケージの Cargo.toml に次のように書きます。

%%code 3%%

パッケージのコードでは `asset!` で指定します。パッケージ自身の `assets/` フォルダを指すので、アプリやほかのパッケージに同じパスがあってもぶつかりません。

%%code 4%%

ビルドは、crates.io のパッケージも含めて、アプリの通常の依存関係をたどり、アプリの画像と同じ検査をします。公開するファイルに `assets/` を含めてください。`include` や `exclude` の設定で外していなければ、Cargo が自動で含めます。アプリ自身のコードでは、これまでどおり `image("assets/...")` を使います。

## ネットワークの画像

%%code 5%%

画像は、既定で 48 × 48 の枠を確保します。正方形にするには `.size(40)` を使います。`Cover` は中央に合わせて切り抜き、`Contain` は画像全体を表示します。`image(move || url.get())` にリアクティブな文字列を渡すと、既存のコントロールが更新されます。取得できない画像は、枠が空のままになります。意味のある画像には、アクセシビリティのラベルを付けてください。

## 読み込み中と失敗したとき

`.on_load` は、画像が届いたとき（`true`）か、読み込めなかったとき（`false`）に知らせます。読み込めないのは、ネットワークがない、ファイルがない、ファイルが画像でない、といった場合です。待っている間は、好きなものを表示できます。

%%code 6%%

ハンドラは、ソースごとに 1 回呼ばれます。すでに読み込んだ画像や、バンドルの画像でも同じです。リアクティブなソースでは、ソースを変えるときに、読み込み状態を表す自分の変数も元に戻してください。

- Android のアプリには、ネットワークを使う権限が必要です。Cargo.toml の `[package.metadata.rnkit.permissions]` に `internet = true` を書きます。[権限](permissions.md)を参照してください。Android ホストのある新しいアプリには、最初から入っています。この行がないと、ネットワークの画像はすべて失敗し、足りない行がログに出ます。
- 公開の静止画には、HTTPS の絶対 URL を渡します。ホストの方針が許せば、開発用に `127.0.0.1` と `localhost` の HTTP も使えます。ブラウザは blob URL に対応し、別オリジンからの取得には CORS の許可が必要です。この API では、独自のリクエストヘッダーを付けられません。中身が変わる画像には、バージョン付きの URL を使ってください。
- [Rust のプール](../../crates/rnkit-image/src/pool.rs)は、UI スレッドごとに、URL、対象のピクセルサイズ、フィットの組み合わせで、実行中のダウンロードとデコードを共有します。最後のバインディングがなくなると、取り消しを要求します。遅れて届いた結果が、再利用されたセルを更新することはありません。ネイティブのリストは、先読みした行や少し前に見えていた行のバインディングを残すことがあります。
- 既定のデコード済みキャッシュは、UI スレッドごとに 32 MiB、256 件までです。HTTP のエントリは、明示された `max-age` を 5 分を上限として使い、`private`、`no-cache`、`no-store` は対象にしません。表示中のコントロール、一時的なデコーダのバッファ、HTTP キャッシュは、これとは別にメモリを使います。Apple と Android では、64 MiB の HTTP ディスクキャッシュを設定します。Windows とブラウザは、システムの HTTP キャッシュを使います。次の起動でも使い回せるかどうかは、サーバーのヘッダーとホストの方針によります。
- Apple は ImageIO のサムネイル、Android は ImageDecoder かサンプリング付きの BitmapFactory、WinUI は Windows Imaging Component を使います。ブラウザは、非同期の ImageBitmap をデバイスの大きさの canvas に描き、ビットマップを解放します。一時的に、元の解像度でデコードすることもあります。元の画像が大きいなら、サムネイルの大きさのファイルを配信してください。
- 独自の Android ホストには、[RnkitImages.kt](../../platforms/android/rnkit-android/kotlin/dev/rnkit/RnkitImages.kt)、`android.permission.INTERNET`、`com.squareup.okhttp3:okhttp:4.12.0` を含めます。独自の WinUI ホストには [RnkitImage.cs](../../platforms/windows/rnkit-windows/RnkitImage.cs) を含め、マウントの前にディスパッチャで `RnkitImage.Install(module, window)` を呼びます。リストには `RnkitList.Install(module)` も一緒に呼んでください。例は、どちらのシステムでも Rust のコントロールの経路を使います。

再利用の管理には、UI スレッドで `rust_native::image_cache()` を使います。`stats()` は、デコード済みのバイト数、上限、件数、待っているリクエストの数を報告します。`set_budget(bytes)` は、必要なら最も長く使われていないサムネイルからすぐに追い出します。ゼロにすると再利用が無効になります。`clear()` は上限を変えません。消す前に始まったリクエストは、マウント中のビューを更新しますが、消したキャッシュを埋め直しはしません。

最初のリクエストで、[iOS のメモリ警告](https://developer.apple.com/documentation/uikit/uiapplication/didreceivememorywarningnotification)、[macOS のメモリ圧迫イベント](https://developer.apple.com/documentation/dispatch/dispatchsource/makememorypressuresource%28eventmask%3Aqueue%3A%29)、[Android のメモリのコールバック](https://developer.android.com/reference/android/content/ComponentCallbacks2)のいずれかにつながります。macOS の警告か危険レベルの圧迫、iOS の警告、Android アプリの UI が隠れたときに、再利用のための画像を解放します。表示中のビューの画像は残ります。Windows とブラウザでも、同じ明示的なキャッシュの操作を使えます。

[プールとフレームのテスト](../../crates/rnkit-image/tests/pipeline.rs)は、`cargo test --locked -p rnkit-image` で実行します。[100,000 行の例](../../examples/counter/src/lib.rs)を動かすには、アプリのループバックアドレスを提供するホストで `python3 examples/counter/photos.py` を起動します。生成した 16 枚の PNG をポート 18637 で配信し、最初の 1 枚をわざと遅らせます。隣り合う 2 行は、同じ URL を共有します。Swap は最初の画像だけを変え、Mid、End、Back は行の再利用を試します。

| ホスト | フィクスチャを動かした状態での実行方法 |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_history` |
| iOS シミュレータ | Xcode の引数 `-photos` を付けて Counter を起動します。 |
| Android デバッグ | `adb -s emulator-5554 reverse tcp:18637 tcp:18637` の後に `python3 examples/counter/hosts/android/check.py emulator-5554 --photos` を実行します。自分で操作するなら、CounterActivity を `--es screen photos` で起動します。テストの後は `adb -s emulator-5554 reverse --remove tcp:18637` で割り当てを消してください。127.0.0.1 への HTTP を許可しているのは、デバッグの例だけです。 |
| Windows | 操作できるデスクトップセッションで、WinUI の例を `--photos --check` で実行します。 |
| Web | [ブラウザ用のビルド](../counter.md#browser)の後に、[写真の画面](http://127.0.0.1:4173/#photos)を開きます。Chromium のテストは別の HTTP フィクスチャを起動し、デコード、リクエストの共有、取り消し、異なる 50,000 個の URL にわたる行の再利用を調べます。 |

同じリストを開く、スクロールする、閉じる操作を、プラットフォームの直接のコードと比べるには、[写真リストの性能プローブ](../../examples/counter/bench/README.md)を使ってください。
