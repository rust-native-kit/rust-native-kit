<!-- english: 854105088990 -->
# DevTools

查看运行中的应用，找到每个视图背后的代码，并把修改意见交给 AI 助手。

在 `rnkit dev` 的终端里按 `d`，或者另开一个终端，在同一个应用中运行 `rnkit devtools`。DevTools 在浏览器中打开，可以跟踪每个平台上的应用，真机也可以。

## 选择视图

把鼠标移到应用画面上并点击。边框会显示视图的大小，以及与周围内容的距离。内边距是绿色，间距是紫色。双击放大，按 `0` 回到整个界面。

右侧显示：

- **大小和内边距**，以方框表示。
- **外观**：颜色、圆角、边框、字体。点击颜色可以复制成 Rust 代码。
- **依赖的状态**。把鼠标移到一个名称上，就能看到依赖同一状态的所有视图。
- **代码**：创建这个视图的代码行。
- **Press** 在应用中执行按钮的操作。

左侧列出界面上的内容。只包着一个视图的行和列默认不显示，开启 **Show layout wrappers** 就能看到。

## 网络

打开 **Network**，跟踪 [RNKit 客户端](./guide/networking.md)。每一行表示一次完成的 HTTP 尝试、一个套接字事件、一条 gRPC 消息或一次完成的调用。同一个流的各行共用一个调用 ID。可以选择协议、只显示有问题的条目，或者在比较请求时暂停视图，恢复后会补上进程缓冲区中的内容。**Clear view** 只清空这个面板中的行，不影响应用和其他检查工具。

宿主最多记录 256 个事件。字节数是客户端观察到的有效数据量，超时、取消或失败的请求可能为零。如果切换界面后出现重复读取，可以逐条查看每次尝试来排查。标签是固定的操作名称，不要放入个人数据。记录器不包含 URL、请求头、凭据、正文和自由格式的错误详情，也看不到这些客户端之外的调用。关闭调试断言的构建不进行记录。

同样的事件也可以用 `rnkit inspect --target web network --json` 或 MCP 工具 `rnkit_network` 取得，后者最多返回最新的 32 个事件。

## 回放一次点击

在应用中的每次点击都会出现在 **Recent presses** 下。选中一条，可以对比点击前后的界面，改变的视图会闪烁，还能看到更新了多少个属性、重建了多少个视图。

## 查看层次

按 `L` 把界面的各层分开，拖动可以旋转，哪个视图在上、哪个在下，一目了然。

## 交给 AI

选中一个视图，写下要修改的内容，然后按回车，那个位置会标上数字。备注的数量不限。**Copy for AI** 会复制全部备注，以及每个视图的代码位置、当前值和背后的状态。

[已连接到应用](start/ai.md)的助手会自己读取备注，只要告诉它“看一下我的备注”。

## 按键

| 按键 | 作用 |
| --- | --- |
| 方向键 | 在列表中移动 |
| `Esc` | 选中外层的视图 |
| `F` | 放大到这个视图 |
| `0` | 显示整个界面 |
| `L`、`V` | 查看层次，以及回到界面 |
| `N` | 写备注 |
| `/` | 查找视图 |

## 读取原始数据

%%code 1%%

要查看单个实例，使用当前会话中的运行、窗口和视图 ID。

%%code 2%%

每个运行时同一时间只能录制一次。默认限制是 2,048 个事件和 15 秒，上限是 8,192 个事件和 60 秒。最旧的事件最先淘汰。`dropped` 统计录制中淘汰的所有事件。`gap` 不为空时，表示从你请求的游标开始丢失了多少事件。新的录制会清除之前的录制。

### 跟踪重新连接期间的界面

用 `rnkit look` 记录滚动容器、有焦点的输入框和附近的一个按钮。让这个界面保持打开，同时中断测试服务器，在 Network 中观察连接尝试。恢复服务器后，在同一次运行中比较这些控件。如果容器的 ID 变了，说明它被重建过，滚动位置很可能就是这样丢的。这时先查一查 `switch_view` 的哪个输入变了，不要因为一次状态更新就替换整个页面。

在热重载 VM 中，界面跟踪的时钟目前报告为零，请用事件序号和计数检查创建与移除。用 `rnkit inspect stop` 明确停止正在运行的性能分析。界面延迟要在原生构建中测量。网络耗时使用客户端宿主的时钟，与界面跟踪无关。

