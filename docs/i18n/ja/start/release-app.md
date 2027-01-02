<!-- english: 81c4fc80910a -->
# アプリをリリースする

ストアへの提出や配布のためにアプリに署名し、アップロード前の確認をします。

## まず確認する

%%code 1%%

審査で拒否される点や、ユーザーの目に付く問題を教えてくれます。テンプレートのままの識別子、キットのアイコン、足りない鍵、自分のコンピューターを指したままの変数などです。`!` の行は助言で、`✗` の行はリリースを止めます。止める行が 1 つでも残っていれば、コマンドはエラーで終わります。

リリースする環境を `rnkit doctor ios --release --env staging` のように渡してください。

## バージョンを上げる

%%code 2%%

`version` は、ユーザーに見えるバージョンです。`build` はアップロードの通し番号で、ストアは同じ番号を 2 度受け付けません。[アプリの設定](settings.md#identifier-and-version)も参照してください。

## 署名する

%%code 3%%

`--signed` を付けなければ、これまでどおり署名なしで出力されます。

### iOS

%%code 4%%

Xcode がアプリに署名し、足りない証明書やプロファイルを作ります。Xcode の Settings、Accounts で一度サインインしておいてください。サーバーでは、代わりに App Store Connect のキーを渡します。

| 変数 | 値 |
| --- | --- |
| `RNKIT_APPLE_KEY` | `.p8` ファイルのパス |
| `RNKIT_APPLE_KEY_ID` | キーの ID |
| `RNKIT_APPLE_KEY_ISSUER` | キーの Issuer |

`.ipa` は [Transporter](https://apps.apple.com/app/transporter/id1450874784) で送ります。RNKit は何もアップロードしません。

iOS のビルドにはすべて、キットが使うシステム関数を書いた[プライバシーマニフェスト](https://developer.apple.com/documentation/bundleresources/privacy-manifest-files)が入ります。アプリが収集するものは、Apple の決めた名前で追加してください。

%%code 5%%

ホストの Xcode プロジェクトに `PrivacyInfo.xcprivacy` があれば、生成されたものの代わりに使われます。

### Android

アップロード鍵を一度だけ作り、コピーを保管します。Google Play は、次からのアップロードを同じ鍵でしか受け付けません。

%%code 6%%

%%code 7%%

パスワードは、絶対にファイルに書かないでください。`RNKIT_ANDROID_STORE_PASSWORD` を設定し、鍵に別のパスワードがあるなら `RNKIT_ANDROID_KEY_PASSWORD` も設定します。ホスト側で `signingConfig` を設定する方法も使えます。その場合はテーブルを省いてください。どちらの場合も、RNKit ができあがったものの署名を確認します。

### macOS

App Store の外で配るアプリには、`security find-identity -v -p codesigning` で表示される Developer ID 証明書を指定します。

%%code 8%%

さらに、Apple の確認も必要です。これがないと、macOS がユーザーに警告を出します。`xcrun notarytool store-credentials notes` でアカウントを保存し、`RNKIT_NOTARY_PROFILE=notes` を付けてビルドしてください。RNKit は結果を待ち、それをアプリに添付します。

### Windows

%%code 9%%

3 つの値は、すべてパートナーセンターに表示されます。Microsoft Store はパッケージに自分で署名するので、ストアには署名なしの MSIX で十分です。ほかの方法で配布する場合は、`RNKIT_WINDOWS_CERTIFICATE` に、サブジェクトが `publisher` と同じ `.pfx` ファイルを、`RNKIT_WINDOWS_CERTIFICATE_PASSWORD` にそのパスワードを設定します。

## シンボルを残す

リリースのたびに、iOS の dSYM、Android の `mapping.txt`、ストリップしていないライブラリをコピーしておいてください。これらがないと、[クラッシュレポート](../guide/crashes.md)はほとんど読めません。
