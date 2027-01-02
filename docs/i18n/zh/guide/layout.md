<!-- english: 97c9ed744c7d -->
# 布局

行、列、尺寸、间距、层叠，以及按条件显示的内容。

示例的前两行按钮使用系统外观，第三行是同一种原生按钮，只是设置了纯色填充、标题颜色和圆角。输入和焦点仍由平台负责，各平台使用相同的约束。标准控件实际绘制的区域可能比它的布局矩形小。

同级视图之间的间距用 `.gap()`，stack 内部的统一留白用 `.padding()`，最小尺寸用 `.min_width()` 或 `.min_height()`。长度都是整数的逻辑单位（pt、dp、DIP 或 CSS px）。文字测量和最终摆放由各个宿主完成。没有指定尺寸时，采用宿主给出的固有大小；移动端按钮会保证最小触摸区域。stack 默认在交叉轴上居中排列子视图。要分配主轴上的剩余空间，请给子视图设置权重。

## 窗口和页面的范围

如果根视图是行、列、层叠容器或滚动视图，宿主会把窗口或页面的可用范围交给它。固定尺寸和滚动视图上明确设置的 `.viewport(width, height)` 优先。想让根容器保持刚好容纳内容的大小，使用 `.intrinsic()`。嵌套的 stack 和单个控件按平常的方式确定大小。

%%code 1%%

屏幕内容会自动避开时钟、主屏幕指示条和摄像头开孔，背景则铺到边缘。上例中的内容在每一侧至少留出 16 个逻辑单位；如果底部安全区是 34 点，底部内边距就是 34 点。地图或照片这类需要铺满整个屏幕的内容，请在最外层容器上使用 `.edge_to_edge()`。在 `stack!` 中，带 `.fill()` 的层会铺到边缘，每一层里的内容各自避开安全区。

要自己处理边缘，可以给行、列或层叠容器加上 `.safe_area()`，也可以用 `.safe_top()`、`.safe_bottom()` 和 `.safe_horizontal()` 选择边。一开始就使用其中任何一个，或读取 `environment().safe_area()` 的屏幕，不会再自动加内边距。在视图树的同一条路径上，每条边只应用一次。嵌入式宿主和原生弹出界面可能已经预留了空间。API 30 之前的 Android 保留系统的窗口适配方式。

