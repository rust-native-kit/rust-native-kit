<!-- english: 8a1a2fbd1341 -->
# 文本输入

单行输入框、回车键、焦点和选区。

[输入框示例](../../examples/counter/src/lib.rs)挂载了两个原生输入框。第一个自动把编辑结果提交给 Rust，第二个由应用决定接受还是拒绝新值。

%%code 1%%

同时使用 `.value` 和 `.on_change` 时，由处理函数写入接受的值。如果不改状态，就会恢复原来的值。不写 `.value` 时，输入框自己保存文字。焦点、选区和输入法的预编辑文字由平台管理。输入法组字期间，运行时会推迟写入正在编辑的输入框，也不会把已接受的文字再写回控件。

运行时约定用 `cargo test --locked -p rust-native-kit --test input` 检查。AppKit 的检查需要在图形界面的 macOS 会话中运行 `cargo run --locked -p counter-native --example appkit_input`。在 Xcode 中，使用启动参数 `-fields`，或运行 `CounterUITests/testFields`。在 Android 上，用 `--es screen fields --es mode rust` 启动 `dev.rnkit.CounterActivity`。调试版 APK 支持 `check.py --fields` 中的三种输入探测，模拟器序列号写在这个选项之前。在 Windows 上，两种宿主都可以使用 `--fields`。构建 Web 示例之后，打开[浏览器中的表单](http://127.0.0.1:4173/#fields)。

几何检查使用默认字体设置，测量两个 220 × 48 的逻辑框以及它们上边缘之间的距离（94 个逻辑单位，考虑到取整和原生行高，允许两个单位的误差）。系统字体排印和控件装饰会有差异。

## 单行输入框中的回车

%%code 2%%

原生单行输入框触发回车操作时，`on_submit` 会以借用的 `&str` 收到已提交的文字。没有绑定状态也能使用。输入法正在组字时，确认候选词不会触发提交。绑定了状态的输入框，使用变化处理函数接受的值。调用 `set` 或移动焦点都不会提交。是否清空草稿由回调决定。`text_area` 保持原生的换行行为。[对话示例](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs)展示了发送按钮和键盘操作如何共用同一套校验。

## 密码

`text_field().secret()` 会隐藏输入的内容，并告诉平台这是密码。值、`on_change`、`on_submit` 和句柄的用法与其他输入框相同。

%%code 3%%

它只用于单行输入。请用 `device::secrets` 或[原生服务](api-functions.md#open-a-native-service-once)保存这个值，不要放进 `device::storage`。

## 焦点和选区

[焦点界面](../../examples/counter/src/focus.rs)在单行输入框和备注之间移动焦点。把输入框放进容器之前，先复制一份它的句柄。

%%code 4%%

`text_area()` 提供同样的句柄。`select_all()` 请求焦点并选中已提交的值，输入法正在组字时会跳过。只有当前输入框拥有焦点时，`blur()` 才会释放它。键盘是否显示由宿主决定。需要初始焦点时，在 `on_appear` 中请求。句柄不会让控件继续存活，挂载之前或移除之后的调用会被丢弃。`is_attached()` 也包括保留着的页面，但如果发送命令时页面是隐藏的，运行时会丢弃命令。

点按 RNKit 窗口或面板的背景，会让正在编辑的输入框失去焦点，界面不需要自己处理。点按输入框内部则保留焦点。点按另一个输入框会转移焦点，按钮则在第一次点按时就会响应。在移动设备上，拖动滚动不算点按。在 Web 上，焦点变化由浏览器处理。

`selection(answer)` 告诉你选中了文字的哪一部分，`select(range)` 用来设置选区。两者都以已提交文字的字节计数，和 `String` 的范围一样。空范围表示光标位置，`None` 表示还没有人进入过这个输入框。输入框会先提交正在组的字并报告输入内容，所以范围总是与状态中的值相符。

%%code 5%%

在同一个批次里，先执行内容变化，再按调用顺序执行各输入框的操作，对同一个输入框的多次请求也不例外。重新连接宿主时会恢复内容，但不会重放这些操作。自定义控件请使用 `rust_native::command_handle::<ActionType>()`，把接收端附加到控件的属性上，并在原生渲染器中实现该操作。字节传输支持内置的输入框命令，自定义的 Rust 数据则需要由 Rust 管理的宿主。生命周期和投递的检查用 `cargo test --locked -p rust-native-kit --test commands` 运行。

如果提交面板之后会打开带输入框的页面，请在新输入框的 `on_appear` 中请求焦点。先调用 `blur()` 可能会让键盘开始收起。在 iOS 上，如果两处改动在同一次更新中到达，并且 UIKit 接受新的响应者，RNKit 可以在释放面板之前转移焦点。稍后才到的网络响应、不同的键盘类型或交互式关闭，仍可能引起单独的键盘转场。除了最终的焦点，也请检查[中间的各帧](../transition-testing.md)。

## 手机上的键盘

在 iOS 17 及以上版本和 Android activity 中，根视图默认会缩小到键盘上方的区域，底部按钮也随之上移。如果明确设置了 `.safe_bottom()` 或底部内边距，按钮和键盘之间仍可能有空隙。较长的表单可以放进 `scroll_view`。

如果输入时要让根视图保持完整高度，请在最外层的 `stack!` 上使用 `.keyboard_overlay`。这时键盘可能盖住底部按钮，所以要让用户能在输入框中提交或收起键盘。

%%code 6%%

闭包可以读取响应式状态，为每个页面选择不同的方式。这项设置不影响弹出面板中的键盘处理。更早的 iOS 宿主本来就使用完整高度。桌面和 Web 宿主会忽略它。
