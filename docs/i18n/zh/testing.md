<!-- english: a7b9bcb4b7f3 -->
# 测试生成的应用

想确认什么，就选对应的检查方式。交互上的改动，用[界面转场检查](transition-testing.md)测试转场期间的键盘、快速输入、取消、调整大小和恢复。

| 命令 | 检查什么 |
| --- | --- |
| `rnkit test --locked` | 应用工作区中的 Cargo 测试，包括无界面的测试 |
| `rnkit test --target web --locked` | Cargo 测试和宿主构建 |
| `rnkit test open_details --target web --locked` | 在运行中的网站上执行一个指定的 UI 场景 |

新项目第一次运行这些命令之前，先执行 `cargo generate-lockfile`。在 CI 中，工作区测试和相关的场景都要运行，因为指定场景时不会运行其他测试。`--filter` 用来选择普通的 Rust 测试。

## 编写场景

默认模板包含 [open_details](../tools/rnkit-build/templates/app/tests/ui.rs)。它检查 Home 按钮，打开 Details，检查返回按钮，返回后再次检查 Home。`app.button("Go back")` 这样的选择器本身不会记录任何操作。调用 `.expect_enabled()` 才会检查按钮是否可用。

其他场景写在 `tests/ui.rs` 中。模板已经导入 `App`，并把 `rnkit-test` 加入了开发依赖。下面使用的是 Reader 示例中的[页码计数器](../tools/rnkit-build/templates/tests/ui.rs)。

%%code 1%%

宏在一个被忽略的 Cargo 测试中录制步骤。CLI 按准确的名称选中它，构建宿主，并把录制的步骤交给单独的驱动。可以用普通的 Rust 循环和函数描述步骤，断言和按下操作在回放时才执行。录制时的 sleep 只会拖慢录制。要等待每个操作的结果，请使用 expect 断言。一个场景有 1–1024 个步骤，并且至少需要一个断言。

每个步骤都会重新查找元素。`expect_text` 中请使用屏幕上唯一的普通文字。`button` 使用按钮的无障碍名称。如果两个按钮同名，在应用中用 `.test_id("reader.next")` 分配稳定的 ID，并在测试中**同时**匹配两个值。

%%code 2%%

匹配到的按钮必须可用，才能按下。匹配不唯一，或无法确定是否按下时，驱动会停止。它绝不会选择第一个匹配项，也不会重试可能已经送达的操作。选择器中不要包含私人数据。更多布局断言见 [Reader 检查](../scripts/reader/README.md)。

## 测试真实的触摸输入

%%code 3%%

用 `rnkit test login_rotation --target ios --json` 或 `--target android` 运行指定的场景。在测试设备上启用停靠式软键盘，并在运行之前关闭首次使用的提示，例如 Gboard 的手写教程。浮动键盘或教程可能会盖住要测试的控件。在移动设备上，`.tap()` 以触摸序列点按按钮中心。请断言操作后的状态，因为仅凭注入成功，无法确定是哪个视图收到了触摸。Android 的 `.press()` 使用无障碍操作。检查命令 `rnkit press` 则分发一个事件。JSON 报告会列出每次按下或点按的激活方式。测试正常结束后，移动端驱动会恢复原来的屏幕方向。在 Android 抽屉的转场期间，按钮操作会等到目标可以访问。抽屉打开时，查询按钮找不到它后面的内容，但关闭按钮仍然可用。

如果 `rnkit press` 或 `rnkit type` 提示输入已确认、但无法读取更新后的界面，请用 `rnkit look` 检查结果，因为应用已经收到了输入。如果命令在确认之前超时，请先检查界面，再决定是否重试。

## 检查大小和间距

用 `.test_id("note.title")` 给可见的元素起个名称。交互之后，即使原来的元素已被替换，也可以用同一个 ID 再次查找。

%%code 4%%

每个尺寸是一项断言。水平间距是目标元素的左边缘减去另一个元素的右边缘，垂直间距是目标元素的上边缘减去另一个元素的下边缘。无论哪种文字系统，都使用物理方向。两个元素要有不同的 ID，每个 ID 必须只对应一个元素。