软键盘与安全区分开处理。要让页面在输入时保持完整高度，请在根 stack 上使用 [`.keyboard_overlay(|| true)`](text-input.md#the-keyboard-on-a-phone)。

调整窗口大小时，宿主会重新测量和摆放同一批视图。带页脚的纵向滚动页面可以写成 `scroll_view(col! { body, view().grow(1), footer }.fill())`：内容少时，列会填满可视区域；内容多时，就可以滚动。间距的变化用响应式属性处理，只有结构改变时才用 `switch_view`。如果用窗口尺寸作为表单的键，每次调整大小都会丢弃其中的原生输入框。

### 重新加载后保持页面宽度

[初始模板的页面组件](../../tools/rnkit-build/templates/app/src/components/page.rs)在两侧各留 20 个单位的内边距。里面的 `.fill_width().max_width(480)` 让父视图从第一次布局起就决定宽度。带有 `.fill_width().height(52)` 的按钮会随页面一起改变宽度，放在较小的窗格里也一样。

第一次调用 `environment().width()` 时，宿主可能还没报告尺寸，结果是零。如果用它算出固定的 `.width(...)`，这个值就再也不会变。当 `rust_native::LIVE_SIZING` 为 false 时，`.bind_width(...)` 和 `.bind_dimensions(...)` 也是如此，在开发 VM 或更新 VM 中运行的界面代码就属于这种情况。直接构建的 macOS、WinUI 和浏览器版本支持实时的尺寸绑定。如果页面要在所有宿主上都能调整大小，请使用原生的填充、内边距和最大尺寸。

### 更新旧项目

0.1.7 之前生成的项目，需要合并 [Android activity 配置](../../tools/rnkit-build/templates/hosts/android/src/main/AndroidManifest.xml)，旋转时 activity 才不会被销毁。如果已经设置了 [iOS 根背景](../../tools/rnkit-build/templates/hosts/ios/App.swift)，请保留它。自定义的 [Web 宿主](../../tools/rnkit-build/templates/hosts/web/index.html)要让内容铺满屏幕，需要一个有边界的根元素和 `viewport-fit=cover`。

## 子视图

在有边界的父视图中，用 `.fill()`、`.fill_width()` 和 `.fill_height()` 填满空间。在层叠容器中，填满的范围要扣除父视图的内边距和子视图自己的 inset。在列中使用 `.fill_width()`，在行中使用 `.fill_height()`。要与同级视图分配主轴空间，使用 `.grow(1)`。之后再明确设置宽度、高度或最小值，会取消该轴上的填充。如果先设置了最小值再添加填充，最小值会保留。参见[填充和固定范围](../../scripts/layout/README.md#fill-and-fixed-bounds)。

[颜色选择器](../../examples/counter/src/swatches.rs)在行上使用 `.align(Align::End)` 实现底部对齐。在列上，start 和 end 跟随阅读方向。`.padding_x(8)`、`.padding_y(12)` 和 `.padding_edges(start, top, end, bottom)` 可用于 stack 和层叠容器，每条边以最后一次设置为准。内边距从边框内侧算起。

[阅读预览](../../examples/counter/src/spacing.rs)可以改变间距、统一内边距和字号，同时保留原生输入框。固定长度不需要订阅状态。状态改变时，只有受影响的布局或样式会发送给宿主。

三种容器都支持固定的或响应式的内边距。用 `.padding(edge)` 把同一个值绑定到所有边，用 `.padding_x(edge)` 调整一个轴，用 `.padding_edges(edge, 6, move || edge.get() + 4, 10)` 混合使用不同的值。后面的设置会覆盖相应边上之前的设置。参见[实时内边距示例](../../scripts/layout/insets.rs)。

%%code 2%%

`view()` 创建一个纵向容器。[外观测试](../../crates/rust-native-kit/tests/appearance.rs)检查了这种写法配合响应式背景的情况。颜色变化更新的是现有的表面。如果一个批次结束时又回到原来的颜色，就不会发出绘制更新。

%%code 3%%

浏览器测试检查三种视口大小，以及 16、20 和 32 CSS 像素的根字号。在 macOS 上，它还会运行下面的 AppKit 测量命令，并在默认字号下比较全部 13 个对齐矩形。标签的中心和宽度允许半个单位的误差。取决于字体的行高必须能放进所在的行。这里比较的是逻辑矩形，不测量帧时间。

%%code 4%%

## 按权重分配的行和列

%%code 5%%

要给行一个有边界的宽度，或给列一个有边界的高度。没有权重的子视图保持固有大小或明确设置的大小。`spacer()` 占一份。`.grow(weight)` 可以加在行或列的任意直接子视图上，并且要写在最后，值为零表示没有权重。在第二个示例中，剩余的 258 个单位分成 86 和 172。空间紧张时，最小值和原生控件的约束可能影响分配结果。想按比例分配，就不要指定主轴上的长度。`#[component]` 上的尺寸修饰符作用于它的根控件，不会多出一层父视图。

原生实现分别是 Auto Layout 比例约束、Android LinearLayout 权重、WinUI Grid 轨道和 CSS flex。普通的 WinUI stack 仍使用 StackPanel。用 `--shares` 启动[示例](../../examples/counter/src/shares.rs)，或者在 Web 上打开 `#shares`。适配器的版本必须匹配。布局标志的第 6 位表示把权重放进 margins 字，第 7 位标记父 stack。

## 条件内容

%%code 6%%

用 `when(condition, build)` 显示或隐藏视图。没有 `otherwise` 时，空区域两侧的间距仍然保留。

如果内容中包含滚动窗格，这个区域**两个轴**上都要有尺寸。固定长度、绑定的长度、填充或父视图按权重分配的份额都可以。只设最小值时，内容仍然可以继续变大。RNKit 把得到的视口传给 `when` 或 `switch_view` 当前的分支，并保留子视图明确设置的长度和 `.intrinsic()`。下面的示例中，只有滚动区域占用剩余的高度。

%%code 7%%

在支持实时尺寸的宿主上，上面绑定的宽度变化时，预留的空间会随之收起。有些宿主只读取初始宽度，这时请把会变化的结构放进带键的区域。数据量很大时，使用能复用可见行的 `list`。

`switch_view` 根据一个值显示对应的视图，例如当前页面或记录 ID。

%%code 8%%

这个区域会用当前值调用一次构建函数。值没有变化时，保留同一个子视图，包括其中的输入框和局部状态。值改变时，销毁原来的子视图并新建一个。像上面的草稿这样需要共享的状态，请放在构建函数之外。切换回来时，局部状态会重新创建。要让各个界面一直存在，请使用 `tabs()`。

更新时，先计算父级的选择条件，再计算子级的条件和属性。一个批次里键变来变去，只要最后还是原来的键，控件就不会重建。只需要更新、不需要替换视图的值，请在属性闭包里读取。参见[区域示例](../../examples/counter/src/regions.rs)。运行 `cargo run --release -p counter --example region_cost` 可以单独测量 Rust 部分的耗时。

## 重叠的子视图

%%code 9%%

`stack!` 把第一个子视图放在最底层。原生容器在每个方向上取最大子视图的大小，再加上内边距，并受声明的最小尺寸和可用空间约束。默认位置是居中。用 `.align()` 设置共同的位置，在某个子视图上用 `.at()` 单独指定。组件会把位置传给它的第一个原生控件，不会多加一层包装。需要依次排列和间距时，使用 `row!` 或 `col!`。

| 起始侧 | 中间 | 结束侧 |
|---|---|---|
| TopStart | Top | TopEnd |
| Start | Center | End |
| BottomStart | Bottom | BottomEnd |

start 和 end 跟随阅读方向。这是九个固定的位置。测量和点击测试由平台负责。子视图仍可能有平台特有的行为，例如禁用的控件、自定义的 z 位置，或会拦截输入的原生视图。

## 在 stack 中精确定位

%%code 10%%

- 先设置尺寸、外观和事件处理函数，最后再写与层叠有关的修饰符。得到的结果直接放进 `stack!`，或传给层叠容器的 `.child()`。
- `.inset().start(8).top(6).end(8).bottom(4)` 在一个子视图周围预留空间，没写的边为零。这些整数逻辑长度会计入父视图的测量大小。每条边以最后一次设置为准。
- `.offset(dx, dy)` 在对齐之后再做物理平移。x 为正时向右，y 为正时向下，多个偏移会相加。`.offset_by(move || (dx.get(), dy.get()))` 把平移绑定到状态。
- `.position(x, y)` 先把子视图的左上角对齐到内容区域的物理左上角，再加上给定的平移。原点包含父视图的内边距和子视图的 inset。在从右到左的布局中，它依然从左边算起。原生控件平移前的大小仍参与测量，移动本身不改变测量大小。请为整个移动范围留出足够的空间。超出父视图部分的裁剪和点击测试取决于宿主。
- `.position_by(move || point.get())` 接受返回 `Point` 或坐标对的闭包，两个轴一起更新。坐标是有限的有符号 `f32` 逻辑单位，宿主可能把它取整到像素网格。非有限值和溢出会在构建时 panic。点相同时不会写入宿主。
- 这个[示例](../../examples/counter/src/overlay.rs)在每个平台上都可以通过激活按钮来移动它。浏览器中的按钮还演示了在支持键盘激活的控件上使用原生指针捕获。要在所有平台上制作自定义的可拖动表面，见[手势](gestures.md)。AppKit 更新已有的位置约束，UIKit 使用视图变换，Android 和 WinUI 设置 translation，浏览器使用 CSS `translate`。

[重叠示例](../../examples/counter/src/overlay.rs)在一个大的重置按钮上方放了两个小控件。运行 AppKit 示例使用 `cargo run --locked -p counter --example macos -- --layers`；在 Web 上，给计数器网址加上 `#layers`；在 iOS 上，用 `-layers` 启动计数器。在 Android 上，安装调试版 APK 后，`python3 examples/counter/hosts/android/check.py emulator-5554 --layers` 会检查全部三条路径。在 Windows 上，先用 `--layers --check` 运行计数器，再用 `--rust --layers --check` 运行一次。

适配器作者请注意：`Kind::Overlay` 使用创建操作码 10。传输时使用 `Command::wire_tag()`。高四位在层叠容器之外为 0，1–9 表示逻辑对齐，10 表示物理左上角，15 表示带 inset 的子视图。编码 15 会在现有布局字之后、字段占位符之前，加上对齐字节和四个小端 u16 长度（start、top、end、bottom）。操作码 11 以小端 f32 写入 x 和 y。自定义渲染器必须实现 `set_translation`。在 `Layout` 字面量中使用 `..Default::default()`，可以给 `placement` 和 `insets` 取默认值。Android 和 Windows 的命令宿主要与 Rust 库一起重新构建。非批量的 JNI 创建方法也接收一个 insets 字。

## 长标题和图像

这个[个人资料示例](../../examples/counter/src/profile.rs)在 268 个单位宽的一行中，放了 40 个单位的头像和 64 个单位的操作按钮。除去两处 10 个单位的间距，标题还剩 144 个单位。文字实际占用的宽度可能不到 144 个单位。完整的字符串仍保留在原来的标签上。

%%code 11%%

文字会按需要换行。只要一行时用 `.lines(1)`，要以省略号结尾时用 `.ellipsis()`。要让换行位置可以预期，请设置明确的宽度，或让它占有限宽度的行中的一份。新的 `TextStyle` 默认是 17 个逻辑单位、居中、常规字重。用 `.text_style(move || ...)` 可以通过一次原生写入修改多个属性。字体度量、缩放和可用字重取决于宿主。

文字可以直接使用 `.background`、`.padding`、`.radius` 和 `.border`，例如 `text("New").padding(6).radius(8).background(ACCENT)`。也可以使用半透明颜色：`.background(Color::WHITE.opacity(0.6))`。

用 `.vertical_align(Align::Start)`、`Align::Center` 或 `Align::End`，可以在较高的标签中放置整块文字。例如，`text("Title").dimensions(192, 64).vertical_align(Align::End)` 把文字放在底部。`.text_align(TextAlign::Start)` 则单独控制每一行的起始边。改变行数限制不影响明确设置的高度。响应式的 `TextStyle` 可以改变两个轴，不需要重新挂载标签。字形仍由宿主测量和绘制。

这个[封面示例](../../examples/counter/src/covers.rs)把两个带样式的标签放进一个支持无障碍的操作里。容器支持双色线性渐变、向内的边框和阴影高度。边框为 2、内边距为 16 时，内容区域从外边缘向内 18 个单位处开始。阴影不会扩大布局或点击区域，它的绘制和裁剪因平台而异。

%%code 12%%

渐变闭包可以返回 `None`，露出背景。渐变盖住填充时，不会计算背景闭包。这个示例在同一组控件上来回切换两者。在 Web 示例中打开 `#profile` 或 `#covers` 就能试用。

## 在父视图中约束一组内容

如果表单在窄窗口中应该占满宽度，在宽的桌面窗口中又不再变宽，可以使用 `.fill_width().max_width(380)`。最大尺寸与明确设置的最小尺寸冲突时，以最小尺寸为准。`.aspect_ratio(3, 2)` 表示宽高比。固定一个轴，另一个轴就会跟随。两个轴都固定时，以固定值为准。

%%code 13%%

`fit_box` 使用父视图分配的矩形，以中心为基准等比缩放整个设计，包括偏移和文字。请把它放进有边界的区域，例如层叠容器或可伸展的位置。如果只想要视觉上的缩放，不想影响原来的布局，使用 `.scale()`。

`.hit_test(false)` 让指针输入穿过整个装饰性子树。如果模态背景需要挡住下面的界面，就要保持它可交互。四个圆角从左上角开始按顺时针排列。阴影的参数依次是颜色、模糊、水平偏移和垂直偏移，偏移为正时向右、向下。宿主支持时使用它的连续圆角曲线，否则使用普通圆角。阴影的形状和裁剪取决于宿主的合成器。不要对绘制外阴影的同一层做裁剪。

这些选项需要内置的原生渲染器或第 7 版 VM 桥接。旧的紧凑 `encode` 流不包含这些额外的布局字段、单独的圆角和自定义阴影。
