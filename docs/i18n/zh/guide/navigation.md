<!-- english: aec823f59458 -->
# 导航

栈、标签页、链接和独立窗口。

## 覆盖还是保留标签栏

在每个平台上，详情界面默认会盖住标签栏和页眉。开启 shell 路由就能让标签栏留在屏幕上，可以对整个应用开启，也可以只对一个详情界面开启。

%%code 1%%

只要下层的详情界面盖住了标签栏，在它上面再打开的详情界面也一定会盖住。iPad 的标签栏位于顶部，始终保留。

## 工具栏操作

`toolbar_button(asset, label)` 创建一个带标签的图标，默认操作区域为 44 点。iOS 适配器使用系统按钮，并在 UIKit 支持时使用玻璃效果。其他宿主使用你提供的模板图片。`back_button` 在 iOS 上显示返回箭头，挂载期间还会处理 Android 的系统返回操作。接到现有的导航上就能用。

%%code 2%%

`toolbar_action("Save")` 是工具栏上用文字表示的主要操作。在 iOS 上，它是醒目的系统按钮，系统支持时带有玻璃效果。其他宿主绘制一个填充按钮。`.tint(color)` 设置按钮表面的颜色。

%%code 3%%

`.ios_symbol("gearshape")` 让 iOS 优先使用系统符号，`.foreground(color)` 给图标着色。`bar_material(active, background)` 为滚动页眉提供一个不可交互的背景层：在 iOS 上使用薄材质，在其他宿主上使用给定的颜色。页面结构、抽屉和弹出方式由应用决定。

## 转场

不做选择时，各平台使用自己的转场。

| 平台 | 打开详情界面 |
| --- | --- |
| iOS | 从侧面滑入，支持边缘滑动返回 |
| Android | 设备在两个 activity 之间使用的动画 |
| Windows | 略微上移并淡入 |
| macOS、Web | 直接显示下一页 |

指定一种转场，就能在所有平台上得到相同的动画。返回时反向播放。

%%code 4%%

`slide`、`slide_up`、`fade`、`zoom`、`none` 和 `platform` 可以直接使用。`enter` 描述新页面从哪里开始，`exit` 描述下面的页面最后到哪里。偏移是页面大小的比例，所以 `offset(0.0, 1.0)` 表示向下整整一页的高度。在 iOS 上，边缘滑动会让所选转场跟随手指反向播放。

## 自定义返回按钮

用 `rust_native::system_back`，可以让 Android 的系统返回和页面上的返回按钮走同一个处理函数。按钮保留自己的样式和无障碍标签。

%%code 5%%

如果页面上有输入框，请测试两种情况：键盘打开时按返回，以及键盘收起后再按一次。一次返回绝不能连退两个页面。参见[界面转场检查](../transition-testing)。

## 栈、标签页和链接

[章节示例](../../examples/counter/src/chapters.rs)让多个普通按钮共用一个菜单句柄。自定义侧边栏或键盘命令也可以选择标签页。

%%code 6%%