这些检查使用原生无障碍客户端或浏览器能观察到的边界。Apple 以点报告，Android 把屏幕像素换算成 dp，Windows 按窗口 DPI 把 UI Automation 矩形换算成有效像素，浏览器读取 CSS 像素。裁剪、变换和操作系统的无障碍边距可能影响结果。装饰性视图可能不在无障碍树中，所以请选择可见的控件进行测试。

默认误差是每次测量一个逻辑单位。`title.within(0).expect_width(96)` 要求该断言的宽度完全准确。[布局示例](../scripts/layout/README.md)用 `app.target()` 为 AppKit 的无障碍边框设置明确的误差。测试程序在构建主机上运行，它自己的 `cfg(target_os)` 可能与应用不同。

JSON 报告在 `ui.measurements` 下列出每个测量步骤，包括期望距离、实际距离和误差。持续不匹配时，返回 `LAYOUT` 和最后一次的值。找不到元素时，返回 `MISSING`。判定通过之前，运行器会独立核对测量结果。

## 比较各宿主的测量结果

保存指定场景在每个宿主上的 JSON。比较在本地进行，不需要 manifest、设备或重新构建。你可以比较同一平台上的两台设备，也可以为所有平台设置一个上限。

%%code 5%%

发布检查时，收集**同一个源码版本**的报告，每个目标平台至少一份。从其他构建机器传来的文件，请使用一致的命名。

%%code 6%%

* 每个输入都必须是通过的、带有测量结果的 schema 1 报告。场景名称、步骤数、发布设置、测量步骤的编号、测量种类和期望值必须一致。工具按原来的误差检查每个结果，各平台的误差可以不同。报告不包含源码版本和测试选择器。
* 每个步骤的差值，是观察到的最大值减去最小值，以逻辑单位表示。`--max-spread` 是额外的上限，包含边界值。例如，6 和 10 都符合 8 ± 2 的期望，差值是 4，上限为 2 时就会被拒绝。不设置上限时，只给出汇总。
* `--require-all` 检查是否包含 iOS、Android、macOS、Windows 和 Web。同一目标平台可以有多份报告。输入顺序决定每个 `actual` 数组中值的顺序。比较结果不包含路径、设备标识符和文字内容。它接受 2–64 个文件，每个最大 4 MiB。
* 差值超过上限时，命令以失败结束，代码为 `LAYOUT_SPREAD`。输入不完整或不兼容时，代码为 `LAYOUT_REPORT`。命令绝不会把报告发送到服务器。

这些值描述的是无障碍边框或 DOM 边界，系统控件实际绘制的范围可能更小。裁剪、颜色和字形，请另外通过截图检查。

例如，在源码目录中运行 macOS 的对齐检查。

%%code 7%%

它使用与 UI 测试相同的页面和内边距样例，用 `alignmentRectForFrame:` 读取原生的对齐矩形，并打印视图边框和无障碍边框。在一次运行中，284 × 40 的标签有 284 × 40 的对齐矩形、288 × 40 的视图边框和 286 × 42 的无障碍边框。布局间距为零的相邻标签，无障碍间距报告为 −2。Android 还会把逻辑位置取整到硬件像素。在页面和内边距样例上，各宿主之间的最大差值分别是 2.38 和 2.19，都超过上限 2。修改误差之前，请检查受影响的控件和各个测量值。

对齐探测以相同的顺序按下相同的按钮，包括在选中第二个标签页时恢复完整宽度。查找标签时，它会跳过隐藏的页面，并在对齐间距旁边报告无障碍间距。在另一次对全部 71 个距离和尺寸的交叉检查中，探测得到的无障碍值与 AppKit 驱动一致。诊断时，把 AppKit 对齐矩形与其他驱动的值放在一起比较，最大差值为 0.381 个逻辑单位。原来的无障碍报告保留原来的结果。

## 滚动指定的视口

用 `.test_id("page")` 给滚动容器一个稳定的 ID。请求一次滚动，然后观察应用的变化。方向指的是你想看到的内容所在的方向，例如在 iOS 上，向下滚动使用手指向上的手势。

