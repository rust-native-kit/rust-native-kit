<!-- english: c92bd4926c8a -->
# 图片

来自应用包和网络的图片。

在应用 Cargo.toml 的 `[package.metadata.rnkit.app]` 下声明公开资源，路径相对于应用根目录。

%%code 1%%

%%code 2%%

两处的拼写、大小写和正斜杠必须完全一致。路径要放在 `assets/` 下。构建会拒绝隐藏的路径、符号链接、重复的输出和超过 16 MiB 的文件，并检查 PNG、JPEG、GIF 和 WebP 的文件签名。能否解码取决于宿主，想在各平台通用，请优先使用静态的 PNG 或 JPEG。签名检查通过，也不代表图片一定有效。资源缺失或无法读取时，运行时会让预留的区域空着。

RNKit 把列出的文件以可移植的名称复制到 `rnkit-images/`。图片在显示时才解码，解码结果会缓存共享，直到被淘汰、内存紧张或你主动清空缓存。原生应用使用打包的资源，不需要网络权限。Web 构建把图片与 Wasm 分开存放，所以要从同一个源提供整个站点，包括 `rnkit-images/`。资源名称由路径得出。如果同一路径下的文件内容换了，请让缓存重新验证，或者使用带版本的文件名。浏览器第一次访问图片时，必须能连上网站。

检查发布包，以及在多个宿主上测试同一个界面的方法，见[离线图片检查](../../scripts/pictures/README.md)。

## 包内的图片

库可以自带图片，依赖它的每个应用都会自动打包这些图片，不需要复制文件。请在库的 Cargo.toml 中列出，不要放在 `app` 下面：

%%code 3%%

在库的代码中，用 `asset!` 引用它们。它指向这个库自己的 `assets/` 文件夹，所以不会与应用或其他库中的同名路径冲突。

%%code 4%%

构建会跟随应用的普通依赖，包括来自 crates.io 的包，并做与应用图片相同的检查。发布的文件里要包含 `assets/`。Cargo 默认会包含它，除非包的 `include` 或 `exclude` 设置把它排除了。在应用自己的代码中，继续使用 `image("assets/...")`。

## 网络图片

%%code 5%%

图片默认预留 48 × 48 的区域。正方形用 `.size(40)` 设置。`Cover` 居中并裁剪内容，`Contain` 显示整张图片。用 `image(move || url.get())` 传入响应式字符串，可以更新现有控件。图片不可用时，区域留空。有意义的内容请提供无障碍标签。

## 图片加载中和加载失败

`.on_load` 会告诉你图片已经加载完成（`true`），还是无法加载（`false`）：没有网络、文件不存在，或者文件不是图片。在此期间可以显示任何内容。

%%code 6%%

每个来源只通知处理函数一次，之前加载过的图片和应用包里的图片也一样。如果来源是响应式的，更换来源时记得重置你自己的状态。

