<!-- english: e0705ac2bed7 -->
# 对话框与面板

可以返回带类型结果的模态界面。

[调色板示例](../../examples/counter/src/dialogs.rs)用两种方式打开同一个 Rust 界面。`navigation()` 属于调用它的界面。子界面可以用 `finish` 返回一个值，也可以用 `back` 取消。选择器关闭后，原来界面上的控件和状态都还在。

%%code 1%%

- 对话框用 `modal(picker())`，面板用 `sheet(picker())`。直接传入界面时，采用平台的默认方式。`.dismissible(false)` 会阻止点按外部、系统取消和类似的用户手势，内部的按钮仍可以调用 `back()` 或 `finish(value)`。
- 可以从操作中返回请求、明确调用 `.send()`，或在局部 future 中使用 `nav.present(picker()).await`。等待的结果是 `Result<Option<T>, NavigationError>`。取消时返回 `Ok(None)`。来源无效或已有请求在进行时，返回 `Err(NavigationError::Unavailable)`。结果只能有一个接收者，写成 `.on_result(...).await` 会导致编译错误。
- UIKit 使用页面式或表单式面板。AppKit 把面板附加到父窗口。WinUI 使用窗口的 ContentDialog，嵌套弹出时保留之前的内容。在 Web 上，浏览器用原生对话框处理焦点边界。
- Android 默认使用平台的 Dialog，面板从底部对齐。启用工具包的 `android-material` feature 后，可以得到能拖动的原生 Material 面板，RNKit 会通过 Android 扩展添加 `com.google.android.material:material:1.13.0`。独立的宿主必须自行加入这个依赖。压缩 APK 时，要保留 Material 主题和 JNI 引用的类。用于对比的 Kotlin 宿主可以提供 `bottomSheet` 和 `dragHandle`，参见[调试示例](../../examples/counter/hosts/android/src/debug/java/dev/rnkit/CounterSheets.kt)。发布版示例使用平台版本。

## 选择移动端面板的大小和外观

大小和外观要在弹出之前设置。下面的示例在 iOS 上打开 320 点高的面板，在 Android 上打开 320 dp 高的面板。在小屏幕上，高度最多占可用空间的 80%，超出的内容可以滚动。

%%code 2%%

| 选项 | 效果 |
| --- | --- |
| `.height(320)` 或 `.height(SheetHeight::Points(320))` | 请求固定的逻辑高度，包含标题和拖动条。 |
| `.height(SheetHeight::Percent(60))` | 请求可用高度的 60%。百分比限制在 1–100。 |
| `.height(SheetHeight::Content)` | 随子视图的变化测量高度。 |
| `.max_height(420)` | 限制最终高度，不管高度是怎么设置的。如果只设了上限，就按内容的高度来。 |
| `.max_width(420)` | 在较宽的窗口中限制面板宽度，例如横放的手机或平板。面板位于底部中央。不设置时，Android 最宽为 560 dp，iOS 由系统决定。 |
| `.background(color)` | 设置原生表面的颜色，包括拖动条后面的区域。 |
| `.radius(26)` | 以逻辑单位请求圆角。在 iOS 上不设置它，可以保留 UIKit 与设备匹配的底部圆角。 |
| `.grabber(false)` | 隐藏拖动条。要阻止交互式关闭，请另外使用 `.dismissible(false)`。 |
| `.floating_grabber(tint)` | 在指定了大小的移动端面板上，把着色的拖动条固定在滚动内容上方。 |

如果想让列表在固定的拖动条下面滚动，用 `.floating_grabber(Color::rgb(28, 27, 26))` 代替 `.grabber(true)`。把 `.background(...)` 设为列表的底色，并选择对比足够的颜色。指定了大小的面板自带垂直滚动视图和拖动条的空间，所以直接把各行传给面板即可。如果再加一层滚动视图，两个容器可能会争抢同一个手势。

滚动时，各行会从底部系统栏后面经过；滚到底时，最后一行停在系统栏上方。内容高度改变时，按内容测量的面板会跟着改变。

在 iOS 上，内容滚到上边缘时会逐渐模糊，融入面板背景。有标题时，标题单独占一块页眉。Android 遵循 Material：着色的拖动条占有自己不透明的一行，内容在它下面滚动。没有指定大小的面板使用普通的可见拖动条。`.grabber(...)` 和 `.floating_grabber(...)` 以最后一次调用为准。

使用 `android-material` 时，面板会延伸到屏幕边缘。键盘弹出时，它会整体上移，高度不变，只有快要碰到状态栏时才会变矮。计算百分比时不考虑键盘。面板滑入滑出时没有淡入淡出，遮罩跟随它的位置。

普通的 `sheet(picker())` 保留各平台原生的默认弹出方式。在 iOS 上自定义高度需要 iOS 16 或更高版本，iOS 15 上仍使用系统的中、大两种尺寸。Android 的平台对话框可以显示拖动条，拖动手势则由 Material 提供。桌面宿主保留原生的模态行为，应用也可以在桌面上使用窗口内的覆盖层。

使用可配置的面板或编辑器字体之前，要重新构建原生宿主。通过 OTA 分发时，还要提高应用要求的宿主 API 版本，并只发给新的商店版本。更早的宿主无法识别新的面板设置。

## 抽屉

把菜单和页面绑定到同一个布尔值。菜单关闭后，两者仍保持挂载，所以页面会保留滚动位置和局部状态。

%%code 3%%

桌面上默认的容器是 AppKit 的 `NSSplitViewController` 和 WinUI 的 `SplitView`。窗格宽度由它们决定，除非你设置了 `.width(300)`。在 iOS 上，页面会滑到一旁，露出菜单。全屏抽屉会让纯色背景延伸到系统栏下面，控件则留在安全区内。在 Android 上，菜单从页面上方滑入，返回操作会关闭它。

用 `.mode(DrawerMode::Reveal)` 或 `.mode(DrawerMode::Overlay)` 可以在所有平台上选定一种布局。Reveal 可以用 `.rail_width(64)` 保留一条始终可见的窄栏，Overlay 可以用 `.scrim(color)` 设置遮罩颜色。用 `.edge_width(24)` 限制打开手势的起始范围，或用 `.swipe_enabled(false)` 禁用拖动。`.on_open_change(...)` 报告用户对抽屉的操作，写入绑定的状态不会触发它。

通过 OTA 分发抽屉之前，请重新构建原生宿主，并提高应用要求的宿主 API 版本。
