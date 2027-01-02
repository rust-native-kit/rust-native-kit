<!-- english: 5382d01878a7 -->
# 排行榜与成就

`rnkit-scores` 包在 iOS 和 macOS 上把分数和成就发送到 Game Center，在 Android 上发送到 Google Play Games。Windows、Linux 和 Web 没有这样的服务，所有调用都返回 `ScoresError::Unsupported`。macOS 12 之前的系统也一样。

## 设置

%%code 1%%

- **iOS、macOS**：为标识符开启 Game Center，并在 App Store Connect 中创建排行榜和成就。
- **Android**：在 Play Console 的 Play Games Services 下创建游戏，并在那里填写构建的签名。如果成就要分步上报，把它设为 100 步的增量成就。

## 使用

%%code 2%%

游戏启动时调用一次 `sign_in`。没有登录时，其他调用都返回 `ScoresError::SignedOut`，游戏可以照常进行。`show_board` 和 `show_achievements` 打开由系统绘制的页面。

分数来自玩家自己的设备，可以伪造。如果分数关系到有价值的奖励，请在自己的服务器上核验。
