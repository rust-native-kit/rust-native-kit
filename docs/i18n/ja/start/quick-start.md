<!-- english: 58308258d2c6 -->
# クイックスタート

数個のコマンドで、アプリを作って動かせます。必要なツールが一番少ないので、最初は Web で試すのがおすすめです。

## 1. インストール

[Rust](https://rustup.rs) が必要です。Web 向けには [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/) も使います。

%%code 1%%

`rnkit doctor` を実行すると、各プラットフォームのツールが揃っているかを確認できます。足りないツールがあればインストール用のコマンドが表示され、その場で実行するかどうかを選べます。

すでにアプリがある場合は、プロジェクトを移行したり OTA アップデートを公開したりする前に、[0.4 へのアップグレード](./upgrade)を読んでください。

## 2. アプリを作る

%%code 2%%

矢印キーと Space でプラットフォームを選びます。作成されたアプリには、2 つのタブと詳細画面が最初から入っています。

## 3. 実行する

%%code 3%%

`web` の代わりに `ios`、`android`、`macos`、`windows` も使えます。iOS と Android では、使うスマートフォン、タブレット、シミュレータを選ぶ画面が出ます。コマンドを動かしたままファイルを保存すると、変更がアプリに反映されます。

## プラットフォームごとに必要なツール

| プラットフォーム | 必要なもの |
| --- | --- |
| Web | wasm-pack と、Rust の `wasm32-unknown-unknown` ターゲット |
| iOS | Xcode を入れた Mac |
| macOS | Xcode を入れた Mac |
| Android | JDK 17、Android SDK 36、NDK 27.1、Gradle 9.4.1 |
| Windows | Windows x64 と MSVC、Windows SDK、.NET 8 SDK |

正確なバージョンとビルドの出力先は、[プロジェクトを作る](projects.md)にあります。

## 次に読むもの

- [最初のアプリを作る](first-app.md): 手順を追って進めます。
- [状態](../guide/state.md)と[レイアウト](../guide/layout.md): 基本の仕組みがわかります。
- [新しいアプリの中身](projects.md#what-you-start-with): 最初から入っているものを説明します。
