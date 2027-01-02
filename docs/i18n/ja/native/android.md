<!-- english: 66a9e9a6812d -->
# Android バインディング

Android SDK、AndroidX、Material を Rust から呼び出せます。

`platforms/android/rnkit-android-sdk` は、`tools/rnkit-codegen` が `android.jar` から生成します。API 37.0 と API 36 を合わせた基準で、99,559 個の宣言のうち 99,485 個をバインドしています。残りの 74 個は final クラスの protected メンバーで、どのクラスからも届きません。[`api.tsv`](../../platforms/android/rnkit-android-sdk/api.tsv) には、すべての宣言が Rust の名前か、名前がない理由と一緒に載っています。この名前は、後の SDK のバージョンでも変わりません。下のクラスからしか届かない 2,319 個の宣言、つまり protected メンバーと抽象クラスのコンストラクタには印が付いています。

`since` 列は、`rnkit_android_sdk::with_api(env, 30, || manager.get_current_window_metrics())` のように使います。クロージャに入る前に `SDK_INT` を調べ、古いデバイスでは `UnsupportedApi { required, actual }` を返します。クラスの検索とオブジェクトの作成は、クロージャの中で行ってください。権限の確認、任意の機能、SDK 拡張は、別に確認が必要です。SDK を直接呼ぶと、メンバーが存在するものとして扱われます。

`android-os` 機能があると、`api_version(env)` は SDK のメジャーとマイナーのバージョンを一度だけ読みます。36 より前では、メジャーバージョンとゼロを返します。36.1 で追加された API には `with_api_range(env, (36, 1).., || ...)` を使います。SDK が削除を記録しているものは、表の `removed` 列が上限（その値は含まない）になります。たとえば、古い FingerprintManager のバインディングは `(23, 0)..(37, 0)` の範囲で残しています。表は両方の JAR の宣言を記録していて、デバイスが対応するのはその一部だけかもしれません。

Android のコントロールのファクトリや設定のクロージャで付けた、インターフェイスのローカルのリスナーは、そのビューに属します。コントロールを取り除くか、Activity を切り離すと無効になります。切り離されたリスナーは、戻り値の型の Java の既定値を返します。共有のプロキシ、そのクロージャの外での処理、論理的な画面は、それぞれ別の寿命を持ちます。`Subclass::state` は、値として参照できるガードを返すようになりました。同じものかどうかを調べるには `&*guard` を借用します。JNI の引数の実装は、unsafe な `Arg` の契約を守る必要があります。一時的なローカル参照は、その JNI フレームの外に出せません。


- 関数のある Java のパッケージは、それぞれ Cargo の機能で、297 個あります。crates.io が受け付ける 300 個の上限に収めるためです。型は常にコンパイルされ、メンバーは機能を有効にするとコンパイルされます。定数だけを持つ 3 つのパッケージ、`android.telephony.ims.stub`、`dalvik.annotation.optimization`、`javax.xml` には機能がなく、定数は常にコンパイルされます。
- 参照は、JNI のハンドルそのものです。`&TextView` には、ラッパーも参照カウントもありません。現在のネイティブ呼び出しの後も持っておくには、`global()` を使います。
- `@NonNull` の戻り値は `&T`、それ以外は `Option<&T>` です。宣言された例外は `Result` になります。ほかの例外は境界まで巻き戻り、Java でもう一度投げられます。`catch` を使うと、手前で止められます。
- 1,099 個のインターフェイスには、それぞれ `implement` と `implement_local` を持つ `_Impl` トレイトがあります。抽象メソッドが 1 つだけの 477 個は、`from_fn` と `from_fn_local` でクロージャも受け取ります。埋め込みの小さなクラスと `java.lang.reflect.Proxy` が呼び出しを運ぶので、アプリが Java を書く必要はありません。
- `extend` 機能があると、final でなくコンストラクタを持つ 2,114 個のクラスを、それぞれ Rust で拡張できます。アプリが求めたときに、バインディングがクラスを書き出します。Android では dex ファイル、デスクトップの VM ではクラスファイルで、Java がメモリから読み込みます。ここでも、アプリが Java を書く必要はありません。

%%code 1%%