- 在层叠容器中使用 `pages.fill()`，在高度有边界的列中使用 `pages.fill_width().grow(1)`。作为根视图的 stack、层叠容器和滚动视图默认填满页面。用 `.intrinsic()` 可以让容器保持合适的大小并居中。单个标签或按钮保持自然大小。参见[可调整大小的页面示例](../../scripts/layout/README.md#fill-the-active-page-after-a-resize)。
- 只有一个栈时使用 `navigation_stack(home())`，需要多个独立的栈时使用 `tabs().tab(key, screen).initial(key)`。先声明标签页，再调用 `.handle()`。句柄可以复制。`.selected()` 和 `.is_selected(key)` 是响应式的。
- 切换页面默认带动画。在 `navigation_stack`、`tabs` 或 `tab_scaffold` 上使用 `.animated(false)` 可以关闭所有转场。系统要求减弱动态效果时，也会跳过动画。
- iOS 的标签页框架使用 UIKit 导航控制器。嵌入的 iOS 栈使用限定在自身范围内的 Core Animation 转场。Android 在当前 Activity 内使用原生的滑动和淡入淡出转场。第一次挂载、恢复历史记录和重新连接宿主时，不播放转场。系统开启了减弱动态效果时，以系统设置为准。
- 标签页在第一次选中时才构建。隐藏的界面保留状态、原生控件、滚动位置和历史记录，但不能激活按钮、完成手势或进行导航。它的生命周期在移除时才结束，所以只切换标签页不会取消后台任务。
- `nav.push(screen)`、`nav.replace(screen)` 和 `nav.reset(screen)` 作用于当前标签页。在标签页的根界面返回，不会切换到之前的标签页；在嵌套的栈中，可以回到外层的详情界面。可以从操作中返回请求、调用 `.send()`，或者等待带类型的结果。`nav.finish(value)` 返回一个值，`nav.back()` 表示取消。所属的界面已经销毁时，回调不能再写入。
- `.dismissible(false)` 阻止系统关闭详情界面，代码仍可以主动调用 `.back()`。系统的返回回调只作用于它所属的详情界面，不会误退别的界面。如果应该由操作系统处理返回，`Runtime::system_back()` 返回 false。
- 在 UIKit 上，详情界面支持从屏幕起始边缘滑动返回。AppKit、WinUI 和 DOM 在窗口或挂载范围内处理 Escape。WinUI 还支持 Go Back 和手柄的 B 键。在 API 33 及以上，Android 会向系统调度器注册。
- 在 Android 14 及以上，从任意一侧边缘做系统返回手势，都可以露出保留着的页面。上一个页面已有尺寸时，预览用原生覆盖层显示。通过深层链接进入时，上一个页面可能还没有测量，这时只有当前内容会滑动。取消手势后，草稿、焦点和路由都不变。用按键返回，或关闭了动画时，会直接返回。测试方法：在启用了手势导航和动画的模拟器上使用调试版 APK，运行 `python3 examples/counter/hosts/android/check.py emulator-5554 --predictive`。
- 使用旧平台回调的自定义 Activity，可以把它转发给 `android::system_back(env, key)`，返回 false 时再调用父类的方法。
- 由 Rust 管理的宿主，在 macOS 上用 `--chapters` 运行，在 iOS 上用 `-chapters`，在 Windows 上用 `--rust --chapters`，在 Android 上用 `--es screen chapters`，在 Web 上用 `#chapters`。弹出界面相关的钩子，只在原生视图由 Rust 管理时可用。
- Web 的标签页不会改动 URL 和浏览器历史记录，除非所有者调用 `.browser_history(...)` 或更底层的 `web::bind_history`。[链接页面演示](../../examples/counter/src/links.rs)使用同样的保留栈和界面类型。

### 通过链接打开界面

给公开的标签页根界面分配唯一的应用路径，其他根界面用 `.tab(...)` 保持私有。每个详情界面都要在解析函数中明确处理，包括检查用户是否有权查看。

%%code 7%%

- 在操作中或分组挂载之后，调用 `menu.open_path(path)`。返回 true 表示请求已被接受。在 effect 中用 `menu.visit()` 可以观察最终生效的路径。来自外部历史记录或初始链接时，使用 `menu.restore_path(path)`。所有者已关闭、转场被阻止或路径未知时，返回 false。
- 传入解码后的绝对应用路径，最长 4,096 字节。编码过的分隔符会被拒绝。解码后的路径中，空段、点段、空白、控制字符、反斜杠、百分号、查询和片段都无效。原生和 Web 的辅助函数使用同一个路径解码器。
- 在新的原生应用中，在 `[package.metadata.rnkit.app]` 下添加 `schemes = ["notes"]`。构建所属界面时调用 `menu.bind_url("notes", "open")`，就能接受 `notes://open/diary/42`。每个链接只作用于接收它的窗口。请注册 scheme，并在解析函数中检查用户的访问权限。仅有 scheme 并不代表拥有权限。
- 需要自定义处理时使用 `on_open_url`。`link_path(url, "notes", "open")` 检查完整的 scheme 和 ASCII 主机名，拒绝端口和凭据，并解码出一个绝对路径。[宿主示例和测试](../../scripts/links/README.md)涵盖冷启动、运行中的应用、重复链接、被拒绝的路径、保留的标签页和返回。
- 新生成项目中的 [iOS scene](https://developer.apple.com/documentation/uikit/uiscene/connectionoptions/urlcontexts)、[AppKit delegate](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/application(_:open:)) 和 [Android activity](https://developer.android.com/guide/components/activities/tasks-and-back-stack) 会转发收到的地址。Android 使用 `singleTop`，让顶部的 activity 可以再次接收 intent。Windows 支持[协议激活](https://learn.microsoft.com/en-us/windows/apps/develop/launch/handle-uri-activation)，也支持以单个程序参数传入 URL。已经运行的实例会收到[重定向的激活](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/applifecycle/applifecycle-single-instance)。未打包的应用仍需要安装程序来注册协议。现有的宿主代码归用户所有，升级时请从新项目中合并相关的处理函数。
- 串联 `.page(parent_path, parent()).page(path, detail())`，可以让冷启动打开的页面在每一级都有返回的去处。路径中已经打开的部分，会保留原来的视图和输入内容。再次打开当前可见的路径，不会产生重复页面。普通导航使用 `nav.push(entry()).path("/diary/42")`，并共用同一个解析函数。没有注册路径的页面不会改动 URL。
- 每个文档只在一个公开的分组上使用 `.browser_history(...)`，并写在标签页和链接的声明之后。它同时适用于 Web 开发 VM 和发布后的网站。原生平台保持平常的返回行为。如果现有的 Web 应用使用 `web::bind_history`，两个 API 只能选一个。
- `BrowserHistory::SingleEntry` 让整个分组只占用浏览器当前的一条历史记录。即使在详情界面，浏览器的返回也可能离开应用；应用内的返回则沿着自己的栈进行。`BrowserHistory::Details` 用 [pushState](https://developer.mozilla.org/en-US/docs/Web/API/History/pushState) 记录新的详情界面。切换标签页使用 [replaceState](https://developer.mozilla.org/en-US/docs/Web/API/History/replaceState)，所以较早的浏览器记录仍可能打开另一个标签页。通过 [popstate](https://developer.mozilla.org/en-US/docs/Web/API/Window/popstate_event) 恢复时，不会新建记录。
- `BrowserAddress::Fragment` 适用于静态托管，放在子目录中也可以。在计数器演示中试试 `/?history=single#/diary/42`。使用 `BrowserAddress::Path` 时，服务器要对公开的路由返回 `index.html`，同时在原路径提供资源。路由模板在 Cargo.toml 的 `[package.metadata.rnkit.web]` 下设置了 `base_path = "/"`，它会在生成的 HTML 中写入唯一的 `<base>`，让嵌套的链接加载同一份 Wasm 和图片。如果静态部署在 `/notes/`，请使用片段地址，并设置 `base_path = "/notes/"`。这项设置只用来定位资源，不会给路由名称加前缀。本地 CLI 预览支持不带扩展名的文档路径，可以试试 `/diary/42?history=details&address=path`。重新加载会重建界面，未保存的数据请另外保存。

### 独立窗口

在输入回调中使用 `open_window(screen)`。每个窗口有独立的模型存储、导航、输入和清理过程。要共享某个对象，请明确地把它传给目标界面。只有当调用方之后需要聚焦或关闭新窗口时，才需要保存弱句柄。

%%code 8%%

- 更短的 `.on_press(|| open_window(notes()))` 会执行操作并丢弃结果。如果要处理请求失败，请使用 `.send()`。在外部回调中，先在构建时取得 `navigation()`，再在 UI 线程上调用 `nav.open_window(notes()).send()`。已销毁、已隐藏或正在转场的来源会收到 `WindowError::Inactive`。回收的单元格还会检查所属界面的生命周期。
- `WindowHandle::is_open()` 跟随宿主的原生关闭通知。`focus()` 和 `close()` 返回宿主是否接受了请求。已关闭的句柄不能用于另一个窗口。传入的大小是逻辑单位，只是建议值，窗口管理器可以调整。
- 对于[桌面窗口](../start/settings.md#desktop-launch-size)，可以串联 `.min_size(w, h)`、`.max_size(w, h)` 或 `.resizable(false)`。每个窗口都有自己的设置。尺寸为零或互相矛盾时，返回 `InvalidOptions`。在浏览器中可以请求初始大小，但不能限制用户调整窗口。对浏览器弹出窗口，或只支持设置大小的 Windows 宿主，传入这类限制会返回 `Unsupported`。
- 独立的 AppKit 应用和新的 WinUI 项目支持独立窗口。初始窗口可以先关闭。升级 Windows 宿主时，要同时更新 `Program.cs` 和 `entry.rs`。自定义宿主可以在挂载之前用 `Runtime::set_window_opener` 安装工厂函数，由它持有 `WindowLease`，直到收到原生关闭通知。
- 浏览器宿主在输入事件中使用 [window.open](https://developer.mozilla.org/en-US/docs/Web/API/Window/open)。弹出窗口被拦截时，返回 `Denied`。子窗口共享原来的模块，并随它一起结束。只有主文档可以绑定浏览器历史记录。需要另一个独立的应用会话时，请在单独的文档中打开公开链接。
- 生成的单 scene UIKit 宿主和单 activity Android 宿主返回 `Unsupported`，由应用决定如何提供替代方式。参见[多窗口测试项目和平台测试](../../scripts/multiwindow/README.md)。
