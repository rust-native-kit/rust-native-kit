<!-- english: ec291bbbf936 -->
# 发布游戏

%%code 1%%

Windows 版要在 Windows 上构建，iPhone 版和 Mac 版要在 Mac 上构建。`--target ios-sim` 用于模拟器。`rnkit game doctor --target android` 会提前告诉你缺少什么，不用等构建失败才发现。

## game.json 中的设置

%%code 2%%

- **icon** 是 1024 × 1024 的 PNG，不含透明部分。
- **build** 在每次上传到商店时都必须增大。
- **orientation** 是 `landscape`、`portrait` 或 `any`。
- **android** 生成的包支持购买、排行榜、手柄和振动。新项目默认带有这一项，其中的键与[应用](/start/settings)相同。

iPhone 构建中包含一个隐私文件，声明不收集任何数据。如果你的游戏会收集数据，请把你自己的 `PrivacyInfo.xcprivacy` 放进项目。

## 购买

在故事文件中列出你出售的内容。名称要与商店的商品 id 一致。

%%code 3%%

[应用内购买](/guide/store)介绍了与商店通信的包。对于收到的每一笔购买：

1. 如果是 `pending`，就等待。
2. 调用 `progress.deliver(&book.story, &purchase.product, &purchase.id)`。即使商店重复通知，也只会发放一次。
3. 存档。之后才用 `finish` 通知商店；如果是可以重复购买的商品，则用 `consume`。

贵重的商品请在你自己的服务器上核验。

## 排行榜

[排行榜与成就](/guide/scores)介绍了 Game Center 和 Google Play Games。

## 测试情况

| | 状态 |
| --- | --- |
| Mac（Apple 芯片） | 游戏、Studio、安装包 |
| Windows，使用 Direct3D 12 | 游戏、Studio、安装包 |
| iPhone 17 | 独立的游戏和应用中的游戏，每秒 60 和 120 帧 |
| Android | 只在模拟器中测试过，还没有在真机上测试。 |
| Linux | 服务器和工具。没有面向玩家的安装包。 |
| Web | 不支持 |

以下功能已经写好并能编译，但还没有在真实环境中测试：手柄振动，以及游戏在商店中的购买和排行榜。目前还没有广告相关的包。

有一个问题尚未解决：2027 年 1 月，在持续数小时的测试中，iPhone 自行重启过一次。原因不明，之后没有再发生。

引擎还很年轻。Rust API 中的名称仍可能改变，改动会写在[更新日志](https://github.com/rust-native-kit/rust-native-kit/blob/main/CHANGELOG.md)里。
