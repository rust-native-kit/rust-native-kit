<!-- english: ec291bbbf936 -->
# ゲームをリリースする

%%code 1%%

Windows 向けは Windows で、iPhone と Mac 向けは Mac でビルドします。`--target ios-sim` はシミュレータ用です。`rnkit game doctor --target android` を使うと、ビルドを待つ前に、足りないものがわかります。

## game.json の設定

%%code 2%%

- **icon** は、1024 × 1024 の透明部分のない PNG です。
- **build** は、ストアにアップロードするたびに増やす必要があります。
- **orientation** は、`landscape`、`portrait`、`any` のいずれかです。
- **android** を設定すると、購入、ランキング、コントローラー、振動を使えるパッケージになります。新しいプロジェクトには最初から入っています。キーは[アプリ](/start/settings)の場合と同じです。

iPhone 向けのビルドには、データを収集しないことを示すプライバシーファイルが入ります。ゲームが何かを収集する場合は、自分の `PrivacyInfo.xcprivacy` をプロジェクトに入れてください。

## 購入

販売するものをストーリーファイルに並べます。名前は、ストアのプロダクト ID です。

%%code 3%%

ストアとやり取りするパッケージについては、[アプリ内課金](/guide/store)で説明しています。届いた購入ごとに、次のようにします。

1. `pending` なら待ちます。
2. `progress.deliver(&book.story, &purchase.product, &purchase.id)` を呼びます。ストアが同じ購入を 2 回知らせてきても、渡すのは 1 回だけです。
3. 保存します。その後で初めて、`finish` でストアに知らせます。何度でも買えるものなら `consume` を使います。

高価なものは、自分のサーバーで検証してください。

## ランキング

Game Center と Google Play Games については、[ランキングと実績](/guide/scores)で説明しています。

## 動作確認の状況

| | 状況 |
| --- | --- |
| Mac (Apple silicon) | ゲーム、Studio、パッケージ |
| Windows と Direct3D 12 | ゲーム、Studio、パッケージ |
| iPhone 17 | 単独のゲームとアプリに組み込んだゲーム、60 fps と 120 fps |
| Android | エミュレータのみ。実機ではまだ試していません。 |
| Linux | サーバーとツール。プレイヤー向けのパッケージはありません。 |
| Web | 非対応 |

コントローラーの振動と、ストアに出したゲームでの購入とランキングは、実装済みでコンパイルもできますが、実環境ではまだ試していません。広告用のパッケージは、まだありません。

未解決の問題が 1 つあります。2027 年 1 月、数時間にわたるテストの間に、iPhone が 1 度だけ勝手に再起動しました。原因はわかっておらず、その後は起きていません。

まだ若いエンジンなので、Rust API の名前はこれからも変わることがあります。いつ変わったかは、[変更履歴](https://github.com/rust-native-kit/rust-native-kit/blob/main/CHANGELOG.md)でわかります。
