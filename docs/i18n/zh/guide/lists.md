<!-- english: 8f861a645ebc -->
# 列表

很长的列表，在增删行或改变行高时也能保持阅读位置。

[历史记录示例](../../examples/counter/src/lib.rs)把一个有 100,000 条消息的列表放在绑定了状态的输入框旁边。列表拥有这些记录，并维护一个由唯一 `u64` 键组成的索引。某一行要显示时，平台才会请求它。渲染函数返回 String 或静态字符串切片时，文字直接写进回收的原生标签；返回 View 时，就可以放入交互控件。渲染函数可能对同一行运行多次，运行期间不能改动列表数据。

%%code 1%%

接收新消息时使用 `.follow_end(Follow::WhenAtEnd)`。用户发送草稿时，调用 `handle.append_with_follow([message], Follow::Always)?`，即使正停留在对话中间，也会滚动到新消息。插入和滚动会一次性交给原生适配器。下一次普通的 `append` 仍遵循列表原来的策略。默认值 `Follow::Never` 保持当前偏移不变。

视口默认为 300 × 192 个逻辑单位，初始尺寸用 `.min_width()` 和 `.min_height()` 设置。行高从 48 开始。在 `.key(...)` 和 `.render(...)` 之间加上 `.row_height(76)`，可以改变已有记录和新插入记录的初始行高。`set_height(key, height)` 用于应用稍后才得到的测量值。句柄持有的是弱引用。初始键可能重复时，用 `try_render` 把它当作错误处理。

| 任务 | 列表句柄 |
| --- | --- |
| 加载分页 | `prepend(items)`、`append(items)` |
| 在一次列表更新中显示本地发送的内容 | `append_with_follow(items, Follow::Always)` |
| 在某个键旁边插入 | `insert_before(key, items)`、`insert_after(key, items)` |
| 修改已有记录 | `replace(key, item)`，键保持不变 |
| 移动一行并保留测得的高度 | `move_before(key, target)`、`move_after(key, target)` |
| 删除记录或清空列表 | `remove(key)` 返回该项，`clear()` 丢弃全部 |
| 滚动 | `scroll_to_start()`、`scroll_to_key(key)`、`scroll_to_end()` |

## 下拉刷新

