<!-- english: 038210911216 -->
# プロジェクトを作る

`rnkit init` が書き出すもの、各プラットフォームのビルドツール、最初のテンプレートについて説明します。

CLI は `cargo install rnkit` でインストールします。この CLI で作ったアプリは、同じバージョンの公開クレートを使います。チェックアウトから `./scripts/install.sh` でビルドした CLI は、そのチェックアウトへのローカルパスを使うので、ディレクトリを消さないでください。`--registry` または `--kit-path PATH` を付けると、どちらを使うかを指定できます。ローカルでパッケージしたクレートを使って正確な Cargo バージョンを試すには、[リリースのリハーサル](../release.md)を参照してください。

%%code 1%%

対話型のターミナルで `rnkit init my-app` を実行すると、矢印キー、Space、Enter でプラットフォームを選べます。`--targets` を渡すとこの選択を省略でき、`--id com.example.reader` で[ストア用の識別子](settings.md#identifier-and-version)を設定できます。最初のアプリには Home と Docs のタブがあります。現在のディレクトリに作るには、`rnkit init . --name reader --targets web` を使います。どのアプリにも [AGENTS.md と AI アシスタント用の接続設定](ai.md)が付きます。不要なら `--no-ai` を渡してください。init は、書き込む前に衝突がないかを調べます。CLI を別の場所でビルドした場合は、`--kit-path <checkout>` を使います。SDK とアプリの相対的な位置は変えないでください。変える場合は、Cargo.toml にあるワークスペースのローカルパスの依存関係を更新します。

CLI、生成される README、アシスタント用ガイドは、最初に選んだターゲットがいまの OS で使えるなら、それを勧めます。使えなければ、この OS のデスクトップ、次にこの OS で使えるほかのターゲットの順に探します。ツールは `rnkit doctor <platform>` で確認できます。

まずは必要なプラットフォームだけで始めましょう。後から、アプリのディレクトリで `rnkit target add ios,android` を実行すれば追加できます。既存のホスト、ソースファイル、プロファイルの独自設定はそのまま残ります。新しいファイルが既存のものと衝突する場合は、ホストをインストールする前に止まります。`--locked` を使う前に、対応するツールチェーンで `rnkit check --target ios` を実行するか、`cargo generate-lockfile` を実行して、新しい依存関係を解決してください。できたロックファイルには目を通しておきましょう。

新しいアプリは、自分の Cargo ワークスペースを持ちます。各[ネイティブのエントリポイント](../../tools/rnkit-build/templates/hosts)は、同じアプリクレートをリンクします。コードは [Home 画面](../../tools/rnkit-build/templates/app/src/screens/home/mod.rs)から読むのがよいでしょう。タブとルートは、生成された[アプリのエントリ](../../tools/rnkit-build/templates/app/src/app.rs)でつながっています。

`rnkit doctor` はどのディレクトリでも実行でき、各プラットフォームに必要なものを表示します。アプリの中では、プロジェクトの設定とホストのファイルも調べます。Android SDK、JDK、Gradle は、Android Studio、Homebrew、Gradle ラッパーが置く場所から見つけるので、`ANDROID_HOME` と `JAVA_HOME` は省略できます。インストールスクリプトは、Cargo のバイナリディレクトリがユーザーの PATH になければ追加します。Cargo がすでに PATH にあるなら、`cargo install --locked --path tools/rnkit` でもかまいません。

| プラットフォーム | 開発 | リリースビルド |
| --- | --- | --- |
| iOS | `rnkit dev ios` | `rnkit build ios` |
| Android | `rnkit dev android` | `rnkit build android` |
| macOS | `rnkit dev macos` | `rnkit build macos` |
| Windows | `rnkit dev windows` | `rnkit build windows` |
| Web | `rnkit dev web` | `rnkit build web` |

最適化しない成果物を作るには `--debug` を使います。ビルドがアプリをインストールすることはありません。以前からある `rnkit build --target PLATFORM` の形式は、これまでどおりデバッグビルドが既定で、iOS ではシミュレータ向けになります。

プラットフォームが 1 つだけなら、`rnkit build` が自動で選びます。複数ある場合は、`--target` を使うか、ターミナルで選びます。アプリの外からは `--manifest-path <app>/Cargo.toml` を使います。`--locked` を使う前に、`cargo generate-lockfile` か `cargo test` を一度実行し、Cargo.lock をコミットしてください。このフラグが確認するのは Cargo のロックファイルだけで、ネイティブのツールの依存関係は、それぞれのツールが解決します。`rnkit build ios` のようにプラットフォームを直接書くコマンドは、リリースビルドになります。デバッグには `--debug` を使います。以前の `--target` 形式は、デバッグビルドが既定のままです。ビルドが終わると `target/rnkit` の下の成果物のパスが表示されます。インストールと起動は開発者が行います。

| ターゲット | テンプレートが使うビルドツール | 出力 |
| --- | --- | --- |
| macos | Xcode とネイティブの Rust ツールチェーンを入れた Mac | ローカルのアドホック署名付き AppKit .app |
| ios | Xcode と `aarch64-apple-ios` を入れた Mac | 署名なしの実機用 .app。シミュレータ用のビルドには、`aarch64-apple-ios-sim` と一緒に `--simulator` を使う |
| android | `aarch64-linux-android`、JDK 17、SDK 36、NDK 27.1.12297006、Gradle 9.4.1 | 既定では API 28 以上向けの ARM64 APK。[ほかの ABI も選べる](../release.md#android-cpu-targets)。AAB には `--release --android-bundle` を使う。リリースの出力は、既定では署名なし |
| windows | Windows x64 と MSVC、Windows SDK、.NET 8 Desktop、`x86_64-pc-windows-msvc` | WinUI の App.exe と付属ファイル。[署名なしの MSIX](../release.md#windows-packages) には `--release --windows-msix`、ランタイム込みの ZIP には `--release --windows-portable` を使う |
| web | `wasm32-unknown-unknown` と wasm-pack | 表示されたサイトのディレクトリを HTTP で配信する |

Android では `ANDROID_HOME` を設定し、必要に応じて `ANDROID_NDK_HOME` も設定します。ビルドは、`GRADLE` に指定した実行ファイル、ホストに追加したラッパー、PATH にある Gradle のいずれかを使います。テンプレートでは、MainActivity をマニフェストで宣言し、Rust の `components!` で登録しています。iOS の Swift のデリゲートは App.swift で編集します。macOS では、Rust のエントリが `macos::run_with_window` を通して AppKit を呼び出します。

CLI がビルドするのは、`init` が作ったワークスペースの構成です。下のカウンターも含め、既存のネイティブプロジェクトは、それぞれのホストのコマンドを使い続けます。

## 最初から入っているもの

新しいアプリには、Home と Docs の 2 つのタブと、Home から開く詳細画面があります。ライトモードとダークモードにも対応しています。

| ファイル | 中身 |
| --- | --- |
| `src/app.rs` | アプリを組み立てるルート画面 |
| `src/screens/home/mod.rs` | Home の `#[screen]` エントリ |
| `src/screens/details/mod.rs` | 詳細画面と、戻るアクション |
| `src/screens/docs/mod.rs` | Docs タブ |
| `src/screens/docs/link.rs` | ドキュメントへのリンク用の `#[component]` |
| `src/router/tabs.rs` | タブと、そのタイトルとアイコン |
| `src/router/routes.rs` | `/home/details` などのアドレス |
| `src/components/` | 複数の画面で共有するもの |
| `src/theme.rs` | ライトモードとダークモードの色 |
| `tests/ui.rs` | 実行中のアプリを操作する `open_details` テスト |

### 機能を追加する

各画面は `src/screens/<name>/mod.rs` に置きます。その画面でしか使わないコンポーネントは、隣のファイルに書きます。たとえば `screens/docs/mod.rs` は、`screens/docs/link.rs` のリンクを使うために `mod link;` を宣言しています。複数の画面で使うコントロールは `src/components/` に置きます。

共有の `page` は、各画面の左右に 20 単位のパディングを付けます。中身には `.fill_width().max_width(480)` を使っています。ネイティブの親ビューが、最初のフレームとリサイズ時に大きさを測ります。ホットリロード中も同じです。

共有の状態やネイティブの処理が必要になったら、次のモジュールを追加します。宣言は `src/lib.rs` に `mod models;` と `mod api;` のように書きます。

| 必要になったら追加するもの | 例 |
| --- | --- |
| `src/models/inbox.rs`。`src/models/mod.rs` から公開する | `#[model] struct Inbox` と、`mark_read` メソッドを持つ `impl Inbox` を定義する。ボタンからは `model::<Inbox>().mark_read(id)` を呼べる。 |
| `src/api.rs` | `#[api]` 関数を置く。ネイティブのクライアントを共有するには `Service`、その変化を監視するには `Callback::forward` を使う。 |

詳しくは、[モデルのメソッドと順序どおりの保存](../guide/state.md#model-methods-and-ordered-saves)と[ネイティブサービス](../guide/api-functions.md#open-a-native-service)を参照してください。ファイルの置き場所は慣例にすぎません。モジュールの分け方が違う既存のプロジェクトでも、同じマクロが使えます。

アプリには、[AI アシスタント](ai.md)用の `AGENTS.md` が付いています。ターゲットを変更した後は、`rnkit ai` を実行してコマンドの記述を更新してください。
