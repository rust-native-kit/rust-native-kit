<!-- english: 241de859a852 -->
# 0.4 へのアップグレード

Rust Native Kit 0.4 では、アプリのネイティブプロジェクトを最新に保てるようになり、API のどの部分の[互換性が保たれるか](./stability)も決まりました。バージョン 0.3 では、オプションの[ネットワーククライアントとクエリ](../guide/networking)と、インスペクションプロトコル 3 が加わっています。アプリ、CLI、DevTools、共有の UI クレートは、同じリリース系列で揃える必要があります。既存の 0.3 のプロジェクトは、再ビルドする準備ができるまで、固定したツールのまま使い続けられます。画面の形式は 7 のままです。

## crates.io のアプリをアップグレードする

いまのマニフェストとロックファイルを、バージョン管理に保存します。CLI を変える前に、このアプリの `rnkit dev` セッションを止めてください。次のコマンドは、アプリのワークスペースのマニフェストがあるフォルダで実行します。

%%code 1%%

`rnkit upgrade` は、アプリに加えて、アプリがパスで参照している同じ Git リポジトリ内のクレートも、それらが属するワークスペースごと更新します。`"0.3"` のような指定は `"0.4"` になり、`">=0.3, <0.5"` のような範囲はそのままです。`rnkit upgrade --check` は、対象のファイルを一覧にするだけで、何も書き込みません。

このコマンドは最新のリリースに合わせます。0.4.0 を正確に再現したいときは、`cargo install rnkit --version '=0.4.0' --locked` でその CLI をインストールします。既存の `[workspace.dependencies]` テーブルで、次のパッケージのうちアプリがすでに使っているもののバージョンを変えてください。`canvas` などの機能の指定は残します。

%%code 2%%

手で編集した後は `cargo update --workspace` を実行し、2 つの Cargo ファイルの変更を確認します。`"0.2"` や `"0.3"` を要求する共有の [UI パッケージ](../guide/parts)にも、0.4 に対応したリリースが必要です。`cargo tree -d` を実行すると、Rust の UI の型が 2 つのバージョンで混在していないかを確認できます。`rnkit context --json` の `lock.status` が `matching` になっていることを確かめ、リリースするターゲットをそれぞれビルドしてください。その後、`rnkit dev` のセッションを新しく始めます。

`scripts/install.sh` でビルドした CLI でも、このようなアプリをアップグレードできます。CLI がリリースより古ければ、crates.io のものに置き換わります。

## ネイティブプロジェクト

`hosts` の中のファイルは、アプリ側で管理するものです。`rnkit upgrade` は、ファイルが作られてからキットが加えた変更をマージし、自分で変えたところは残します。コミットの前に、通常のマージと同じように結果を確認してください。自分の変更とキットの変更が同じ行で重なった場合、ファイルには手を付けず、まだ足りない変更を表示します。同じコードの横に書いたコメントは残り、衝突とは見なされません。

`rnkit upgrade --check` と `rnkit doctor` は、古くなっているファイルを一覧にするだけで、何も書き込みません。以前の CLI から 0.4 に上げた場合、1 回目の実行はこの手順の前で終わるので、`rnkit upgrade` をもう一度実行してください。

## ローカルパスを使うアプリ