`.refresh(refreshing, load)` 让用户下拉列表来刷新，与[滚动视图](scrolling.md#pull-to-load-again)相同。用户下拉时运行 `load`，只要 `refreshing` 为 true，平台就会显示自己的加载标志。

%%code 2%%

iOS 和 Android 有这个手势。桌面和浏览器没有，也不会调用 `load`。

## 分组

列表可以包含多种行，每种行有自己的高度。把分组标题和普通行放进同一份数据，并分别渲染。

%%code 3%%

键在整个列表中必须唯一，标题也算在内。`.into_node()` 让两种行具有同一个类型。标题会跟着各行滚动，不会吸附在顶部。

自定义列表适配器的作者请注意：`Change::Append.follow` 现在携带 `Follow`。请在应用各行的同一次更新中处理 `Never`、`WhenAtEnd` 和 `Always`。对于 `WhenAtEnd`，要使用插入之前的视口位置。

插入时保持迭代器的顺序。参照的键不存在，或者新键重复时，整个操作失败。把记录移动到它现在的位置，不会发送原生更新。在两端插入时，使用对应的分页操作。

默认情况下，第一条可见记录会保持在原来的位置。如果移动了这条记录，视图会跟着它走；如果删除了它，后面的一条会顶上来，除非已经到了列表两端。如果想固定滚动偏移，设置 `.preserve_scroll_position(false)`。追加内容时默认不会滚到末尾。只有启用了跟随，并且本来就停在末尾，才会跟着滚动。需要长期保留的修改请放在模型中，因为原生回收可能丢弃单元格的局部状态。参见[编辑场景](../../scripts/layout/README.md#edit-rows-in-place)。

| 目标平台 | 适配器 | 运行示例或检查 |
| --- | --- | --- |
| macOS | NSScrollView 中的 NSCollectionView | `cargo run --locked -p counter-native --example appkit_history` |
| iOS 和 iPadOS | UICollectionView | 用 `-history` 启动附带的 Xcode 应用。模拟器探测 `uikit_input` 也会检查历史记录。 |
| Android | 使用 LinearLayoutManager 的 AndroidX RecyclerView | 用 `--es screen history` 启动 CounterActivity，或者对调试版 APK 运行 `python3 examples/counter/hosts/android/check.py emulator-5554 --history`。 |
| Windows | ScrollViewer 中的 WinUI ItemsRepeater | 在交互式桌面上用 `--history --check` 运行 WinUI 示例。 |
| Web | 带有可回收 DOM 窗口的浏览器滚动容器 | 打开[历史记录界面](http://127.0.0.1:4173/#history)。浏览器测试会检查输入法组字和反复销毁。 |

Apple 平台的构建通过 Cargo 编译 Swift 集合适配器。Android 示例在两种变体中都包含工具包的 Kotlin 适配器和 RecyclerView。Windows 会先在调度器上安装 C# repeater 工厂，再挂载由 Rust 创建的界面。列表只能用在原生视图由 Rust 创建的宿主上。另一种传递打包命令的宿主，无法传递 Rust 的行闭包。

通用约定用 `cargo test --locked -p rnkit-list` 检查，Rust 数据操作用 `cargo run --locked --release -p rnkit-list --example measure` 测量。在 macOS 上，`RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` 比较通过句柄同步写入标签和直接调用 AppKit 的耗时。两种计时都不包含推迟的绘制。Grow 操作模拟延迟的高度变化。下载和解码的检查见[网络图片](images.md#network-images)。设备上的帧时间需要另外测量。

## 可交互的行

[卡片示例](../../examples/counter/src/lib.rs)编写了一个由两个标签和一个按钮组成的可复用组件。行也可以直接返回 stack。

%%code 4%%

- 摆放、滚动和回收由平台控制。宿主为每个请求的单元格挂载一棵独立的组件树。平台可能把视口之外的单元格保留在缓存中。
- 行被回收后，局部的 `state` 和 `updater()` 就失效了。选中状态这类需要长期保留的内容，请保存在界面上，用记录的稳定键来对应。`model_by` 的条目会随根视图一直保留，所以对很大的信息流要谨慎使用。如果共享的值可以随最后一个使用者一起消失，请使用 `scoped_model_by`。
- 经常变化的字段请使用响应式属性，它们会更新现有控件。`handle.replace(key, value)` 会在该项已经显示时重建它的内容。插入记录也可能让系统重新请求可见的行。行高是明确指定的，内容的测量大小改变时请调用 `set_height`。
- 运行示例的方法：`RNKIT_CARDS=1 cargo run --locked -p counter-native --example appkit_history`、iOS 启动参数 `-cards`、Android 的 `--es screen cards`、WinUI 的 `--cards --check`，或者 [Web 示例](http://127.0.0.1:4173/#cards)。Android 的调试探测支持 `--cards`。
- 生命周期、状态和销毁用 `cargo test --locked -p rust-native-kit --test rows` 检查。在 macOS 上，`RNKIT_CARDS=1 RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` 分别测量直接写入标签、更新状态和替换整行的耗时。这些都是 UI 线程上的同步开销，布局和显示在批次之间进行。

## 带图片、分页和导航的对话

[收件箱](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs)用一份 Rust 界面实现了主对话、归档标签页和带类型的消息详情。它一开始有 100,000 行和一份草稿。一个延迟的请求会在前面插入 100 条消息，并更换第一张缩略图的来源。在此期间，输入框应当保持原来的原生对象、光标和预编辑文字。从详情返回或切换标签页之后，草稿和可见位置都应当不变。发送会添加一条消息，并滚动到末尾。

在运行应用的机器上执行 `python3 examples/counter/photos.py`，提供本地测试图片。示例把消息保存在内存中，没有使用外部聊天服务。

| 平台 | 运行示例或检查的方法 |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_inbox` 或 `sh examples/counter/hosts/macos/bundle.sh run --inbox` |
| iOS 和 iPadOS | 使用启动参数 `-inbox`。运行 `testInbox` 可以执行真实的 UI 操作。另外的模拟器探测 `uikit_input` 直接检查预编辑范围。 |
| Android | 使用调试版 APK，先运行 `adb -s emulator-5554 reverse tcp:18637 tcp:18637`，再运行 `python3 examples/counter/hosts/android/check.py emulator-5554 --inbox`。 |
| Windows | 在已登录的桌面会话中运行 `Counter.exe --inbox --rust --check`。 |
| Web | 在示例服务器上打开 `/#inbox`。Chromium 测试使用自己的图片响应，并在新图片出现之后才放行旧图片。 |

需要生成的宿主、跨平台场景和优化后的 Android APK 时，使用[独立的对话测试项目](../../scripts/inbox/README.md)。

Android 检查会运行两个 activity。普通的 activity 接收系统输入。调试探测用唯一的测试输入源驱动真实的编辑器连接，这样系统键盘就不会同时提交同一段范围。Windows 检查涵盖焦点和选区，不模拟 Windows 输入法。