- `class` には、下のクラスがオーバーライドできるメソッドごとに 1 つの関数があり、全部で 20,521 個です。関数は、そのメソッドを最初に宣言したクラスに書かれています。本体は、Rust の値、オブジェクト、引数を受け取ります。`this.above()` は Java の `super` で、`this.protected()` には protected メンバーがあります。上のクラスのコンストラクタは名前がそのままで、引数に Rust の値が 1 つ増えます。
- Java は普通の関数として呼ぶので、本体は何もキャプチャできません。必要なものは Rust の値に入れてください。キャプチャする本体は、ビルドできません。
- Java は、オブジェクトを回収した後に Rust の値を解放します。`extend` は、どのスレッドからでも使える値を受け取ります。`extend_local` は、オブジェクトを作ったスレッドに値を留めます。
- 途中のクラスが final にしたメソッドには、本体を付けられません。デバイスでのエラーではなく、型エラーになります。
- 上のクラスにないインターフェイスも持たせられます。`class.implement::<Checkable>()` は、`android.widget.Checkable` のメソッド用の関数を返します。これで、Rust で書いた行をリストがチェックでき、Rust で書いたアダプタが `Filterable` になります。
- 本体が必要なのに付いていないメソッドがあると、クラスを定義するときに、メソッドの名前を示して拒否されます。上のクラスの抽象メソッドと、追加したインターフェイスの既定の本体がないメソッドが対象です。生成器は公開 API からそれらのメソッドを一覧にし、上のクラスがすでに応えているかどうかはデバイスが判断します。

%%code 2%%

Activity、サービス、レシーバー、プロバイダーといったマニフェストのコンポーネントは、Android 自身が名前から作ります。アプリの実行中に Rust が書くクラスには、Android が読み込める名前がありません。そこで、代わりの問い合わせ先を Android に登録します。マニフェストで、このリポジトリにただ 1 つある Java のクラスをコンポーネントのファクトリに指定します。そのクラスが Rust のライブラリを読み込み、先に Rust 側へ問い合わせます。

%%code 3%%

%%code 4%%

- `rust_native::android::activity` は、キットの画面用の Activity です。回転などで Android が Activity を差し替えても、画面の状態を保ちます。
- [`Components.java`](../../platforms/android/rnkit-android-sdk/java/dev/rnkit/Components.java) は、どのアプリでも同じです。そのフォルダを、ホストの Java のソースに追加してください。Rust が挙げていない名前はアプリのクラスのままなので、Kotlin と Rust のコンポーネントを 1 つのマニフェストに混ぜられます。
- このファクトリは、API レベル 28 以降の Android にあります。26 と 27 では、Rust だけで実装したコンポーネントは起動しません。
- レイアウトファイルが名前で指定するビューと `Application` オブジェクトは、やはりアプリのクラスから作られます。

%%code 5%%

3 つ目のコマンドは、ビルドマシンの Java VM で、`-Xcheck:jni` を付けて `java.*` のバインディングを動かします。Rust が拡張したクラスと `components!` マクロも含まれます。JDK がないと、テストはそのことを報告して成功扱いになります。最後のコマンドは、クレートをもう一度生成してリポジトリのものと比べます。2 回生成しても同じバイト列になり、前回の表がなくても名前は同じです。

## AndroidX と Material

任意の [rnkit-android-libraries](../../platforms/android/rnkit-android-libraries) クレートは、プラットフォームと同じ JNI のハンドルを使います。`androidx-core-graphics` や `com-google-android-material-color` のように、呼び出すパッケージの Cargo の機能を有効にしてください。対応する AAR が、Android ホストに入っている必要があります。デバッグのカウンターは、`androidx.core:core:1.18.0` と `com.google.android.material:material:1.13.0` を使い、生成された Rust の呼び出しを Kotlin の呼び出しと比べます。そのデバッグ用マニフェストは、RNKit のコンポーネントファクトリを選びます。どちらの APK にも、履歴の例のために AndroidX RecyclerView 1.3.2 が入っています。任意の Material のバインディングの検査は、デバッグ APK だけで動きます。

生成器は、入れ子の `classes.jar` をそれぞれ読み、埋め込まれたアーティファクトのバージョンを確認し、合成された所有者や制限された所有者を除き、外側のクラスをたどり、`@RequiresApi` のレベルを記録します。固定してある可視性の規則は、この 2 つのリリースで見つかった、隠された Java の宣言と Kotlin の内部のエントリポイントも除きます。どちらかの依存関係を上げる前に、新しいソースのアーカイブと規則を照らし合わせてください。[LibraryVisibility.java](../../tools/rnkit-codegen/scripts/LibraryVisibility.java) は、ライブラリを実行せずに、`@hide` の付いた Java の宣言を一覧にします。

