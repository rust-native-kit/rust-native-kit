<!-- english: 7b23fe194374 -->
# 主题与窗口大小

可复用的样式、浅色和深色，以及跟随窗口变化的布局。

样式就是一个 Rust 函数。按钮的状态规则按字段生效，优先级从高到低依次是禁用、按下、悬停和焦点。没写的字段采用下一个匹配的值，最后采用基础样式。之后设置的基础值可以覆盖默认值，而不会移除这些规则。悬停规则只在输入设备支持悬停时生效。 停用的按钮会变淡。自己设置 `.disabled(...)` 或 `.opacity(...)` 时，以你的设置为准。

%%code 1%%

`environment()` 表示当前窗口。可以在属性闭包中读取 `width()`、`height()`、`size()`、`width_class()`、`safe_area()`、`scale()`、`text_scale()`、`appearance()`、`right_to_left()`、`reduce_motion()`、`active()` 或 `locale()`。宽度类别分为：600 个逻辑单位以下为 compact，840 以下为 medium，840 及以上为 expanded。只读取类别的绑定，在同一类别内调整大小时不需要更新。这些是窗口的断点，与设备类型和单个控件的宽度无关。

对于 Android 折叠屏，启用 `rust-native-kit/android-folds`。用 `window.fold()` 或 `window.folds()` 读取当前的折叠姿态和铰链形状，它们独立于窗口大小和安全区。普通屏幕或没有提供者的宿主不会返回折叠信息。参见[折叠屏示例和模拟器检查](../../scripts/folds/README.md)。

## 应用离开前台时

`active()` 表示应用是否在前台、用户能否操作它。在 effect 中读取它，就可以停止和恢复工作。

%%code 2%%

| 平台 | `active()` 为 false 的情况 |
| --- | --- |
| iOS | 其他应用或主屏幕盖住了应用、屏幕锁定，或打开了应用切换器或系统面板 |
| Android | activity 已暂停：其他应用或 activity 在前台，或屏幕已关闭 |
| macOS | 其他应用在前台 |
| Windows | 其他程序的窗口在前台 |
| Web | 页面在后台标签页或最小化的窗口中 |

## 用户的语言

`locale()` 是用户为设备或浏览器选择的首选语言。

%%code 3%%

`locale().tag()` 是完整的名称，例如 `ko-KR` 或 `zh-Hant-TW`。`language()` 是 `ko`，`region()` 是 `Some("KR")`。在宿主报告其他语言之前，默认为英语。

## 跟随窗口的颜色

没有特别指定的颜色 token 会跟随窗口。`Theme::preference(state(|| None))` 配合 `theme.bind(ACCENT)`，可以单独覆盖一组控件的外观。清除偏好后，又会跟随系统当前的外观。`Theme::fixed(appearance)` 适合用于预览。参见 [tints](../../examples/counter/src/tints.rs) 和 [adaptive](../../examples/counter/src/adaptive.rs)。

原生监听在第一次使用时启动，并与嵌入的行共享。自定义命令宿主可以通过 `Connections::open_in` 或 `reconnect_in` 提供 `WindowSource`。分离的视图树保留最后的尺寸信息。在第一次报告之前，它使用零尺寸、浅色模式和 1 倍缩放。宿主无法监听的系统信号保持默认值。
