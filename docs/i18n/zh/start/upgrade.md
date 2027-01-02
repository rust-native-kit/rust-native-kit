<!-- english: 241de859a852 -->
# 升级到 0.4

Rust Native Kit 0.4 可以让应用的原生项目保持最新，并明确了 API 中哪些部分[保持兼容](./stability)。0.3 版增加了可选的[网络客户端和查询](../guide/networking)，以及检查协议 3。应用、CLI、DevTools 和共享的 UI crate 必须使用同一系列的版本。已有的 0.3 项目可以继续使用锁定的工具，等你准备好重新构建时再升级。界面格式仍是 7。

## 升级使用 crates.io 的应用

先把当前的 manifest 和锁文件提交到版本控制。更换 CLI 之前，停止这个应用的所有 `rnkit dev` 会话。然后在应用的工作区 manifest 所在的文件夹中运行：

%%code 1%%

`rnkit upgrade` 会升级应用。如果应用通过路径引用了同一个 Git 仓库里的 crate，这些 crate 和它们所属的工作区也会一起升级。`"0.3"` 这样的版本要求会变成 `"0.4"`，`">=0.3, <0.5"` 这样的范围保持不变。`rnkit upgrade --check` 只列出文件，不写入任何内容。

这条命令总是升级到最新版本。要准确复现 0.4.0，请用 `cargo install rnkit --version '=0.4.0' --locked` 安装对应的 CLI。然后在已有的 `[workspace.dependencies]` 表中，修改应用用到的下列各包的版本，并保留 `canvas` 之类的 feature。

%%code 2%%

手动修改之后，运行 `cargo update --workspace`，并检查两个 Cargo 文件的变化。如果共享的 [UI 包](../guide/parts)要求 `"0.2"` 或 `"0.3"`，它也需要有兼容 0.4 的版本。运行 `cargo tree -d` 可以发现同一个 Rust UI 类型是否存在两个版本。确认 `rnkit context --json` 中的 `lock.status` 等于 `matching`，并构建你要发布的每个目标平台。最后重新启动 `rnkit dev`。

用 `scripts/install.sh` 构建的 CLI 也能升级这样的应用。如果 CLI 比发布版本旧，它会被 crates.io 上的版本取代。

## 原生项目

`hosts` 中的文件属于你的应用。`rnkit upgrade` 会合并工具包在这些文件创建之后所做的改动，同时保留你的修改。提交之前，请像检查其他合并一样检查结果。如果你和工具包改了相同的行，文件保持原样，命令会打印它还缺少什么。你写在相同代码旁边的注释会保留，不算冲突。

`rnkit upgrade --check` 和 `rnkit doctor` 会列出落后的文件，不写入任何内容。用旧版 CLI 升级到 0.4 时，不会执行这一步，所以请再运行一次 `rnkit upgrade`。

## 使用本地路径的应用

这类应用的版本由源码目录决定。升级时，请更新源码或路径，并重新构建其中的 CLI。如果应用是在 0.1.7 之前生成的，升级时请检查[原生宿主的改动](../guide/layout#window-and-page-bounds)，它们涉及旋转和全屏延伸的内容。

## 从 0.3 迁移

| 编译器消息 | 需要修改的内容 |
| --- | --- |
| `non-exhaustive patterns: _ not covered` | 添加 `_` 分支，用来处理以后版本的值。可能遇到它的类型有 `Permission`、`PermissionStatus`、`Connection`、`Haptic`、`Curve`、`ImageFit`、`SheetHeight`、`DrawerMode`、`SocketState`、`ListError`、`NavigationError`、`ComputeError`、`PointerKind`、`GestureSignal` 和 `VisitKind`。 |
| `cannot create non-exhaustive struct` | 只比较你需要的字段，不要比较整个 `GestureEvent`、`ScrollMetrics`、`CrashReport`、`TransferProgress`、`ImageCacheStats`、`NetworkEvent` 或 `NetworkPage`。 |
| 自定义宿主中 `FieldCommand`、`Edit`、`SheetOptions` 或 `Font` 的 `match` 或结构体字面量 | 添加 `FieldCommand::Tell` 和 `Select`、`Edit::Selected`、`SheetOptions::max_width`，以及 `Font::underline` 和 `strikethrough`。 |
| 自定义渲染器中出现 `expected Kind::SecretField` | 像 `Kind::TextField` 一样绘制它，并隐藏文字。它的创建操作码是 37，`Command::Around` 是 38。 |

原生宿主必须和界面一起构建、一起发布。0.3 的宿主读不懂新命令。

## 从 0.2 迁移

网络功能需要主动启用。选择你需要的 Cargo feature，把原生客户端放在 `src/api.rs` 中，把共享的数据缓存移到 `#[model]` 里。已有的应用可以保留自己的传输层。重新构建原生宿主来注册新的 API 函数，用 `rnkit ai` 更新本地的助手指南，并重启 `rnkit dev`。直接使用检查协议的工具需要处理 `network.since` 和新的 `network` 响应。

0.3 之前生成的应用如果在 Rust 源码中提到 `rnkit_vm_guest`，可能需要下面的 lint 设置。如果已经有 `[lints.rust]` 表，请合并进去。

%%code 3%%

## 界面代码

从 0.1 迁移时，还要检查 0.2 引入的以下改动。

| 现有代码或现象 | 需要修改的内容 |
| --- | --- |
| `keyed(key, build)` | 改用 [`switch_view(key, build)`](../guide/layout#conditional-content)。旧名称仍然可用，但会有弃用警告。添加 [`.transition(...)`](../guide/animation#timing-and-view-replacement) 可以为替换加上动画。 |
| 滑动时内容的两侧被裁掉 | 让转场占满整页，并把内边距加在每一页的内容上。 |
| 只为了让输入框失去焦点而写的背景点击处理 | 在标准的 RNKit 表面上可以删除。请在页面和面板中检查[焦点转移和键盘布局](../guide/text-input#the-keyboard-on-a-phone)。 |
| 页脚应该留在键盘后面 | 在最外层的 stack 上设置 `.keyboard_overlay(|| true)`。如果根视图在受支持的移动宿主上要缩到键盘上方，就不要设置。 |
| 可滚动的面板需要在列表上方显示拖动条 | 选择一个[指定大小的面板](../guide/dialogs#choose-the-mobile-sheet-size-and-surface)，并调用 `.floating_grabber(tint)`。原来的 `.grabber(bool)` 仍然可用。 |

自定义渲染器要把 `SheetOptions::grabber` 改为 `Option<SheetGrabber>`，取值为 `Hidden`、`System` 或 `Floating { tint }`。匹配曲线时要处理 `Curve::Bezier`。新增的布局和装饰字段，在合适的地方可以用 `..Default::default()` 填充。有些工作要等所有同级视图都就绪，请推迟到 `Renderer::finish_updates`。最后，在编译的界面和重新加载的界面上都运行一遍[中断检查](../transition-testing)。

## 商店版本和 OTA

只要某个应用还在分发，就要保留它的旧源码版本、CLI、锁文件和商店构建记录。使用格式 6 的商店版本不能应用格式 7 的更新。要修复这样的版本，请用原来的工具打包修复内容，并对照原来的记录检查。

对于 0.3.0，请重新构建原生应用，记录新的商店构建并发布。向相应的安装分发 OTA 包之前，先[对照该记录检查](../ota#check-a-store-build)。
