<!-- english: 2afb3a43e8b6 -->
# ネイティブパッケージ

Swift、Kotlin、C#、JavaScript のソースを Rust のパッケージに入れて配布する方法を説明します。

HTTP、共有クエリ、WebSocket、gRPC、デバッグ用の通信記録が必要なら、まず [RNKit のネットワークパッケージ](../guide/networking.md)を参照してください。生成された RNKit のアプリでは、Cargo の機能を追加するだけで使えます。

キットのビューだけで作る部品には、このページの内容は必要ありません。書き方、テスト、公開の方法は[独自の部品を作る](../guide/parts.md)にあります。普通の Rust の依存関係なら、Cargo だけで足ります。画像のあるパッケージは、`[package.metadata.rnkit] images` に画像を並べ、`asset!("assets/...")` で指定します。アプリは自動でバンドルします。[パッケージの中の画像](../guide/images.md#images-inside-a-package)を参照してください。ネイティブのソースファイルがあるパッケージの例は、[5 つのプラットフォームのオブザーバー](../../tools/rnkit-build/tests/fixtures/observer)です。生成したアプリで試すには、次のセクションをマニフェストに追加し、相対パスを SDK のチェックアウトに合わせます。

%%code 1%%

%%code 2%%

ブラウザで、`main#app` の `data-extension` 属性を確認します。サーバーを止め、`--features observer` を付けずに実行すると、属性はなくなります。macOS と iOS では、アプリのログで `RnkitObserver attached` を探してください。Android のログのタグは `RnkitObserver` です。Windows では、拡張がウィンドウのタイトルに「· Observer」を付けます。

`check` は、選んだホスト向けに Cargo の型検査を実行します。[Cargo のメタデータ](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html)とコンパイルされたターゲットの成果物を突き合わせ、通常の依存関係を依存先から順にたどります。共有の依存関係は、別名が違っても一度だけ登録されます。計画には、選ばれた各パッケージへの経路が入ります。`build`、`run`、`dev` と、`test` のホスト部分は、プラットフォームのソースもコンパイルします。型検査に成功しても、ネイティブのエントリポイントのシグネチャや、実行時に SDK が使えるかどうかまでは確かめられません。

**パッケージの作者**は、`[package.metadata.rnkit.extension]` を 1 つか、テーブルの配列で宣言します。次の例は、アプリがカメラの機能を選んだときだけ動くパッケージの Android 部分です。

%%code 3%%

- 各プラットフォームのテーブルには、パッケージからの相対パスの `sources` と、任意の `entry` を書けます。Web のモジュールでは、その一覧の中から entry を指定する必要があります。プラットフォームが欠けていてもよいなら、拡張のレベルに `optional = true` を書きます。計画には、飛ばした ID が載ります。必須なのに対応していないターゲット、重複した ID、衝突する entry、不正なパス、食い違う依存関係のバージョンは、ネイティブのリンクの前に失敗します。
- Rust から JVM のクラスを名前で呼ぶ Android の拡張は、`keep_classes = ["org.example.CameraBridge", "org.example.Camera$Listener"]` を宣言できます。正確な JVM の名前を書くのが望ましい方法です。`org.example.camera.**` のようなパッケージ以下の指定は、それが必要な生成バインディングだけに使ってください。拡張が有効なとき、RNKit はこれらのクラスとメンバーを残します。
- Android のパッケージは、マニフェストの application に項目を追加できます。`services = [{ name = "org.example.Messages", action = "org.example.EVENT" }]` は、アプリ自身だけが起動できるサービスを宣言します。`meta_data` テーブルには、単純な値を書きます。`providers = [{ name = "org.example.Files", authority = "example.files" }]` は、アプリが渡したアドレスからだけほかのアプリが触れるコンテンツプロバイダーを宣言します。その authority は、アプリの ID、ドット、ここで書いた値をつなげたものになるので、このパッケージを使うアプリが 1 台のデバイスに 2 つあっても衝突しません。アプリの Cargo.toml の `android.meta_data` にある値は、パッケージの値より優先されます。
- `artifacts` には、Android ではバージョンを固定した Maven の座標、Windows では NuGet のパッケージとバージョンの組を書けます。[Android ライブラリのバインディング](../../platforms/android/rnkit-android-libraries/Cargo.toml)は、有効な Cargo の機能から Maven の入力を選びます。Swift のパッケージは、Apple の `frameworks` を並べられます。もっと複雑なビルドが必要なら、ネイティブ SDK のアダプタを、拡張のソースか編集できるホストに置いてください。
- 権限の名前は、アプリが [Cargo.toml](../guide/permissions.md) かホストのマニフェストに書きます。許可を求める画面と実行時の権限の扱いは、アプリが決めます。
- `rnkit dev` は、選ばれたローカルの拡張のマニフェストと、宣言されたネイティブのソースを、アプリのディレクトリの外にあるものも含めて監視します。ほかのローカルの入力には `--watch` を使います。ビルドのレポートは `target/rnkit/<target>/<profile>/extensions.json` にあり、公開するサイトには入りません。生成されたホストの入力はこのビルドのもので、編集できるプロジェクトのファイルを置き換えることはありません。

| ターゲット | エントリポイントとクリーンアップの仕様 |
| --- | --- |
| iOS、macOS | Swift の型が、メインアクターの static な `install` を公開する。ルートの UIView か NSView を受け取り、クリーンアップ用のメインアクターのクロージャを返す |
| Android | Kotlin の object か static な Java の `install(Activity)` が、ランチャーのアクティビティごとに `AutoCloseable` を返す |
| Windows | static な `Install(Window)` が、その WinUI のウィンドウ用の `IDisposable` を返す |
| Web | 名前付きエクスポートの `install(root)` が、クリーンアップの関数を返す。バックフォワードキャッシュに残ったページは、登録を保つ |

ホストは、型付きのエントリポイントを直接呼び、通常の終了時には、有効な登録を逆の順に解放します。プロセスが突然終わった場合、クリーンアップのコールバックは保証されません。拡張のコードは、アプリと同じ権限で動きます。知らないパッケージをビルドする前に、ネイティブのコードと依存関係を確認してください。
