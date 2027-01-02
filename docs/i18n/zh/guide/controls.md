<!-- english: 8253f896debc -->
# 控件

内置控件、带图标的按钮，以及它们的外观。

## 没有设置样式时的样子

控件默认不带任何样式。在每个平台上，`button("Save")` 和 `text_field()` 都只是 17 个单位大小的普通文字，没有各系统会加上的方框、下划线、内边距或颜色。输入仍由系统自己的控件处理。

%%code 1%%

带背景、边框、渐变或阴影的按钮，标题两侧各留 16 个单位，上下各留 10 个单位。用 `.padding(...)` 可以修改，用 `.padding(0)` 可以去掉。哪个方向设置了准确尺寸，哪个方向就不留白。

开关、滑块和进度条需要有形状才能看见。所有平台都使用同一种中性灰的样式，颜色用 `.tint(...)` 修改。

iOS 的开关比例是固定的，所以可能比 44 × 24 略窄或略矮。

## 原生的选项控件和选择器

%%code 2%%

| | iOS | macOS | Android | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `checkbox` | 带系统符号的 `UIButton` | `NSButton` | `CheckBox` | `CheckBox` | `input` |
| `radio` | 带系统符号的 `UIButton` | `NSButton` | `RadioButton` | `RadioButton` | `input` |
| `select` | 带 `UIMenu` 的 `UIButton` | `NSPopUpButton` | `Spinner` | `ComboBox` | `select` |
| `date_picker`、`time_picker` | `UIDatePicker` | `NSDatePicker` | 打开系统对话框的 `Button` | `DatePicker`、`TimePicker` | `input` |

这些都是各系统自己的控件，所以形状各不相同。想要自己的外框，可以给下拉选择或日期选择器加上 `.border`、`.radius`、`.background` 和 `.padding`。在系统允许的地方，`.tint(...)` 会为选中的部分着色。macOS 的复选框始终使用系统强调色。

## 网格

页面上的一小块内容，用不带键的网格就行。带键的网格有自己的视口，只构建需要的行。[两个示例](../../examples/counter/src/grid.rs)使用相同的单元格渲染函数。

%%code 3%%

- 单元格的尺寸由网格决定。请让它足够大，能容纳原生控件的最小触摸区域。每个宿主负责测量各行，最后不满的一行从逻辑起始侧对齐。
- 带键的网格保存整个集合的数据和键索引。用句柄可以追加、替换或滚动到某个键。`try_render` 可以处理无效的几何尺寸或重复的键，不会 panic。
- `width`、`height`、`size` 和 `dimensions` 请求固定尺寸。之后再设置 `min_width` 或 `min_height`，该轴就恢复为带下限的原生测量。单位是逻辑 pt、dp、DIP 或 CSS px。

%%code 4%%

- `spinner()` 是平台自己的加载指示器：`UIActivityIndicatorView`、旋转的 `NSProgressIndicator`、Android 上不确定进度的 `ProgressBar`、WinUI 的 `ProgressRing`，以及浏览器中用 CSS 画的圆环。只要在屏幕上它就会转动，所以请配合 `when`，在加载时才显示它。`.large()` 是两种大小中较大的一种，`.tint(color)` 设置颜色，`.label("Loading messages")` 是屏幕阅读器读出的内容。AppKit 只用系统颜色绘制圆环。
- 传给 `switch`、`slider` 和 `progress` 的字符串是无障碍标签，可见的说明文字要另外提供。数值是整数刻度。绑定了值之后再加上变化处理函数，就由它负责写入状态；不改状态就等于拒绝这次修改，控件会恢复原状。没有绑定的交互控件请使用 `initial`。
- `text_area` 的编辑方式与 `text_field` 相同，默认的可滚动视口是 240 × 112。AppKit 在 NSScrollView 中使用 NSTextView，UIKit 使用 UITextView，Android 使用 EditText，WinUI 使用 TextBox，Web 使用 textarea。从 WinUI 传给 Rust 的文字使用 LF 换行。
- 在桌面上用 `--grid`、`--gallery`、`--levels` 或 `--notes` 启动计数器。在 iOS 上改用单个短横线，在 Android 上使用界面名称，在浏览器中使用 URL 片段。在 Android 和 Windows 上，虚拟网格需要使用由 Rust 创建控件的方式。
- 宿主要与库一起重新构建。[命令格式](../../crates/rnkit-renderer/src/commands.rs)在 id 之前使用标签 15 和扩展操作码。编码 16–18 创建三种数值控件，19 设置值，20 创建多行编辑器。

