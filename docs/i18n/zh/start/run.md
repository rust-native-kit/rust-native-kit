<!-- english: 579bc3a85992 -->
# 运行和编辑应用

选择设备，让应用一直运行，边改边看。本页也说明哪些修改保存后能直接生效。

%%code 1%%

这些命令在应用内的任何文件夹中都能使用。

`dev --locked` 可以在原生进程中[重新加载界面](hot-reload.md)。它按应用锁定的版本下载缺少的界面依赖。需要离线工作时，请在联网时先运行 `cargo fetch --locked`。访问本机 HTTP 服务时，`rust_native::dev::local_server(8080)` 在标准 Android 模拟器上返回 `http://10.0.2.2:8080`，在其他宿主上返回 `http://127.0.0.1:8080`。真机需要填写它能访问到的服务器地址。

## `rnkit dev` 运行时的按键

保存文件就会重新加载应用，其余操作用下面的按键。

| 按键 | 作用 |
| --- | --- |
| `r` | 重新构建源码并重新加载应用，保留状态 |
| `R` | 重新构建原生应用，并以全新的状态启动 |
| `d` | 为这个应用打开 [DevTools](../devtools.md) |
| `h` | 显示按键说明 |
| `q` | 结束会话 |

如果新代码在启动时 panic，应用会保留上一个正常的界面。改好代码再保存就行。

## 查看应用的打印输出

在所有平台上，`println!`、`eprintln!`、`dbg!` 和 panic 消息都会显示在同一个终端里，并带有 `app |` 标记。在 Web 上，`console.log` 和浏览器错误也会显示。

%%code 2%%

在 iPhone 真机上，输出依赖 `rnkit dev` 通过 USB 或 Wi-Fi 建立的实时连接。发布版不会在终端里打印任何内容。

## 选择设备

`rnkit devices` 列出可以使用的手机和模拟器，没有窗口的模拟器会带上标记。一台设备同一时间只能由一个会话使用。新会话会接管设备，旧会话自动结束。

在交互式终端中，`rnkit dev ios` 和 `rnkit run ios` 会列出已配对的 iPhone、iPad 和可用的模拟器。输入型号、系统版本或 ID 开头可以筛选，按回车确认。真机需要与 Xcode 配对、开启开发者模式，并有 Apple Development 证书，`rnkit doctor ios` 会检查这三项。如果没有适用于该应用的签名描述文件，CLI 会提议通过 Xcode 创建一个，这会在你的 Apple 账号中注册应用和设备。如果你属于多个团队，请在 [`[package.metadata.rnkit.ios]`](settings.md) 下设置 `team`。CLI 签名的是一份临时副本。iOS 设备服务支持 USB 设备和已与 Xcode 配对的无线设备。

在 Android 上，可以选择已授权的 adb 设备、正在运行的模拟器或已安装的 AVD。选中未启动的 AVD 时，CLI 会启动它。无线设备必须事先配对，并且能被 adb 看到。运行 `rnkit devices ios` 或 `rnkit devices android` 可以查看用于选择的 ID。无人值守时，请传入 `--device ID`。会话运行期间会一直使用选定的设备。UI 测试使用已启动的模拟器和已授权的 adb 设备。

`rnkit test` 在应用工作区中运行 Cargo 测试。明确指定目标平台时，测试之后还会构建宿主。给出 [UI 测试场景](../testing.md)的名称，就会启动构建好的应用并验证它的行为。新应用的 `open_details` 场景通过宿主的无障碍接口或浏览器驱动打开详情界面，再返回。