- 在 Android 上，应用需要使用网络的权限：在 Cargo.toml 的 `[package.metadata.rnkit.permissions]` 下写 `internet = true`，见[权限](permissions.md)。带 Android 宿主的新应用已经有这一行。没有它，所有网络图片都会失败，日志会指出缺少的那一行。
- 公开的静态图片请提供完整的 HTTPS URL。如果宿主策略允许，开发时也可以使用 `127.0.0.1` 和 `localhost` 上的 HTTP。浏览器支持 blob URL，跨源获取需要 CORS 许可。这个 API 不支持自定义请求头。内容会变化时，请使用带版本的 URL。
- [Rust 图片池](../../crates/rnkit-image/src/pool.rs)在每个 UI 线程上，按 URL、目标像素尺寸和适配方式共享正在进行的下载和解码。不再有控件使用某张图片时，就取消它的请求。迟到的结果不会写进已经回收的单元格。原生列表可能为预取的行或刚刚可见的行保留绑定。
- 默认的解码缓存在每个 UI 线程上最多保存 32 MiB 和 256 个条目。HTTP 图片按响应中的 `max-age` 缓存，最长五分钟，并排除 `private`、`no-cache` 和 `no-store`。正在使用的控件、临时的解码缓冲区和 HTTP 缓存会另外占用内存。Apple 和 Android 配置了 64 MiB 的 HTTP 磁盘缓存，Windows 和浏览器使用系统的 HTTP 缓存。能否跨启动复用，取决于服务器的响应头和宿主策略。
- Apple 使用 ImageIO 缩略图，Android 使用 ImageDecoder 或降采样的 BitmapFactory，WinUI 使用 Windows Imaging Component。浏览器把异步的 ImageBitmap 绘制到设备尺寸的画布上，然后释放位图，期间可能会临时以完整分辨率解码原图。原图很大时，请提供缩略图尺寸的资源。
- 自定义 Android 宿主需要加入 [RnkitImages.kt](../../platforms/android/rnkit-android/kotlin/dev/rnkit/RnkitImages.kt)、`android.permission.INTERNET` 和 `com.squareup.okhttp3:okhttp:4.12.0`。自定义 WinUI 宿主需要加入 [RnkitImage.cs](../../platforms/windows/rnkit-windows/RnkitImage.cs)，并在挂载之前于调度器上调用 `RnkitImage.Install(module, window)`；使用列表时，还要调用 `RnkitList.Install(module)`。在这两个系统上，示例使用由 Rust 创建控件的方式。

在 UI 线程上用 `rust_native::image_cache()` 管理复用。`stats()` 报告解码后的字节数、预算、条目数和等待中的请求。`set_budget(bytes)` 会立即按需要淘汰最久未使用的缩略图，设为零即关闭复用。`clear()` 保留预算。清空之前开始的请求仍可以更新已挂载的视图，但不会重新填入已清空的缓存。

第一次请求时，会接入 [iOS 内存警告](https://developer.apple.com/documentation/uikit/uiapplication/didreceivememorywarningnotification)、[macOS 内存压力事件](https://developer.apple.com/documentation/dispatch/dispatchsource/makememorypressuresource%28eventmask%3Aqueue%3A%29)或 [Android 内存回调](https://developer.android.com/reference/android/content/ComponentCallbacks2)。当 macOS 出现警告或严重级别的内存压力、iOS 发出警告，或 Android 应用隐藏界面时，会释放可复用的图片。正在显示的视图保留自己的图片。Windows 和浏览器提供同样的手动缓存控制。

用 `cargo test --locked -p rnkit-image` 运行[图片池和帧的测试](../../crates/rnkit-image/tests/pipeline.rs)。要运行 [100,000 行的示例](../../examples/counter/src/lib.rs)，先在提供应用回环地址的主机上启动 `python3 examples/counter/photos.py`。它在端口 18637 上提供 16 张生成的 PNG，并故意延迟第一张。每两个相邻的行共用一个 URL。Swap 只更换第一张图片，Mid、End 和 Back 用来检查回收。

| 宿主 | 测试图片服务启动后的运行方法 |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_history` |
| iOS 模拟器 | 用 Xcode 参数 `-photos` 启动 Counter。 |
| Android 调试版 | 先运行 `adb -s emulator-5554 reverse tcp:18637 tcp:18637`，再运行 `python3 examples/counter/hosts/android/check.py emulator-5554 --photos`。要手动操作，用 `--es screen photos` 启动 CounterActivity。测试后，用 `adb -s emulator-5554 reverse --remove tcp:18637` 移除映射。只有调试示例允许对 127.0.0.1 使用 HTTP。 |
| Windows | 在交互式桌面会话中用 `--photos --check` 运行 WinUI 示例。 |
| Web | [浏览器构建](../counter.md#browser)之后，打开[照片界面](http://127.0.0.1:4173/#photos)。Chromium 测试会启动单独的 HTTP 测试服务，在 50,000 个不同的 URL 上检查解码、共享请求、取消和行复用。 |

想把同一个列表的打开、滚动和关闭与直接编写的平台代码比较，参见[照片列表性能探测](../../examples/counter/bench/README.md)。