[ライブラリの表](../../platforms/android/rnkit-android-libraries/api.tsv)には、615 個の型（Core が 341、Material が 274）、呼び出せるかサブクラス専用のメンバー 7,129 個、インターフェイスの実装 107 個、Rust のサブクラスを作れるクラス 198 個が載っています。83 個のパッケージの機能は、個別に有効にできます。グループ全体には `androidx-core` か `material` を使います。メソッドをオーバーライドするには、所有するパッケージと一緒に `extend` を有効にします。単独の JNI ホストは、最初のコールバックの前に `activity.register_class_loader()` を呼ぶ必要があります。キットの activity は、自分のローダーを自動で設定します。

- 基底クラスが一部しかわからない具象クラスでは、そのクラスが宣言したオーバーライドだけを公開します。`declared` の印が付いた 55 行が、この規則を使っています。契約が一部しかわからない抽象基底クラスと、隠されたクラスが関わるシグネチャは使えません。理由は、未解決の各行にあります。final クラスと、呼び出せるコンストラクタのないクラスは、この API ではサブクラスにできません。
- [解決済みの依存関係の階層](../../tools/rnkit-codegen/src/android/libraries/references.tsv)は、62 個の参照型を提供します。MaterialButton から Button、View への変換などを保ちます。サードパーティのメソッドのバインディングは増えません。
- デバッグの Android ホストは、[ABI の一覧](../../platforms/android/rnkit-android-libraries/abi.tsv)を、APK に入っているクラスと比べます。API 36 のスマートフォンと 36.1 のタブレットのエミュレータで、7,129 個のメンバーの記述子がすべて解決でき、829 個の代入可能な関係を確かめました。別の実行テストでは、文字の方向、色、Rust でオーバーライドした Material のボタン、型消去されたスライダーのコールバックと検査付きのダウンキャスト、スーパークラスを呼ぶ AndroidX のプールを扱います。この一覧は、リリース APK には入りません。
- ホストの依存関係を更新するときは、実際の Gradle の実行時クラスパスから、参照のスナップショットを生成し直してください。リポジトリのファイルを置き換える前に、差分を確認します。クラスパスのファイルにはローカルのパスが入っていて、`target` の下にあります。

%%code 6%%

%%code 7%%

## ほかのアプリに画面を組み込む

`rust_native::android::open(root, 0, view)` は、Expo や Kotlin のアプリのように、キットで作っていないアプリの `FrameLayout` にキットの画面を入れます。戻り値はキーです。戻るボタンは `system_back(env, key)` に渡してください。画面に戻る先があったかどうかを返します。ビューがなくなるときは `close(env, key)` を呼びます。

キットが自分のアプリに追加する Kotlin のファイルもコピーしてください。ファイルの選択や権限の確認には Activity からの答えが必要ですが、この場合の Activity は組み込み先のアプリのものです。そこでキットは、ビューのないフラグメント `dev.rnkit.RnkitResults` を追加し、そこで答えを受け取ります。Activity 側にコードは要りません。

パッケージは、`rust_native::android::with_context(|context| ...)` を使ってシステムの情報を読みます。最初の画面が開く前と、UI スレッド以外では `None` を返します。

## ネイティブの依存関係と保存領域

`rnkit check` と `rnkit build` は、Android の ABI ごとに、選ばれた NDK のターゲット専用の C コンパイラ、C++ コンパイラ、アーカイバ、ranlib を設定します。`rnkit dev` でのネイティブビルドにも、同じ設定が使われます。明示的に指定したツールは、そのまま使われます。CLI の外で普通に `cargo check` を実行すると、自分で用意した環境が使われます。[ほかのビルドシステム向けの Android NDK ガイド](https://developer.android.com/ndk/guides/other_build_systems)を参照してください。

Android ホストは、アプリケーションのコンテキストを用意し、`RnkitSecrets.kt` の拡張を自動でパッケージに入れます。[デバイスの保存領域](../guide/device.md#native-storage)は、共有の Rust のソースから使ってください。

古いデータベースの鍵がある既存のインストールで移行を使えるのは、古いアプリが 128 ビットのタグの Android Keystore AES-GCM を使い、Base64 の暗号文と IV を SharedPreferences に別々に保存していた場合だけです。

%%code 8%%

`store.database_key(slot, true)` が値を取り込むのは、既存のデータベースの鍵が新しいストアにないときだけです。古い鍵がないか読めない場合は、エラーを返します。元の設定は、そのまま残ります。新しいデータベース、普通の `get` と `set` の呼び出し、ほかの OS では、このオプションは無視されます。