要做[视觉回归测试](../testing.md#compare-rendered-pixels)，在一个稳定的断言之后加上 `app.element("note.title").expect_snapshot("title")`，并用 `--snapshots` 选择一个配置。第一次运行会保存待审图片，并报告缺少参考图。再次运行时，会把像素与审核过的图片进行比较。[布局示例](../../scripts/layout/README.md)同时包含距离检查和裁剪比较。

`rnkit dev` 会监视应用源码、资源、manifest、锁文件和所选宿主。本地依赖用 `--watch PATH` 添加。想试试原地更新，可以把阅读器往后翻两页，然后只修改 `src/screens/reader.rs` 中 `button("Next page")` 的标题。做这个实验时不要改动测试断言。保存后，按钮应该还是原来那个对象，阅读器也应该停在第 3 页。

- 在 `#[screen]` 和 `#[component]` 中，可以原地修改的有：`text`、`button` 和 `.label(...)` 中直接写出的文字、RGB 颜色、圆角、阴影高度、标签字号，以及行和列统一的间距与内边距。这种方式支持直接调用的构造函数和内置的容器宏。如果值来自闭包或常量，仍由 Rust 控制。
- `Patched` 表示只把属性改动发给了运行中的 guest。`Updated` 表示操作、辅助函数或视图结构有变化，重新编译后替换了整个 guest。两种情况下，宿主都不会中断。原生宿主、依赖和资源的改动可能触发完整构建。出现编译错误时，改好再保存就会继续。
- 每个属性改动都带有构建 ID、源码坐标、原值、带类型的新值和递增的序号。新打开的浏览器标签页会收到当前的 guest 和最新快照。原生平台上，CLI 显示的耗时包括编译和宿主确认。浏览器则不同，CLI 计时结束时，浏览器还没有应用改动。两种计时都不包括画面真正显示出来的时间。
- 对于不敏感的小数据，可以用 `let page = rust_native::dev::state("reader.page", 1, || 1_u32);` 主动保留。新版本构建成功后，旧应用读取这个值；如果键、Rust 类型和版本都一致，新应用会恢复它一次。每个挂载的实例都要使用唯一且稳定的键。值的含义改变时，请增大版本号。值必须能用 `Display` 和 `FromStr` 来回转换。重复、缺失、无法解析或不兼容的条目会使用初始值。键最多 160 字节，值最多 8 KiB，编码后的全部数据最多 64 KiB。绝不要放入凭据或个人数据。原生宿主使用临时文件或应用缓存，Web 的每个标签页使用各自的会话存储。
- 保存时会重新检查改动过的 Rust 文件，以及之前没有处理完的修改。原生宿主确认补丁时，会报告有多少个已挂载的位置发生了改变，恢复原值也计算在内。这个确认发生在系统合成画面之前。
- 只有开发命令会启用 `live` feature，发布版的入口不包含实时注册。`rnkit run` 和 `rnkit build` 使用普通宿主，不带文件监视。原生源文件始终归应用所有。

想在本地试用生成的 Web 阅读器，请按[浏览器工作流](../../.github/workflows/ci.yml)安装 Playwright，然后在工具包根目录运行 `NODE_PATH="$PWD/target/browser-tests/node_modules" RNKIT_CHECK_BROWSER=1 sh tools/rnkit/check-build.sh web`。

## 预览结构上的改动

先安装 Rust 目标 `wasm32-unknown-unknown`，再运行 `rnkit dev ios`、`rnkit dev android`、`rnkit dev macos`、`rnkit dev windows` 或 `rnkit dev web`。看到 `VM ready` 之后，可以试着修改回调、添加按钮或调整布局。如果应用需要不同的宿主，CLI 会说明它改用了原生构建。选择手机的方法见[设备指南](../sdk.md#choose-a-development-device)。

如果新旧 guest 兼容，替换后可以保留选中的标签页、详情路由、受支持的界面参数和能唯一识别的滚动位置。可能会重置的有：原生焦点、任意对象、返回结果的路由，以及无法区分的滚动视图。请在目标平台上测试你需要保留的状态。

桥接支持带样式的内容、包含内容的按钮、打包的图片、窗口尺寸信息、文本编辑、电平显示、滚动、导航和一部分列表操作。参见[状态标识、构建要求和限制](../../vm/README.md#local-macos-preview)。

## 查看应用内部

按 `d` 打开 [DevTools](../devtools.md)：在实时界面上点击一个视图，就能看到它的大小、颜色、状态和对应的代码行。

在 shell 中，`rnkit look` 列出应用显示的内容，`rnkit press "Save"` 按下按钮。[AI 助手](ai.md)用的也是这些工具。
