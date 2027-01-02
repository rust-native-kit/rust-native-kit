<!-- english: 81c4fc80910a -->
# 发布应用

给应用签名，用于上架商店或分发到其他电脑，并在上传前做好检查。

## 先检查

%%code 1%%

它会指出商店会拒绝或用户会注意到的问题：模板自带的标识符、工具包的默认图标、缺少的密钥，或者指向你自己电脑的变量。带 `!` 的行是建议，带 `✗` 的行会阻止发布。只要还有阻止发布的问题，命令就以错误结束。

检查时请指定要发布的环境：`rnkit doctor ios --release --env staging`。

## 提高版本号

%%code 2%%

`version` 是用户看到的版本。`build` 是上传的编号，商店对每个编号只接受一次。参见[应用设置](settings.md#identifier-and-version)。

## 签名

%%code 3%%

不加 `--signed` 时，产物和以前一样不签名。

### iOS

%%code 4%%

Xcode 会为应用签名，并在缺少证书或描述文件时自动创建。你只需在 Xcode 的 Settings、Accounts 中登录一次。在服务器上，则改用 App Store Connect 的密钥：

| 变量 | 值 |
| --- | --- |
| `RNKIT_APPLE_KEY` | `.p8` 文件的路径 |
| `RNKIT_APPLE_KEY_ID` | 密钥的 ID |
| `RNKIT_APPLE_KEY_ISSUER` | 密钥的签发者 |

用 [Transporter](https://apps.apple.com/app/transporter/id1450874784) 上传 `.ipa`。RNKit 不会上传任何东西。

每个 iOS 构建都包含一份[隐私清单](https://developer.apple.com/documentation/bundleresources/privacy-manifest-files)，列出工具包使用的系统函数。如果你的应用会收集数据，请用 Apple 规定的名称补充：

%%code 5%%

宿主的 Xcode 项目中如果有 `PrivacyInfo.xcprivacy`，就用它代替生成的文件。

### Android

上传密钥只需创建一次，并且一定要留好副本。以后的上传必须使用同一个密钥，Google Play 才会接受。

%%code 6%%

%%code 7%%

密码不会写进任何文件。请设置 `RNKIT_ANDROID_STORE_PASSWORD`；如果密钥有单独的密码，再设置 `RNKIT_ANDROID_KEY_PASSWORD`。宿主自己设置 `signingConfig` 也可以，这时不要写这个表。无论哪种方式，RNKit 都会检查产物的签名。

### macOS

在 App Store 之外分发时，从 `security find-identity -v -p codesigning` 的结果中选一个 Developer ID 证书填写：

%%code 8%%

应用还必须经过 Apple 公证，否则 macOS 会向用户发出警告。先用 `xcrun notarytool store-credentials notes` 保存账号，再用 `RNKIT_NOTARY_PROFILE=notes` 构建。RNKit 会等待公证结果，并把它附加到应用上。

### Windows

%%code 9%%

这三个值都能在 Partner Center 中看到。Microsoft Store 会自己为包签名，所以上传未签名的 MSIX 就够了。如果通过其他途径下载，请把 `RNKIT_WINDOWS_CERTIFICATE` 设为一个 `.pfx` 文件，它的使用者名称必须与 `publisher` 一致，再把 `RNKIT_WINDOWS_CERTIFICATE_PASSWORD` 设为它的密码。

## 保留符号文件

每次发布都要保存 iOS 的 dSYM、Android 的 `mapping.txt` 和未去除符号的库。没有它们，[崩溃报告](../guide/crashes.md)很难看懂。