## 带图标和其他内容的按钮

`button` 可以接收标题、图标，或者任何内部没有控件的视图。

%%code 5%%

- `icon` 是只看形状的图片。没有设置 `.size(...)` 时，边长是 24 个单位。
- 按钮的 `foreground` 会给里面所有的文字和图标着色，自己设置了 `foreground` 的除外。`pressed`、`hovered`、`focused` 和 `disabled` 的颜色也是如此。
- 按钮里的文字就是屏幕阅读器读出的名称。没有文字的按钮，请用 `.label("Save")` 起个名称。
- 只有标题的按钮就是平台的文字按钮。里面放了视图时，仍是同一种原生按钮，只是用你的内容代替了标题。

一整张卡片也可以是一个按钮：

%%code 6%%

- `.on_press` 处理原生的激活，包括键盘和无障碍操作。按住后手指移动、变成滚动时，按下状态会取消，也不会触发操作。用 `.enabled(false)` 或 `.enabled(move || can_open.get())` 禁用按钮。
- `.on_interaction` 是可选的。按下、悬停或焦点状态改变时，它会报告 `PressState`。可以用它让其他东西随按下一起动，真正的操作仍写在 `.on_press` 里。
- 按钮里不能再放按钮、输入框或滚动视图，否则挂载时会 panic，隔着组件也一样。如果卡片上要有单独的收藏按钮，请在 `stack!` 中把两者作为同级视图放置。
- AppKit 和 UIKit 使用按钮的子类。Android 使用可点击、可聚焦的 FrameLayout，无障碍类别为按钮。WinUI 使用带自定义 Content 的 Button。浏览器挂载 `<button>`，其中的子元素带有 inert。[示例](../../examples/counter/src/press.rs)和[运行时测试](../../crates/rust-native-kit/tests/button_content.rs)涵盖了内容、颜色和名称。

适配器作者请注意：`Kind::Pressable` 是带内容的按钮，使用创建操作码 14，gap 的第 0 位决定是否报告交互状态。文字命令只更新无障碍名称，子视图保持不变。

## 自定义外观和 Web 样式

`.background`、`.foreground` 和 `.radius` 可以接收一个值，也可以接收读取状态的闭包，前提是控件支持该属性。圆角作用于明确设置的背景。这些属性合并成一次绘制更新，结果没有变化就跳过。固定样式不需要订阅状态。参见[绘制测试](../../crates/rust-native-kit/tests/appearance.rs)。平台特有的行为请使用平台选项。直接宿主还可以用 [with_native 和 bind_native](../native/index.md) 取得原生对象。

在实现了 `SizeExt` 的视图上，`.web(...)` 直接操作实际的元素。其他目标平台只对闭包做类型检查，不执行它的内容。静态的 `.class`、`.attr` 和 `.css` 分别用于追加 class、设置可信的字符串属性和设置内联 CSS 属性。`.class_if` 用于一个带条件的 class，`.attr_by` 用于字符串属性，`.css_by` 用于由状态决定的内联样式。绑定的值各自独立更新。每个内联属性只应由一处负责，因为之后的原生绘制可能再次写入它。

%%code 7%%

背景、前景、圆角和绘制的按钮边框都可以使用 CSS 变量，Rust 中的值作为后备值。这些变量会被后代元素继承。请把它们限定在目标选择器内，或者用 `initial` 重置变量，恢复使用 Rust 的后备值。

%%code 8%%