## 与编辑器集成

在项目中启动 `rnkit inspect rpc --target web`，通过标准输入输出交换 UTF-8 编码的 [JSON-RPC 2.0](https://www.jsonrpc.org/specification) 请求。每行一个对象，ID 是字符串或无符号整数，参数使用名称。桥接按顺序处理单个请求，忽略通知，不支持批量请求。诊断请求最大 8 KiB，响应最大 512 KiB。

%%code 3%%

之后的所有调用都要使用返回的 `result.run`。协议版本 3 有以下方法。

| 方法 | 必需的参数 | 可选的参数 |
| --- | --- | --- |
| `session.open` | 无 | 无 |
| `window.list` | run | after、limit |
| `tree.snapshot` | run、window | after、limit、revision |
| `view.inspect` | run、window、view | 无 |
| `state.dependencies` | run、window、view | 无 |
| `profile.start` | run | duration_ms、capacity |
| `profile.stop` | run | 无 |
| `trace.since` | run | after、limit |
| `network.since` | run | after、limit |
| `screen.read` | run、window | after、limit、revision |
| `screen.image` | run、window | 无 |
| `input.press` | run、window、view | 无 |
| `input.edit` | run、window、view、text | 无 |
| `input.adjust` | run、window、view、value | 无 |

每页大小为 1–128。把不为 null 的 `next` 作为下一页的 `after`。读取树时，还要传入第一次响应中的 revision。收到 `STALE_SNAPSHOT` 时，丢弃已读取的部分页面。收到 `STALE_VIEW` 或 `STALE_WINDOW` 时，刷新相应的实例或窗口。收到 `STALE_RUN` 时，从 `session.open` 重新开始。依赖报告包含总数，以及最多 128 个绑定和 512 条边。总数可能比列出的多，所以请先核对总数，再判断读取是否都列全了。平台仍在绘制时，`screen.image` 可能返回 `IMAGE_PENDING`，请稍后再试。Windows 返回 `IMAGE_UNSUPPORTED`。参见[传输类型](../crates/rnkit-inspect-protocol/src/lib.rs)和[客户端测试](../tools/rnkit/check-stdio.cjs)。

对于 `network.since`，读取 `result.page.events`。还有更多页时，把 `result.page.next` 作为 `after`，之后用 `result.page.cursor` 进行下一次轮询。`dropped` 统计从有限缓冲区中淘汰的事件。新的运行要从零开始。网络缓冲区与性能分析器无关，不需要调用 `profile.start`。

## 本机访问

DevTools 和 Web 预览只在这台电脑上监听。[已配对 iPhone 的传输](sdk.md#choose-a-development-device)使用私有的开发者隧道。地址中包含单次会话的密钥，所以不要分享它，也不要通过公开隧道开放端口。

DevTools、`rnkit look` 和 AI 工具能看到应用显示的内容：文字、图片，以及你在输入框中输入的文字。共享屏幕或让助手读取应用时，请使用测试数据。`rnkit build` 和 `rnkit run` 的结果中完全没有这些功能。

## 复现运行时测量

在框架源码目录中运行。两组带检测的比较要使用相同的优化和断言设置。

%%code 4%%

这个[基准测试](../crates/rust-native-kit/examples/inspection_cost.rs)使用不做实际输出的渲染器，每次按下写入两次状态，只有一个标签，并使用同一棵已挂载的树。测试以 1,000 次点击为一批，分别在记录器空闲、运行和停止时测量，给出中位数和 p95。这些数字不包含传输、UI 布局和绘制。

## 了解原生构建的原因

`use rust_native::fit_box;` 这样的私有具名导入，只要仅用在界面和组件的构建函数里，修改后就只需更新界面。以下内容则按保守的方式处理，改动后会触发原生构建：共享的辅助函数、重新导出、通配符导入、可能影响 trait 解析的内容，以及子依赖无法解析的模块。CLI 会合并相近的几次保存再构建，并尽可能指出改动的声明和行号。界面更新会保留进程，原生启动则会开始新的进程。如果没有收到本地 guest 的回执，请把应用切到前台，按 `r` 发送完整的 guest，或按 `R` 重启。
