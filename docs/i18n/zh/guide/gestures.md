<!-- english: 30af491a8b3e -->
# 手势

点按、长按、拖动、捏合，以及它们的组合。

`view()`、行、列、层叠容器和可选的画布都支持 `GestureExt`。主要操作请使用按钮，它自带原生的焦点、键盘和无障碍支持。点按和原始指针监听不影响滚动。拖动、捏合、轻扫和旋转则会独占所在的区域，所以原生输入控件不要放在这样的区域里。

%%code 1%%

- [星星示例](../../examples/counter/src/orbit.rs)在所有宿主上使用同一棵手势树。在 macOS 上使用 `--orbit`，在 iOS 上使用 `-orbit`，在 Android 上使用 `screen=orbit`，在 Windows 上使用 `--rust --orbit`，在浏览器中使用 `#orbit`。
- 简单的操作使用 `.on_tap`、`.on_double_tap`、`.on_long_press` 和 `.on_drag`。前三个接收无参数的回调。第二次点按优先于等待中的单击。短距离的拖动不会再触发点按。
- `together!` 允许同时识别多个手势。`race!` 采用最先成功的一个。`prefer!` 等待优先级更高的手势。`sequence! { long_press(), drag() }` 从识别出长按的位置开始计算拖动。自己实现的 `Gesture` 也可以参与组合。副作用请写在 `deliver` 中，这样落选的手势就不会产生任何效果。
- 事件提供中心点、累计平移、缩放、顺时针弧度，以及以每秒逻辑单位表示的速度。触点数量改变时会重新设定基准。同时使用笔和触摸时，用 `.input(Touch)` 处理导航，用带 `PointerKind::Pen` 的 `.on_pointer` 处理墨迹。逐点监听得到的是该采样时刻的变换，批量监听得到的是处理完这次原生投递后的结果。
- 运行 `cargo run --release -p rnkit-gesture --example input_cost` 可以单独测量 Rust 的识别性能。结果不包含平台事件分发、布局、绘制和显示的延迟。
