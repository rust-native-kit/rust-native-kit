<!-- english: 55d0dbc25fd8 -->
# Apple 绑定

AppKit、UIKit，以及 macOS 和 iOS SDK 的其他部分。

macOS 和 iOS 的绑定分两部分：一是 [objc2](https://docs.rs/objc2) 的框架 crate，每个框架一个；二是 `rnkit-apple-sdk`，补上前者缺少的内容，由 `tools/rnkit-codegen` 生成。这个工具和 Apple 制作文档时一样，用 clang 读取每个框架的头文件，再到 objc2 的源码中逐个查找声明，找不到的就生成绑定。[`api-macos.tsv`](../../platforms/apple/api-macos.tsv) 和 [`api-ios.tsv`](../../platforms/apple/api-ios.tsv) 列出了每个声明的 Rust 路径和该路径需要的 Cargo feature，没有路径时则说明原因。

| SDK 27.2 | 框架 | 有头文件 | 有 crate | 声明 | 直接使用 objc2 | 使用 `rnkit-apple-sdk` | 有 Rust 路径 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| macOS | 332 | 230 | 159 | 205,859 | 112,717 | 85,780 | 198,497 (96.4%) |
| iOS | 314 | 205 | 144 | 127,502 | 84,386 | 40,598 | 124,984 (98.0%) |

有些 selector 在 SDK 中明确允许返回 nil，上游的方法却要求必须有值。这样的声明在每个目标平台上有 20 个，生成器为它们提供了单独的扩展方法，名称以 `_nullable` 结尾。例如，在 iOS 或 macOS 26 及以上，导入 `rnkit_apple_sdk::Photos::PHAssetExt`，并在 unsafe 块中使用 `asset.addedDate_nullable()`。空资源返回 `None`。上游类型原来的固有方法还在。如果同名，Rust 会优先选中它，所以这里用了不同的名称。SDK 中有歧义的签名、可选的输入和原始指针需要另行审查。签名清单会保留原来的差异，方便查看。

GameKit 可能会转发类的方法表中没有的 getter。有十个已知可为空的 getter 属于这种情况：调试构建在查找失败时，会先检查实例能否响应以及签名，再使用 `performSelector:`。只有不带参数、返回非自有对象的 getter 才符合条件。发布构建会直接发送 getter。[SDK 示例测试](../../platforms/apple/rnkit-apple/tests/sdk.rs)会写入并读回一个离线的 `GKAchievement` 标识符。方法表中缺失的条目仍会全部列在运行时清单里，包括那些必须有实例才能检查的 getter。

%%code 1%%

- 声明包括类、协议、方法、属性及其 setter、枚举及其每个值、结构体及其每个字段、函数、常量，以及头文件提供给 Objective-C 和 C 的宏。所用的 crate 是 objc2 0.6.5 和 0.3.2 版的 180 个框架 crate。
- 两个 SDK 的所有类、协议和枚举都有 Rust 路径：macOS 上有 5,196 个类、1,050 个协议和 3,057 个枚举，iOS 上分别是 5,480、1,141 和 2,885。工具包用来绘制的框架几乎完整：AppKit 的 14,153 个声明中有 14,125 个，UIKit 的 12,269 个中有 12,220 个，macOS 上 Foundation 的 7,904 个中有 7,605 个。
- 每个框架都是 `rnkit-apple-sdk` 的一个模块，由同名的 Cargo feature 控制，共 193 个，`all` 会启用全部。每个 feature 都能单独编译，并会带上该模块用到的 objc2 crate。`rust_native::macos::sdk` 和 `rust_native::ios::sdk` 就是这个 crate，应用依赖它来选择需要的 feature。
- objc2 的 crate 已有的类型，仍使用那个 crate 的类型。类中缺少的内容放在 trait 里，例如 `NSView` 的 `NSViewExt`，引入 trait 之后就能使用其中的方法。协议中缺少的内容也放在 trait 里，遵循该协议的所有类型都有它，例如 `MTLDevice` 的 `MTLDeviceExt`。类的 trait 有 405 个，协议的有 94 个。没有 crate 的框架，是一个包含自己类型的模块：Matter 有 26,305 个声明，其中 26,294 个已绑定。
- 所有方法和函数都是 `unsafe`，因为头文件没有说明怎样调用才是安全的。方法返回的对象是 `Retained`。C 函数返回的是指针，因为头文件没有说明对象归谁所有。
- 表示数字或文字的宏会变成常量，类型与 C 中的相同：macOS 上有 11,534 个，iOS 上有 1,611 个，其中包括 OpenGL、OpenCL 和 IOKit 的常量。objc2 的 crate 中另有 2,306 个和 939 个。每个值由 clang 针对 arm64 算出。C 的文字是 `&CStr`。`@".."` 和 `CFSTR("..")` 会创建对象，而 Rust 常量不能是对象，所以改为文字本身（`&str`）。宏向 CoreFoundation 取得的 UUID，则改为 16 个字节。表示自身所在文件或行号的宏不包含在内。
- 函数和变量只有在 SDK 的库中确实存在时才会绑定。macOS 有 729 个函数只出现在头文件里，任何库都没有，所以没有绑定。
- iOS 模拟器缺少 SDK 中的 29 个框架。需要它们的 6 个模块（包括 MetalFX 和 ScreenCaptureKit）不会进入模拟器构建，所以 `all` 在那里也能链接。
- macOS 上有 7,362 个声明没有绑定，iOS 上有 2,518 个。数量最多的几类是：带参数的宏（1,753 和 395），表示类型、编译器标记或代码的宏（1,165 和 675），使用处理器向量的函数和方法（732 和 474），由头文件自己定义的函数（537 和 419），以及占用数字中若干位的字段（705 和 10）。每一行都注明了所属类别。
- 对于没有头文件的模块，Clang 表中各保留一行。混合框架中的 Swift 声明、Swift 框架和 SDK overlay，由 [Swift SDK 目录](../swift.md)单独涵盖。
- C 库、Objective-C 运行时和 libdispatch 位于框架之外的 `usr/include` 下，不在表中。框架用到的相关结构体在模块 `c` 中。

%%code 2%%

第一条命令生成一个依赖所有框架 crate 的包。第二条把它们的源码下载到 `target`，不影响本机的 registry。第三条生成 crate 和两张表，需要 Xcode，大约三分钟。无法单独编译的头文件会跳过，并在表中注明。macOS 有两个框架完全不读取：使用 C++ 的 DriverKit，以及 Kernel。第四条命令在别处重新生成全部内容，并与仓库逐字节比较。

把 `SIMULATOR_UDID` 设为已启动的 iOS 模拟器的标识符。最后一条命令会找出模拟器 SDK 中有、但这个运行时缺少的框架，并在这次测试构建中排除对应的 feature。使用 27.2 SDK 和 iOS 26.2 时，它们是 `LinkSecurity` 和 `StateReporting`。应用应该只选择它支持的最低系统版本上可用的 feature。强链接的框架一旦缺失，应用可能还没执行到可用性检查，就在加载阶段停止了。

[PencilKit 集成测试](../../platforms/apple/rnkit-ios/tests/pencilkit.rs)在主线程上运行。它在 Rust 中创建一笔，放到原生的 `PKCanvasView` 上，保存绘图，再检查解码后的点和压力。运行器会创建一个带标识符的临时包，让 PencilKit 能保存绘图的副本状态。测试同时使用 `rnkit_apple_sdk::PencilKit` 和 `objc2_pencil_kit`。构造笔画需要 iOS 14，只有单独检查 `substrokeWithRange:` 时才需要 iOS 27。测试使用由程序生成的采样，不测量手写笔延迟。

在 iOS 26.2 上，`CPNavigationWaypoint` 的两个 selector 和 `PKStroke` 的一个 selector 已经存在，但类型不兼容。它们正式公开的版本是 iOS 26.4（CarPlay）和 iOS 27（PencilKit）。生成的代码会检查系统版本，版本太低就直接 panic，不会真的调用。所以使用之前请先检查可用性。测试会单独统计它们。`PHAsset` 中关于调整和播放的 getter，会对每个 selector 检查一次结果的编码，以便同时支持旧的 unsigned short 和 SDK 中的 `NSInteger`。SDK 测试会在空资源上读取这两个值。

对生成的 crate 做了以下检查：

- 启用全部 feature 后，在 macOS、iOS 和 iOS 模拟器上都通过类型检查。每个结构体的布局与 clang 针对 arm64 得出的一致，如果 Rust 结构体的布局不同，就无法在 arm64 上编译。
- [macOS 运行时检查](../../platforms/apple/rnkit-apple-sdk/tests/runtime_macos.rs)在 macOS 27.2.1 上检查了 20,646 个方法以及 10,097 个函数和变量。[iOS 检查](../../platforms/apple/rnkit-apple-sdk/tests/runtime_ios.rs)在 27.2 模拟器上检查了 22,199 个方法以及 4,889 个函数和变量。引用的所有符号在这两个运行时上都存在。凡是能在声明它的类上找到的方法，编码全部一致。找不到的，macOS 上有 120 个方法。模拟器上有 10 个类不可用，涉及 30 个方法，另外还有 50 个 selector 找不到。协议和子类的结果单独报告。
- 在 26.2 模拟器上，上述缩减后的 feature 组合缺少 148 个符号。使用相同 feature 组合的同一个二进制文件在 27.2 上再次检查，4,889 个全部存在。可见 SDK 中有声明，不等于目标系统上就能用。调用较新的函数或访问变量之前，请检查系统版本。
- `rnkit_apple_sdk::class_available::<T>()` 按名称查找 Objective-C 类，不通过 `T::class()` 取得类对象，前提是所属框架已经加载。有些可选的实例方法带有生成的 `supports_…` 探测函数，请用实际的接收者来检查。例如 AppKit 扩展认为 `commitEditing` 返回布尔值，但有五个子类的实现没有返回值。所以这类调用在发布构建中也会检查接收者的签名。[SDK 测试](../../platforms/apple/rnkit-apple/tests/sdk.rs)涵盖了缺失、不兼容和兼容的接收者。其他没有检查的调用，仍要按文档进行安全性和可用性检查。
- 对象按自己实际的类来响应消息，所以测试还会检查系统中派生自这些类的每个子类。`NSUUID` 的问题就是这样发现的：头文件写的是数组，对象实际接收的却是字节指针。crate 中的两个方法已经改用指针。
- 测试还检查协议的方法，macOS 上 459 个，模拟器中 518 个。遵循协议并自己实现了方法的类，也都逐一检查。协议只有被已加载的代码用到时，才会出现在运行时里。因此 macOS 上缺 31 个协议、120 个方法，模拟器中缺 55 个协议、167 个方法。`AudioUnit` 的问题也是这样发现的：在 macOS 头文件中，它是指向某个 Carbon 结构体的指针；在系统和 objc2 的 crate 中，它指向另一个结构体。绑定以 crate 的类型为准。
- crate 中的每种 block 类型都必须能由 Rust 闭包转换而来，macOS 上有 306 种，iOS 上有 371 种。测试把它们全部列出，由编译器检查。也正因如此，block 中 C 的 `bool` 使用 objc2 的 `Bool`。
- `rnkit-apple` 的 [`tests/sdk.rs`](../../platforms/apple/rnkit-apple/tests/sdk.rs) 对每一类各调用一个，并检查返回的内容：读取配对码的 Matter 类、会调用 block 的 Network 函数、接收数组的方法、Accelerate 内部库的函数、通过 trait 添加到 AVFoundation 协议的方法，以及五种宏。它在 macOS 和 iOS 模拟器中都通过。
- 没有检查的内容：运行时中没有的协议、x86_64 上的布局和宏的值、iOS 真机，以及 Mac Catalyst。

## Swift SDK 绑定

通过 [rnkit-swift-sdk](../../platforms/apple/rnkit-swift-sdk/Cargo.toml) 的 Cargo feature 选择 Apple 框架，构建时只生成需要的模块。[Swift 指南](../swift.md)介绍了所有权、部署版本、PencilKit 绘图示例，以及对表、导出函数和运行时行为的独立检查。[macOS](../../platforms/apple/rnkit-swift-sdk/api-macos.tsv) 和 [iOS](../../platforms/apple/rnkit-swift-sdk/api-ios.tsv) 的表说明了每个跳过的 Swift 声明的原因。[模拟器差异](../../platforms/apple/rnkit-swift-sdk/simulator.tsv)精确到单个方法。


## 开发签名

CLI 会保留 Xcode 的模拟器签名，所以模拟器中的应用可以使用 Keychain。真机归档仍需要你自己的分发签名设置。

macOS 调试包默认使用 ad hoc 签名。这种签名只认某一次构建，所以重新构建原生应用后，macOS 可能又会询问 Keychain 的访问权限。参见 [Apple 对代码身份的说明](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements)。

想要稳定的开发身份，可以指定本机 Apple Development 证书的名称或标识符。

%%code 3%%

有多个匹配时，请使用完整的身份。RNKit 会把这个选择传给 `codesign`，用于调试应用和嵌入的 Swift 兼容库。签名失败时，构建会停止。这项设置不影响发布签名、iOS 和其他宿主。如果之前使用的是其他身份，系统可能还需要一次性的授权。请不要提交与个人相关的设置。
