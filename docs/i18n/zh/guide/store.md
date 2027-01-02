<!-- english: d77e4cacef45 -->
# 应用内购买

`rnkit-store` 包通过平台的商店销售商品和订阅：iOS 和 macOS 上是 StoreKit 2，Android 上是 Google Play Billing，Windows 上是 Microsoft Store。Web 没有这样的商店，所有调用都返回 `StoreError::Unsupported`。macOS 12 之前的系统也一样。

## 设置

%%code 1%%

在 App Store Connect、Play Console 和 Partner Center 中创建商品。请先在那里签署付费应用的协议，否则商店不会返回任何商品。

- **iOS、macOS**：为标识符开启 In-App Purchase。用沙盒账号或 TestFlight 测试。
- **Android**：先把签名的构建上传到测试轨道一次，并把自己添加为许可测试人员。这个包自带结算权限。
- **Windows**：应用必须以 MSIX 的形式从商店安装。商品用它们的 Store ID 指定。

## 显示商品并购买

%%code 2%%

请原样显示 `product.price`，货币已经由商店选好了。在 Google Play 上，一个订阅可以有多个基础方案，它们在 `product.offers` 中。把所选方案的令牌传给 `Order::offer`。

`account` 把购买与你服务中的账号关联起来。请使用服务器为该账号保存的随机 UUID，Apple 不接受其他内容。

## 接收其他购买

续订、在其他设备上的购买，以及之前未完成的付款，都会稍后到达。请从应用的第一个界面开始监听：

%%code 3%%

同一笔购买可能通知多次，`purchase` 已经返回过的也不例外。服务器再次收到时，不要重复发放。

## 完成每一笔购买

用户得到所购内容之后，调用 `finish`；金币这类会用完的商品，则调用 `consume`。如果两者都没有调用，Google Play 会在三天后退款。在此之前，每次启动时，这笔购买都会通过 `listen` 和 `purchases` 再次出现，所以即使中途崩溃，也不会丢失。

`purchases` 返回用户现在拥有的内容。请在应用中放一个“恢复购买”按钮，调用 `restore`。Apple 要求提供这个按钮，它会显示登录界面。

## 在服务器上验证凭证

应用运行在用户的设备上，可能被篡改。应用内拿到的商店结果用来决定界面显示什么就够了，但不能据此发放有实际成本的内容。请把 `purchase.proof` 发送到你的服务器，由服务器决定：

| `store` | 服务器要做什么 |
| --- | --- |
| `app_store` | 使用 Apple 的 App Store Server Library，沿证书链一直到 Apple 根证书，验证 `jws` 的签名。比较包标识符、商品和 `appAccountToken` |
| `google_play` | 用 `token` 查询 Google Play Developer API，并比较商品和账号。`signature` 是用你应用的密钥对 `purchase` 的签名 |
| Microsoft | 购买中没有凭证。把服务器的票据传给 `microsoft_store_key`，再用它返回的密钥查询 Microsoft Store |

请记录每一笔交易，避免同一份凭证解锁两个账号。应用关闭期间，订阅也可能到期、退款或进入宽限期。请让服务器订阅 App Store Server Notifications 和 Google Play 的实时通知。

## 不包含的功能

在 Google Play 上从一个订阅切换到另一个、由服务器签名的促销优惠、退款申请，以及商店之外的付款。
