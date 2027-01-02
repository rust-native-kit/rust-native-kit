<!-- english: 15ccfff3ecf4 -->
# 滚动

平台的滚动视图、它的位置和手势。

已经构建好的表单、卡片或工具栏，可以放进 `scroll_view(content)`。它只包含一个子视图，测量、手势和惯性都由平台负责。默认视口是 300 × 192 个逻辑单位，垂直滚动，并显示滚动条。用 `.viewport(width, height)` 设置一个正的有限大小。数据很多时，使用本身就能滚动并回收行的[列表](lists.md)。

%%code 1%%

- `.on_scroll` 在位置改变时报告限制在范围内的整数 `offset` 和 `max_offset`。`progress()` 返回 0 到 1 的比例，没有可滚动距离时返回 0。`.on_reach_start` 和 `.on_reach_end` 在每次到达边缘时触发一次。一开始就在零处，或没有可滚动距离，都不会触发分页。原生滚动报告需要主动启用，使用边缘回调也会启用它。
- 移动视图之前，在界面或组件中取得 `.handle()`。多次调用返回同一个限定作用域的句柄。`scroll_to(offset)`、`scroll_to_start()` 和 `scroll_to_end()` 会立即跳转。一个批次中只执行最后一个目标，并且在内容写入之后执行。所有者销毁后，句柄不再起作用。
- 在 iOS 和 Android 上，垂直方向的 `scroll_to_end()` 会在键盘改变视口高度时，让最后一项保持可见。滚动离开或请求其他偏移后，就不再保持。有新消息时，请在更新内容之后再次请求滚动到末尾。普通的滚动视图从顶部开始。参见[移动端布局检查](../../scripts/layout/README.md#keep-the-end-of-a-conversation-visible-on-a-phone)。
- 这个[可运行的示例](../../examples/counter/src/scroll.rs)在垂直内容中放了一个水平工具栏。跳到最后一天，再按叠加在上面的保存按钮，就会改变它的配色和形状。替换 Activity 时，Android 也会保存两个偏移。同方向嵌套滚动时的手势行为因平台而异。
- 运行 `cargo run --locked -p counter --example macos -- --scroll`，或在计数器网站上打开 `#scroll`，或用 `-scroll` 启动 iOS 计数器。对已安装的 Android 调试版 APK，使用 `python3 examples/counter/hosts/android/check.py emulator-5554 --scroll`。在 Windows 上，`--scroll --check` 和 `--rust --scroll --check` 都要运行。

在 iOS 和 Android 上，滚动视图里的按钮会立即显示按下状态，手指开始滚动时则松开。在 iOS 上，`delays_content_touches(true)` 恢复 UIKit 的短暂等待，`can_cancel_content_touches(false)` 阻止滚动视图取消已经在跟踪触摸的控件。快速轻扫可能在同一个控件内开始并结束。原生的平移识别器会在传递抬起事件之前得出结论，避免误触按钮。

## 由内部的视图控制滚动

一行内容并不总能拿到外层滚动视图的句柄。下面的修饰符会向最近的滚动视图发出请求，它也可以是指定了高度的面板自带的那个。

%%code 2%%

| 修饰符 | 效果 |
| --- | --- |
| `.reveal(when)` | 每次 `when` 变为 true 时，以最小的滚动距离让视图可见。它会等到视图确定位置之后再滚动，所以刚添加的行也能使用。 |
| `.hold_scroll(when)` | `when` 为 true 时内容保持不动，即使手指已经按下。适合被手指拖着走的行。 |
| `.scroll_to_start_on(value)` | 每次 `value` 改变时回到开头。适合在内容换成另一页时使用。 |

外层没有滚动视图时，它们不起作用。Mac 和 Windows 上没有需要固定的手指操作，所以 `.hold_scroll` 在那里也不起作用。

## 下拉刷新

`.refresh(refreshing, load)` 让用户下拉内容来刷新。用户下拉时运行 `load`，只要 `refreshing` 为 true，平台就会显示自己的加载标志。

%%code 3%%

| 平台 | 用户看到的效果 |
| --- | --- |
| iOS | 系统的刷新控件 |
| Android | 滚动视图外层的 AndroidX 下拉刷新布局 |
| macOS、Windows、Web | 没有：这些平台没有这种手势，`load` 也不会运行。请在那里提供一个按钮。 |

垂直的 `scroll_view` 和 [`list`](lists.md#pull-to-load-again) 都支持它。

## 滚动适配器的改动

原生宿主要与对应版本的 Rust 库一起重新构建。自定义渲染器要实现 `Renderer::scroll_to`，并处理 `Kind::Scroll`。Android 和 Windows 的命令传输使用创建操作码 12。其中没有使用的 gap 字段，在第 0–4 位依次保存水平方向、滚动条、监听、Android 嵌套滚动和 Windows 滚动链；第 5–6 位表示 Android 的过度滚动：默认、始终、内容可滚动时或从不。操作码 13 携带小端 i64 偏移，-1 表示末尾。监听到的移动通过 `Connections::scrolled` 发送。重新连接可替换的宿主之前，要调用 `save_scroll`，没有被监听的窗格也包括在内。所有子视图附加完成后，再恢复偏移。直接使用 `Attributes::foreground` 的底层控件作者，现在要传入 `Some(Prop::Fixed(color))` 或动态属性。
