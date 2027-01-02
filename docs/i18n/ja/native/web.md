<!-- english: c5d3baf9a8e3 -->
# Web バインディング

`web-sys` と `js-sys` にない Web プラットフォームの API を使えます。

ブラウザでのバインディングは、[`web-sys`](https://docs.rs/web-sys) と [`js-sys`](https://docs.rs/js-sys)、そして足りないものを補う `rnkit-web-sdk` です。後者は `tools/rnkit-codegen` が作ります。[`@webref/idl`](https://www.npmjs.com/package/@webref/idl) が規格の本文から集めた 349 の標準の Web IDL を読み、各宣言を 2 つのクレートのソースから探し、ないものにはバインディングを書きます。[`api.tsv`](../../platforms/web/api.tsv) には、すべての宣言が、それに届く Rust の名前と必要な Cargo の機能か、名前がない理由と一緒に載っています。さらに 3 つの列が、[`@mdn/browser-compat-data`](https://www.npmjs.com/package/@mdn/browser-compat-data) をもとに、Chrome、Firefox、Safari がどのバージョンから対応しているかを示します。

主な表は、メンバーごとに代表となる関数を 1 つ挙げます。`web tables` は、その隣に [api.overloads.tsv](../../platforms/web/api.overloads.tsv) も書き出します。呼び出せる IDL のシグネチャを引数の数ごとに展開し、Rust の import のパス、引数と結果の型、機能、cfg、ソースを記録したものです。ブラウザの対応状況は、最初の 3 列で結合して調べます。`input types` は、typedef と union を展開した後で、型のつづりが一致したことを示します。`generated` は、その IDL の呼び出し用に生成した import です。可変長の呼び出しを固定長にしたものには、それぞれの行があります。まとめて渡す引数、型を消した入力、配列や数値の変換は、つづりの完全な一致とは別に扱います。特に、JavaScript の数値は、64 ビット整数のすべてを正確には表せません。部分的な一致、引数の数だけの一致、非公開の import は、自分で確かめる必要があります。未解決のシグネチャと対応の見つからない import も、表に残しています。コンパイルできること、ブラウザが対応していること、実際の動作は、それぞれ別の確認です。


言語そのものを Web IDL で宣言した標準はありません。[`api-js.tsv`](../../platforms/web/api-js.tsv) は、`Array`、`Promise`、`Intl`、`Temporal` など、言語のオブジェクトについての同じ表で、ブラウザのデータに載っている項目を並べています。ブラウザのデータにあるのは名前だけです。生成器は、それをインストール済みの Rust のクレートと、後で説明する確認済みの JavaScript のシグネチャのカタログに結び付けます。

| 表 | 宣言 | Rust の名前あり | Chrome、Firefox、Safari のすべてにある | そのうち Rust の名前あり |
| --- | ---: | ---: | ---: | ---: |
| Web プラットフォーム、349 の標準 | 23,437 | 23,135 | 7,637 | 7,637 (100%) |
| 言語、85 個のオブジェクト | 1,034 | 1,034 | 1,015 | 1,015 (100%) |

crates.io が受け付ける機能は 300 個までですが、`rnkit-web-sdk` には 1,540 個の型ごとに機能があるため、crates.io にはありません。アプリは、使う型の機能を指定して git から取得します。コミットは、`cargo update` を実行するまで `Cargo.lock` に固定されます。

%%code 1%%

`[profile.dev.package.rnkit-web-sdk]` に `incremental = false` と `debug = false` を書くと、デバッグビルドが速くなります。

%%code 2%%

- ここで言う宣言は、インターフェイス、辞書、enum、名前空間、コールバック、typedef と、コンストラクタ、定数、属性とそのセッター、メソッド、添字や名前によるゲッター、辞書のフィールド、enum の値のそれぞれです。mixin や partial が宣言したものは、それを持つ型ごとに 1 行になります。クレートは web-sys 0.3.107 と js-sys 0.3.107 です。
- 23,135 個の名前のうち、13,454 個は 2 つのクレートだけに、9,550 個は `rnkit-web-sdk` だけにあります。両方にあるのは 131 個です。81 個は、標準が許す引数の数に `web-sys` がすべては対応していないもの、50 個は、`web-sys` の enum に足りない値があり、その enum を受け取るか返すものです。
- 名前のない 302 行には、バインドするものがありません。76 行はコールバック、149 行は typedef です。コールバックは `js_sys::Function` で、typedef は指している型そのものです。77 行は、ページが定義するクラスの要素を作るためだけのコンストラクタで、Rust からは定義できません。
- `web-sys` か `js-sys` にある型は、そのクレートの型のままです。足りないものは、`web_sys::Element` に対する `ElementExt` のようなトレイトになり、スコープに入れると関数を使えます。どちらのクレートにもない型は `rnkit-web-sdk` の型で、`web-sys` が付けるはずの名前になります。`URLPattern` なら `UrlPattern` です。名前空間は、関数のモジュールです。このクレートには、1,095 個の型（インターフェイス 397、辞書 467、enum 231）、2 つのクレートの型のためのトレイト 327 個、名前空間 3 個があり、JavaScript を呼ぶ関数は 8,181 個、定数は 106 個です。
- 型には、それぞれ同じ名前の機能があります。全部で 1,540 個あり、`all` はすべてを有効にします。`web-sys` の型の機能は、そのクレートの機能も有効にします。関数は、シグネチャの型の機能もすべて有効なときに使えます。
- 3,552 行には `--cfg=web_sys_unstable_apis` が必要で、機能の列にそう書いてあります。WebGPU、WebCodecs、WebXR、Web Bluetooth、WebUSB などです。そのうち 585 行は 3 つのブラウザすべてにあり、WebGPU だけで 265 行です。`web-sys` がその cfg でだけ提供するものは、`rnkit-web-sdk` でもその cfg があるときだけ使えます。
- `web-sys` には、値が足りない enum が 19 個あり、足りない値は合わせて 37 個です。`RequestDestination` の `json` などです。Rust の enum に外から値を足すことはできないので、`rnkit-web-sdk` には同じ名前の完全な enum があります。`web-sys` が独自の enum でバインドしているものにも、`request.destination_()` のように、完全な enum を使う版があります。
- その型ですでに別の意味で使われている名前には、接尾辞が付きます。`web-sys` にほかの引数の数の版があるなら引数の数（`new_0`）、クラス自体のメソッドなら `_static`（`Response::json_static`）、それ以外なら `_` です。
- メソッドを呼ぶか値を作る関数は `Result` を返し、JavaScript が投げたものがエラーになります。属性の読み書きでは返しません。標準が複数の型のどれかを受け取るところでは、関数は `JsValue` を受け取ります。どれもオブジェクトなら `Object` です。リストは `JsValue` として受け取り、`Array` として返します。標準と比べているのは `web-sys` の名前と引数の数だけで、型は比べていません。
- ブラウザのデータにあるのは、10,480 個の宣言です。インターフェイスと、そのコンストラクタ、属性、メソッドです。定数はなく、辞書と enum もほとんどないので、その行の列は空です。`rnkit-web-sdk` だけにある 9,550 個のうち、データに載っているのは 3,128 個です。1,217 個は 3 つのブラウザすべてに、1,568 個は 1 つか 2 つにあり、343 個はどれにもありません。1,217 個には、`Element` と `ElementInternals` の ARIA の属性、CSS Typed OM、アンカーポジショニング、`URLPattern` などが含まれます。
- 349 の標準のうち 189 は、`rnkit-web-sdk` だけがバインドしています。大きいのは、813 個の宣言がある WebNN、334 個の CSS Typed OM、262 個の WebXR Layers です。
- メンバーの 57 行には、名前の代わりにパスがあります。クレートでは、行の型を継承する型か、行の型の継承元に、そのメンバーがあるためです。`Document.cookie` は `web_sys::HtmlDocument::cookie` です。定数の名前空間はモジュールなので、`GPUBufferUsage.MAP_READ` は `web_sys::gpu_buffer_usage::MAP_READ` になります。
- JavaScript から見えるのは辞書のフィールドだけで、辞書の名前は見えません。クレートでの名前が大文字と小文字だけ違う場合（`RTCInboundRtpStreamStats` に対する `RTCInboundRTPStreamStats`）と、名前空間が付いていない場合（`WebAssemblyCompileOptions` に対する `js_sys::WebAssembly::CompileOptions`）は見つけられます。標準で新しい名前に変わった辞書は見つけられません。
- 言語の表では、1 行がオブジェクト、そのコンストラクタ、メンバー、または `parseInt` のようなグローバルです。メンバーが関数なのか値なのか、オブジェクトのものなのかインスタンスのものなのかは、データからはわかりません。そのため、ツールはその名前のバインディングなら何でも採用します。`Temporal` と `Date.toTemporalInstant` の 234 行には、`temporal` 機能と `--cfg=js_sys_unstable_apis` が必要です。
- 生成器は、まず基本のクレートを調べ、さらに 139 個の宣言には[確認済みのシグネチャのカタログ](../../tools/rnkit-codegen/src/web/js.rs)を使います。カタログの各項目から、`rust_native::web::sdk::js` に呼び出せる Rust の関数ができます。新しいブラウザのデータに出てきた知らない名前は、シグネチャがわかるまでバインドしません。合計は、このスナップショットでのパスの数です。呼び出すには、機能フラグ、特定のレシーバ、ブラウザのバージョン、セキュリティコンテキストが必要なことがあります。
- [型付き配列の組み込み](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/TypedArray)は、具体的なコンストラクタの親から取得します。[Iterator の構築](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator/Iterator)には、サブクラスを使います。[AsyncFunction のコンストラクタ](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/AsyncFunction)を得るには、その種類の関数のサンプルを渡します。リフレクションのエラーと例外は、`Err(JsValue)` として境界を越えます。DataView の読み書きは直接の import を使い、符号付きと符号なしの 64 ビットの値を扱います。
- [ブラウザのテスト](../../platforms/web/rnkit-web-sdk/tests/browser/language.cjs)は、139 個のパスすべてを、ページの中での比較か、機能がないことの一致で確かめます。Chromium では 121 個が一致し 18 個がなく、Windows の Firefox では 125 個が一致し 14 個がなく、Playwright の WebKit では 117 個が一致し 22 個がありませんでした。13 個のプロキシのトラップすべて、Unicode の反復、両方のバイト順、範囲外のエラーも調べています。言語の検査だけを動かすには、SDK のテストランナーに `RNKIT_JS_BROWSER=firefox` か `RNKIT_JS_BROWSER=webkit` を渡します。
- 2 つのクレートは、どちらの表にもないものもバインドしています。web-sys では 287 個の型と 2,489 個のメンバーで、Firefox 独自のインターフェイスと、WebVR や `SVGPathSeg` のように標準から外れたものです。js-sys では 124 個の型と 525 個のメンバーで、ほとんどは、関数がオプションとして受け取るか返す単純なオブジェクトと、そのフィールド、文字列の enum です。

%%code 3%%

2 つのパッケージはデータで、中の何かが実行されることはありません。ツールは独自のパーサーで `.idl` ファイルを読み、知らない宣言があると止まります。そのため、後のバージョンに新しい書き方が現れても、行が抜けるのではなくエラーになります。クレートを書くのも、両方の表を書くのも、約 0.5 秒です。最後のコマンドは、`Cargo.lock` にあるクレートのバージョンからもう一度書き、すべてのバイトをリポジトリと比べます。

生成されたクレートについて確かめていることは、次のとおりです。

- `wasm32-unknown-unknown` 向けの型検査が通ります。すべての機能を付けた場合、`--cfg=web_sys_unstable_apis` を付けた場合と付けない場合、機能なしの場合、1,540 個の機能をそれぞれ単独で付けた場合です。
- ページの JavaScript を書くツール `wasm-bindgen` 0.2.130 が、クレート全体を受け付けます。このツールはモジュールに残っている import しか読まないので、すべての関数を残してエクスポートした状態でリンクします。すると、モジュールはクレートが宣言した JavaScript の関数をすべて import します。辞書の `new` の裏にある非公開のものを含めて 8,309 個の関数と、1,190 個の型です。ツールは、それぞれに JavaScript の関数を書きます。コマンドは[ワークフロー](../../.github/workflows/ci.yml)にあります。
- [`tests/browser`](../../platforms/web/rnkit-web-sdk/tests/browser) は、バインディングの種類ごとに 1 つを Chromium で呼び、答えを標準の記述と比べます。型、トレイト、名前空間、辞書、enum、定数、識別子にならない名前、添字、map と反復できる型が表すもの、Promise です。検査は 17 個あり、[例のスイッチ](../../examples/counter/src/platform.rs)も、もう 1 つのバインディングで `role` を設定しています。残りの関数を 1 つずつブラウザで呼ぶテストはありません。
