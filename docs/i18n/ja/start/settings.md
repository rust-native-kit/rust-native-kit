<!-- english: 73d4237673f4 -->
# アプリの設定

名前、アイコン、URL スキーム、画像、フォント、ウィンドウサイズを、アプリの Cargo.toml で設定します。

表示に関する共通の設定は、[カウンターのマニフェスト](../../examples/counter/Cargo.toml)のように書きます。ホストのビルドが [rnkit](../../tools/rnkit) を自動で呼び出し、[rnkit-build](../../tools/rnkit-build) がビルドするマシンの上でマニフェストを読みます。どちらのツールも、実行時の依存関係には入りません。

%%code 1%%

iOS のビルドでは、RNKit が [`CADisableMinimumFrameDurationOnPhone`](https://developer.apple.com/documentation/bundleresources/information-property-list/cadisableminimumframedurationonphone) を既定で設定します。これにより、対応する iPhone で ProMotion の全範囲を要求できます。実際のリフレッシュレートは iOS が決めます。使わない場合は、`[package.metadata.rnkit.ios]` に `high_refresh_rate = false` を設定して、アプリをビルドし直してください。

Mac に複数のチームの証明書がある場合は、`team` に Apple の開発チームの 10 文字の ID を設定します。環境変数 `RNKIT_IOS_TEAM` があれば、そちらが優先されます。

`rnkit run` と `rnkit dev` では、デバイスの優先順位に従って、最初に対応する CPU が選ばれます。単独のビルドでは ARM64 が既定です。複数の ABI の APK、App Bundle、16 KB ページの確認については、[Android の CPU ターゲット](../release.md#android-cpu-targets)を参照してください。

新しい Android ホストは、リリース用の APK と App Bundle で [R8 の最適化](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization)を有効にしています。最適化なしと比べたいときは `shrink = false` を設定します。設定を省くと、Gradle ホスト側の選択がそのまま使われます。デバッグビルドは変わりません。シンボルマップと JNI については、[リリースガイド](../release.md)を参照してください。

表示名は空にできません。URL スキームは省略でき、書く場合は `://` を付けず、重複のない小文字の名前にします。アイコンも省略できます。アプリの Cargo.toml からの相対パスで、一辺 4096 ピクセルまでの正方形の PNG を指定します。iOS では、1024 × 1024 以上の不透明な画像を使ってください。設定しないアプリには、[RNKit のアイコン](../../tools/rnkit-build/assets/icon.png)が付きます。ホストのファイルでアイコンを指定している場合は、そちらが使われます。

%%code 2%%

`config` は JSON を出力します。`doctor` は、メタデータ、アイコン、選んだホストのディレクトリ、Android のランチャーの宣言、Web のテンプレートを調べます。このコンピューターのビルドツール、署名証明書、ペアリング済みのスマートフォンも報告します。ホストのアダプタは `config --target <name> --out-dir <build-directory>` を呼び、生成物専用のディレクトリにファイルを用意します。ソースのディレクトリは指定しないでください。空でなく、生成用の印もないディレクトリを指定すると、CLI は処理を拒否します。

| ホスト | ビルドとの連携 |
| --- | --- |
| iOS と iPadOS | [build.sh](../../examples/counter/hosts/ios/build.sh) は、Xcode がビルドを計画する前に、要求されたデバイスファミリーを渡します。プロジェクトの Rust のビルドフェーズが plist の入力を生成し、必要ならサンプルのアイコンカタログもコンパイルします。Xcode を直接開くときは、Targeted Device Family を `supports_tablet` と合わせてください。食い違っているとビルドが止まります。 |
| Android | Gradle が、生成されたラベル、任意のランチャーアイコン、画面の向き、URI フィルタをホストにマージします。スキームと画面の向きには、MAIN/LAUNCHER のアクティビティを使います。これは 1 つだけである必要があります。ホストの宣言と衝突すると、ビルドが失敗します。 |
| macOS | バンドルのスクリプトが、表示名、アイコン、スキームをアプリ自身のバンドル情報にマージします。メインウィンドウは、タイトルをバンドルから読みます。 |
| Windows | MSBuild が、生成されたタイトルとスキームの一覧をコンパイルし、任意の ICO を含めます。このホストはパッケージ化されていないため、ユーザーのコンピューターへのプロトコルの登録は、インストーラーに任せます。 |
| Web | ビルドスクリプトが、ホストのテンプレートのコピーの `<!-- rnkit:head -->` に、タイトル、マニフェストのリンク、任意のアイコンを挿入します。`target/counter-web` を配信してください。ネイティブのスキーム登録は、このサンプルには関係ありません。 |

プラットフォームのホストのファイルは、自由に編集できます。ビルドは `Cargo.toml` の設定をその上に重ねるだけで、ファイルには書き込みません。新しいプロジェクトでは、[受け取った URL](../guide/navigation.md#opening-a-linked-screen) に応じて、保持しているタブを開けます。カウンターの設定例は、ルーティングのデモとは別に、専用のスキームを登録しています。ほかのホストプロジェクトでは、ビルドフェーズを自分でつなぐ必要があります。

## 識別子とバージョン

%%code 3%%

`id` は、どのストアでもアプリを表す名前で、最初のアップロードの後は変えられません。各部分に使えるのは文字と数字だけです。それ以外の文字は、使えないプラットフォームがあるためです。`ios.id`、`macos.id`、`android.id` を書くと、そのプラットフォームだけ置き換えられます。Windows の [ID](release-app.md#windows) は、パートナーセンターから取得します。

`build` を設定すると、パッケージのバージョンとこの番号が、すべてのプラットフォームのアプリに入ります。この 2 つを設定しなければ `hosts` の中の値がそのまま使われるので、既存のアプリは変わりません。

識別子を変えると、別のアプリになります。古いアプリとは別にインストールされ、古いアプリのデータは読めません。

## 起動画面

%%code 4%%

`background` には、1 つの色だけを指定することもできます。画像は正方形の PNG で、`size` はポイント単位の幅です。iOS、Android、ブラウザでは、最初の画面ができるまで表示されます。macOS と Windows に起動画面はありません。

最初の画面がデータを読み込む間、表示し続けることもできます。

%%code 5%%

どの処理経路でも、必ず `splash::hide()` が呼ばれるようにしてください。ブラウザでは `keep` は何もしません。

## Android のレイヤー付きアイコン

Android は、スマートフォンが使う形にアイコンを切り抜き、ユーザーの選んだ色で染めます。

%%code 6%%

`background` は、色または PNG です。どの画像も、大事な部分は中央の 3 分の 2 に収めてください。`monochrome` は透明度だけが使われ、通知の小さなアイコンにもなります。

## 環境

本番のアプリと並べて、専用のサーバーにつながるテスト版をインストールできます。

%%code 7%%

%%code 8%%

`RNKIT_ENV=dev` でも同じです。値は `rust_native::app` で読みます。

%%code 9%%

識別子と環境の名前は、`app::id()` と `app::environment()` で取得できます。これらの変数は、アプリを持っている人なら誰でも読めるので、秘密の値は置かないでください。ホットリロードでは、インストール済みのアプリの値がそのまま使われます。

## プッシュ通知のサービス

`[package.metadata.rnkit.android]` の `google_services` には、Firebase から取得した `google-services.json` のパスを書きます。`[package.metadata.rnkit.macos]` の `profile` には、署名した Mac アプリのプロビジョニングプロファイルを書きます。どちらも[プッシュ通知](../guide/push.md)で説明しています。

## Web リンク

%%code 10%%

こうすると、`https://example.com/note/7` のようなリンクでアプリが開き、`on_open_url` がそれを受け取ります。サイト側にも、関連付けを許可するファイルをシステムごとに 1 つ置く必要があります。

`https://example.com/.well-known/apple-app-site-association` は、リダイレクトなしの JSON として配信します。

%%code 11%%

`https://example.com/.well-known/assetlinks.json`:

%%code 12%%

Google が署名に使う鍵のフィンガープリントは、Play Console で確認できます。`id_suffix` のある環境には、別の項目が必要です。

このリリースより前に作った iOS のホストには、[現在の App.swift](../../tools/rnkit-build/templates/hosts/ios/App.swift) にある、`NSUserActivity` を使う 2 つの関数が必要です。足りなければビルドが知らせます。macOS で Web リンクのエンタイトルメントを使うには、Developer ID か App Store のプロファイルが必要なので、`macos.entitlements` に自分で追加してください。Windows では、MSIX と[サイトに置くファイル](https://learn.microsoft.com/en-us/windows/apps/develop/launch/web-to-app-linking)が必要です。

## デスクトップでの起動時のサイズ

任意の `[package.metadata.rnkit.window]` テーブルは、生成された macOS と Windows のアプリの最初のウィンドウに使われます。

%%code 13%%

幅と高さは、65,535 までの正の値の組で書きます。範囲には両端の値も含まれます。どのフィールドも省略できます。寸法はすべて、ネイティブの枠とタイトルバーを除いたコンテンツの大きさで、単位はポイントまたは DIP です。OS が独自の制限をかけることもあります。実際の寸法は `environment().size()` で取得できます。固定サイズのウィンドウは、Windows では操作による最大化もできなくなります。

新しいアプリは、`size = [960, 640]` と `min_size = [360, 480]` から始まります。サイズを指定しない場合、AppKit は表示する前に一度だけルートの大きさを測り、最初の 400 × 280 のコンテンツ領域を、見えるディスプレイの範囲内で広げます。その後に中身が変わっても、ユーザーのウィンドウサイズはそのままです。WinUI は、指定や制限でサイズ変更が必要にならない限り、ネイティブのサイズで始まります。制限は、現在のモニターに合わせて変換されます。モバイルとブラウザのホストは、このテーブルを無視します。

設定を反映するには、CLI でビルドしてください。`rnkit init` がエントリポイントを書くのは一度だけです。古いアプリでこの機能を使うには、[macOS のエントリ](../../tools/rnkit-build/templates/hosts/macos/entry.rs)の変更をマージするか、[Windows の Rust のエントリ](../../tools/rnkit-build/templates/hosts/windows/entry.rs)とその [C# のホスト](../../tools/rnkit-build/templates/hosts/windows/Program.cs)の両方の変更をマージします。自分で書いた起動処理とアクティベーションの処理は残してください。以前からある `macos::run` と `windows::mount_window` は、独自のホストで引き続き使えます。
