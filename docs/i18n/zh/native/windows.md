<!-- english: c8a63d64376b -->
# Windows 绑定

从 Rust 调用 WinUI 3 和 Windows App SDK。

`platforms/windows/rnkit-windows-sdk` 由 `tools/rnkit-codegen` 根据 Windows App SDK 1.8 的元数据生成，其中包括 WinUI 3 和 WebView2。凡是代码能用到的声明，共 20,506 个，全部都有绑定：1,346 个类、2,719 个接口、59 个委托、441 个枚举和 29 个结构体，以及它们的构造函数、方法和字段。元数据中总共有 20,563 个声明，其余 57 个是注解和版本标记。[`api.tsv`](../../platforms/windows/rnkit-windows-sdk/api.tsv) 列出了每个声明的 Rust 名称和所需的 feature。

方法的键包含声明它的接口、参数类型和返回类型。请用 `type`、`kind` 和 `key` 的组合作为索引。生成绑定时，会先确定方法由哪个接口实现，再给重载编号。无法确定的方法会报告为未解析。


- 代码由 Microsoft 的生成器 `windows-bindgen` 生成，所以类型和调用与 `windows` crate 一致。`rnkit-codegen` 负责查找元数据，补上该生成器对 `Windows.*` 之外的库所缺少的内容（Cargo feature，以及它漏掉的一个条件），最后再对照元数据检查结果。
- 系统本身，也就是 `Windows` 下的所有命名空间，使用的是 `windows` crate。`rnkit_windows_sdk::Windows` 就是这个 crate，所以签名中的 `Uri` 或 `Color` 就是应用已有的类型。只有该 crate 没有包含的 `Windows.UI.Xaml.Interop` 是生成的。
- 每个命名空间是一个 Cargo feature，例如 `Microsoft.UI.Xaml.Controls` 对应 `UI_Xaml_Controls`。启用一个 feature，会同时启用它的上级命名空间，以及其中类型的基类所在的命名空间。所以只要命名空间已启用，里面的类型就都能用。调用方法时，签名中各类型所在的命名空间也要启用。
- 默认的 Windows 宿主会构建它需要的控件。要通过 `rust_native::windows::sdk` 调用更多方法，启用 `rust-native-kit` 的 `windows-controls` feature。要直接选择更多命名空间，依赖相同版本的 `rnkit-windows-sdk`，并使用它公开的 Cargo feature。Cargo 会合并这些请求，Rust 类型和接口布局保持一致。以 `_rnkit_` 开头的 feature 仅供适配器使用。参见[发布构建的测量结果](../benchmarks.md#windows-control-bindings)。
- 事件是一个接收闭包的方法，它返回 `EventRevoker`，丢弃后就会移除处理函数。元数据中的 486 个 `remove_` 方法都由此覆盖。
- Rust 可以通过 `_Impl` trait 和 `windows-core` 的 `implement` 宏，实现全部 124 个开放接口和 42 个可重写接口，并能用闭包创建全部 59 个委托。要从类派生 Rust 类型，使用 `compose`。SDK 为派生类提供的 365 个构造函数都支持它。
- Windows 可能从任何线程调用事件处理函数和实现了其接口的类型，所以 `windows-core` 要求它们是 `Send` 和 `Sync`。而界面的状态和控件的引用都不满足。需要在处理函数中使用它们时，用 `windows::on_event` 添加；在其他地方，用 `windows::Local` 包装。`Local::try_get()` 在 UI 线程上返回 `Rc` 守卫，在其他线程上返回 `None`。在错误的线程上调用 `get()` 会 panic。跨线程的释放，由所有者在下次访问或线程退出时处理。Android 的本地回调使用相同的存储方式。

%%code 1%%

还原命令把同一 SDK 版本的包放进单独的文件夹，供生成器读取。第二条命令进行生成。第三条在别处重新生成，并与仓库逐字节比较。检查命令在任何系统上都能在大约一分钟内编译全部 116 个 feature。这个 crate 在其他平台上是空的，所以命令指定了 Windows 目标平台，并且只做类型检查，不链接。最后一条命令要在 Windows 上运行，测试一个委托和一个由 Rust 实现的接口，不需要安装 Windows App SDK 运行时。两个测试都在 x64 Windows 上通过。WinUI 宿主也在交互式桌面上通过了全部三项检查。自定义派生类仍需要单独的运行时测试。