%%code 8%%

水平视口使用 `scroll_right()` 和 `scroll_left()`。驱动在每次操作时都会重新查找 ID。UIKit 使用轻扫，Android 使用带方向的无障碍操作，Windows 使用 UI Automation 滚动模式，AppKit 使用滚动条的翻页按钮，浏览器则滚动一个可视区域的宽度或高度。控件没有受支持的滚动接口时，可能返回 `UNSUPPORTED`。在 macOS 上，请保持原生滚动条启用。

滚动的距离和惯性取决于宿主。请求成功后，视口也可能仍停在边缘。请检查可见的结果，例如由 `.on_scroll(...)` 更新的指示，或两个元素之间的距离。只有滚动请求的场景无效。参见[滚动样例](../scripts/layout/README.md#scroll-on-both-axes)。

## 编辑备注

用 `.test_id("note.title")` 设置的 ID 匹配单行输入框或多行文本框。ID 与当前的值和占位文字无关。

%%code 9%%

`fill` 让控件获得焦点，并替换它的内容。`clear()` 是 `fill("")` 的简写。请观察输入框中的结果或其他 UI 变化，尤其是应用可能拒绝编辑的时候。`expect_focused()` 只观察键盘焦点，不会请求焦点。转移焦点或点按背景之后，使用 `expect_unfocused()`，它要求编辑器仍然存在，并且没有键盘焦点。两个断言都不检查软键盘是否可见。每个步骤都会重新查找编辑器。输入最多 4,096 个 UTF-8 字节。多行文本框用 `\n` 换行，其他控制字符在录制时就会被拒绝。

`field.submit()` 向有焦点的输入框发送一次原生的回车操作，之后请断言应用的状态。对于上面的示例，录制测试之前，请给标题输入框加上提交处理函数。

%%code 10%%

浏览器测试在选中的输入框中按 Enter。AppKit 只针对启动的进程。Windows 针对新窗口中有焦点的原生子窗口，并检查它的进程和线程。XCTest 在有焦点的控件中输入回车。Android 在 API 30 及以上使用无障碍 IME 操作。操作不可用时，报告 `UNSUPPORTED`。硬件键盘和输入法候选词的选择，请放在真机测试计划中。

[备注样例](../scripts/fields/README.md)检查两种编辑器和绑定的 Rust 状态。驱动分别使用 AppKit 无障碍文字替换、XCTest 的全选和输入、Android 无障碍操作、Windows UI Automation 的值模式，或 Playwright。它测试的是已提交的改动。输入法组字、实体键盘和候选词选择，请在相应的平台上单独测试。

* 对于空输入框和内容恰好等于占位文字的输入框，XCTest 可能给出相同的值。无法区分时，直接断言其中任何一个值都会返回 `UNSUPPORTED`。请改为检查绑定的计数器或依赖它的按钮。外部的 XCTest 运行器会在运行时探测可选的 `hasKeyboardFocus` 谓词，没有它时也会返回 `UNSUPPORTED`。应用中不包含 XCTest 查询。
* Android 使用宿主的 Gradle 工具链，构建一个临时的、仅用于测试的 instrumentation APK。对于不带图片的场景，它只对自己的包进行 instrumentation，并通过 [UiAutomation](https://developer.android.com/reference/android/app/UiAutomation) 观察应用。CLI 使用全新的包名，拒绝替换已有的运行器，并在每次测试后尝试删除它，驱动失败时也一样。运行器把场景保存为私有的测试资源。请在测试设备上使用虚构的输入。应用的 APK 不包含运行器和场景。

## 在宿主上运行

在能够构建所选目标平台的机器上使用 CLI，并使用专门的应用 ID 和测试数据。在移动设备上运行时，会覆盖安装具有该 ID 的应用，并可能保留其本地数据。桌面测试会启动新的实例。浏览器测试使用全新的上下文和临时的回环网站。CLI 通过下列接口控制正常构建的应用。

| 目标平台 | 驱动 | 额外准备 |
| --- | --- | --- |
| macOS | Accessibility API | 交互式 Mac 桌面、Xcode 工具，并给启动测试的进程授予辅助功能权限 |
| Windows | UI Automation | 当前用户的交互式桌面和 .NET 8 SDK。在会话 0 或非交互式环境中，运行器会在启动应用之前报告 `INTERACTIVE_DESKTOP_REQUIRED`。 |
| iOS | XCUITest | Xcode，以及一个已启动的 iPhone 或 iPad 模拟器，或明确指定的 `--device` |
| Android | 独立测试 APK 中的 UiAutomation | 已解锁的模拟器或已授权的设备。APK 必须可以安装，请使用调试构建、你签名的发布版或[临时的发布版副本](#test-an-android-release-apk)。 |
| Web | Playwright | Node.js、应用可以找到的 `playwright` 包，以及所选浏览器的程序 |

%%code 11%%

桌面和移动测试运行期间，不能有其他操作干扰所选的桌面或设备。每台设备同一时间只运行一个测试。默认浏览器是 Chromium，`--browser webkit` 和 `--browser firefox` 选择对应的 Playwright 引擎。`--release` 同时作用于测试计划和应用构建。测试命令不会进入部署的应用。

### 跨启动恢复会话

使用测试账号和隔离的后端。用相同的包 ID、端点、配置、feature 和签名身份打开第二个场景。在操作之前，先断言它打开了预期的账号和内容。还要试一试离线启动。更换后端时，应用可能会有意选择另一个本地数据库。

在 macOS 上，`rnkit dev` 和 `rnkit test` 的 ad hoc 签名可能不同。宿主在等待 Keychain 提示时，可能会停在启动画面，导致第一个 UI 断言超时。请检查是否有系统提示，并参见[开发签名](./native/apple.md#development-signing)。跨原生构建测试时，两条命令要使用相同的开发身份。请保留数据库和它原来的密钥。

在 iOS 上，面板转场期间，输入框就可能出现在无障碍树中。如果表单在出现时请求焦点，请先等待 `field.expect_focused()` 再填写，并在提交之前检查值，提交后也要确认得到的界面。

## 测试 Android 发布版 APK

对于指定的场景，`--android-test-key` 会创建发布版 APK 的临时副本。独立的运行器使用它的 Android 调试密钥，并在安装之前用 [apksigner](https://developer.android.com/tools/apksigner) 验证副本。原来的 APK 和宿主的签名配置都不会改变。结果中包含 `ui.androidTestKey = true`。测试后会删除运行器和临时文件，安装的应用则留在所选设备上。请使用签名身份兼容的专用测试设备。安装有冲突时会失败，不会删除应用数据。

%%code 12%%

在独立的 Android 运行器中，选择器超时后，CLI 会在停止应用之前检查默认的包进程。确认进程不存在时，报告 `APP_EXITED`；进程仍在运行或无法确定时，保留 `MISSING`。如果自定义启动器使用不同的进程名，请另外检查那个进程。

APK 已由宿主签名时，不要使用这个选项。快照仍需要调试构建。带有虚拟列表、网络图片、标签页和文本输入的示例，见[对话检查](../scripts/inbox/README.md)。[四个标签页的应用](../scripts/layout/README.md#switch-between-retained-pages)结合了布局断言、原生滚动操作和对 100,000 行的编辑。通过公开的 CLI，相同的步骤可以在每个宿主上运行。

## 比较渲染后的像素

跨平台的布局检查使用逻辑距离。如果缺陷可能藏在大小正确的控件内部，例如文字被裁掉，请使用截图。操作系统、渲染器、窗口或设备尺寸、像素密度、主题、语言区域、字体设置和驱动版本的每种组合，都要有单独的参考图。

在[布局示例](../scripts/layout/README.md)中，先等内容出现，再只截取有标识的控件。整个窗口的截图可能包含标题栏、系统时钟、焦点框或其他变化的内容。

%%code 13%%

%%code 14%%

1. 从专门的测试应用和虚构数据开始，每个步骤使用不同的名称。截图需要 `expect_snapshot` 步骤和 `--snapshots PROFILE`。配置名用来区分参考文件，不会改变设备的设置。名称和配置名可以使用 1–64 个小写 ASCII 字母、数字、下划线和连字符。一个场景最多截取 16 张图片。
2. 第一次运行时，命令会以非零状态退出，并报告 `NO_BASELINE`。请检查 `ui.snapshots` 中的每张 `actual` PNG，再复制到列出的 `baseline` 路径。对于上面的页眉，路径是 `tests/snapshots/web/chromium/profile-wide-light/case-note_details/shot-header.png`，相对于应用 manifest 所在的目录。审核过的参考图要与测试一起提交。CLI 绝不会写入参考图目录。
3. 再次运行相同的命令。完全一致时，报告 `matched`，改变的像素为零。渲染不同时，返回 `SNAPSHOT_MISMATCH`。请打开 `target/rnkit/test-results/` 下的 `expected`、`actual` 和 `diff` 图片。每次都使用新文件夹，所以之前的失败记录会保留。这些文件可能包含应用中显示的文字，分享之前请先在本地检查。

`app.expect_snapshot("expanded")` 截取测试窗口或浏览器视口。`app.element("note.title").expect_snapshot("title")` 需要唯一的 ID。每次交互之后，请用文字、状态或几何断言等待内容稳定，并在测试样例中关闭会移动的内容。快照不会等待动画、时钟或网络请求结束。

| 驱动 | 截取范围和额外要求 |
| --- | --- |
| macOS | ScreenCaptureKit，macOS 14 或更高版本，只有一个可见的应用窗口，并已授予屏幕录制权限 |
| Windows | 对启动的窗口使用 Windows Graphics Capture，Windows 10 内部版本 19041 或更高，.NET 8 和兼容的图形设备 |
| iOS | 模拟器上的 XCTest，只有一个前台应用窗口，没有键盘和警告框 |
| Android | API 28 或更高版本上，对有焦点的 activity 使用 PixelCopy。请使用可调试的 APK，临时运行器使用相同的调试签名密钥。不包括安全窗口。 |
| Web | 临时网站上的 Playwright 视口或可见元素。截取期间隐藏光标。 |

Android 的图片运行器对调试应用进行 instrumentation，以读取应用自己的窗口。不带图片的普通 Android 步骤使用独立的运行器包。Android 发布版使用快照时，返回 `SNAPSHOTS_REQUIRE_DEBUG`。驱动绝不会改为截取整个桌面或设备屏幕。

比较使用解码后的 RGBA 像素，忽略完全透明像素的 RGB 值。大小改变时，两个画面重叠区域之外的所有像素都计为改变。图片必须是 PNG，最大 48 MiB，每边 1 到 8192 像素，总数不超过 16,777,216 像素。截图或参考图无效时，报告 `SNAPSHOT_UNAVAILABLE`。改变的像素标为粉色。宽高比相差很大时，只有差异图可能缩小到一半。`changedPixels` 始终统计原始像素。

比较在回放之后进行。即使之前的图片不同，驱动失败仍是主要结果。否则，`ui.observed` 记录回放的步骤数，`ui.completed` 停在第一张图片失败之前，`ui.snapshots` 列出所有完成的截图。

## 阅读结果

`--json` 向 stdout 写入一个结果，构建和驱动的日志写入 stderr。请检查退出状态、`ok`、`ui.status` 和完成的步骤数。驱动失败之前，构建可能已经成功。操作失败时，`ui.failedStep.number` 从一开始计数，`ui.completed` 只统计之前成功的步骤。`MISSING`、`AMBIGUOUS` 和 `STATE` 分别表示找不到元素、有多个匹配，以及控件一直没有达到要求的状态。设备、驱动或权限不可用，以及宿主不受支持，都不算通过。

要在 SDK 源码目录中用一个临时应用测试 ID 匹配和歧义，运行 `RNKIT_CHECK_UI=1 sh tools/rnkit/check-build.sh macos`，也可以换成其他平台。`RNKIT_DEVICE` 和 `RNKIT_BROWSER` 为这个脚本选择测试设备或浏览器。