ローカルパスを使うアプリは、チェックアウトの内容に従います。パスかチェックアウトを更新し、その CLI をビルドし直してください。0.1.7 より前に生成したアプリをアップグレードするときは、画面の回転と、端まで広がるコンテンツのための[ネイティブホストの変更](../guide/layout#window-and-page-bounds)を確認してください。

## 0.3 からの移行

| コンパイラのメッセージ | 変えるところ |
| --- | --- |
| `non-exhaustive patterns: _ not covered` | `_` のアームを追加します。将来のリリースで増える値のためのものです。`Permission`、`PermissionStatus`、`Connection`、`Haptic`、`Curve`、`ImageFit`、`SheetHeight`、`DrawerMode`、`SocketState`、`ListError`、`NavigationError`、`ComputeError`、`PointerKind`、`GestureSignal`、`VisitKind` で起きることがあります。 |
| `cannot create non-exhaustive struct` | `GestureEvent`、`ScrollMetrics`、`CrashReport`、`TransferProgress`、`ImageCacheStats`、`NetworkEvent`、`NetworkPage` は、全体ではなく必要なフィールドを比べます。 |
| 独自のホストにある、`FieldCommand`、`Edit`、`SheetOptions`、`Font` の `match` または構造体リテラル | `FieldCommand::Tell` と `Select`、`Edit::Selected`、`SheetOptions::max_width`、`Font::underline` と `strikethrough` を追加します。 |
| 独自のレンダラーでの `expected Kind::SecretField` | `Kind::TextField` と同じように描き、文字を隠します。作成のオペコードは 37 です。`Command::Around` は 38 です。 |

ネイティブホストは、画面と一緒にビルドして出荷してください。0.3 のホストは、新しいコマンドを読めません。

## 0.2 からの移行

ネットワーク機能は、使いたい場合だけ有効にします。必要な Cargo の機能を選び、ネイティブのクライアントは `src/api.rs` に置いてください。共有のデータキャッシュは `#[model]` に移します。既存のアプリは、独自の通信手段を使い続けてもかまいません。新しい API 関数を登録するにはネイティブホストをビルドし直し、`rnkit ai` でアシスタント用ガイドを更新して、`rnkit dev` を起動し直します。インスペクタのプロトコルを直接扱うツールは、`network.since` と新しい `network` レスポンスに対応してください。

0.3 より前に生成したアプリで、Rust のソースに `rnkit_vm_guest` が出てくる場合は、次の lint 設定が必要になることがあります。既存の `[lints.rust]` テーブルがあれば、そこにまとめてください。

%%code 3%%

## 画面のコード

0.1 から移行する場合は、0.2 で入った次の変更も確認してください。

| 既存のコードまたは症状 | 変えるところ |
| --- | --- |
| `keyed(key, build)` | [`switch_view(key, build)`](../guide/layout#conditional-content) を使います。古い名前も、非推奨の警告付きでまだ動きます。差し替えをアニメーションにするには、[`.transition(...)`](../guide/animation#timing-and-view-replacement) を追加します。 |
| スライド中にコンテンツの両端が切れる | トランジションをページ全体にかけます。パディングは、各ページの中のコンテンツに付けます。 |
| 入力欄のフォーカスを外すためだけに、背景にタップハンドラを付けている | 標準の RNKit の画面では削除します。ページとシートで、[フォーカスの移動とキーボードのレイアウト](../guide/text-input#the-keyboard-on-a-phone)を確認してください。 |
| フッターをキーボードの後ろに残したい | 一番外側のスタックに `.keyboard_overlay(|| true)` を設定します。対応するモバイルのホストで、ルートをキーボードの上に縮めたい場合は、設定しないでおきます。 |
| スクロールするシートで、リストの上にハンドルが必要 | [高さを決めたシート](../guide/dialogs#choose-the-mobile-sheet-size-and-surface)を選び、`.floating_grabber(tint)` を呼びます。既存の `.grabber(bool)` も引き続き使えます。 |

独自のレンダラーでは、`SheetOptions::grabber` を `Option<SheetGrabber>` に変え、`Hidden`、`System`、`Floating { tint }` を使います。カーブで分岐するところでは、`Curve::Bezier` も扱ってください。新しく増えたレイアウトと装飾のフィールドは、必要に応じて `..Default::default()` で埋めます。兄弟がすべて揃っている必要がある処理は、`Renderer::finish_updates` まで遅らせます。[中断のテスト](../transition-testing)は、コンパイルした画面とリロードした画面の両方で実行してください。

## ストアのビルドと OTA

まだ配布中のアプリごとに、古いソースのリビジョン、CLI、ロックファイル、ストアビルドの記録を残しておきます。形式 6 のストアビルドは、形式 7 のアップデートを適用できません。そのビルド向けに修正を出すには、当時のツールで修正をパックし、当時の記録と照合します。

0.3.0 では、ネイティブアプリをビルドし直し、新しいストアビルドを記録してから出荷します。同じビルドのアプリに配布する前に、[OTA パッケージをその記録と照合](../ota#check-a-store-build)してください。
