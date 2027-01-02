<!-- english: 775bf9117d23 -->
# 命令行

| 命令 | 作用 |
| --- | --- |
| `rnkit init my-app` | 创建应用 |
| `rnkit doctor` | 显示各平台需要的工具，并可以帮你安装 |
| `rnkit devices` | 列出手机和模拟器 |
| `rnkit dev ios` | 运行应用，并在保存时重新加载。见[按键说明](../start/run.md#keys-while-rnkit-dev-runs) |
| `rnkit run ios` | 运行一次应用 |
| `rnkit build ios` | 构建发布版 |
| `rnkit build ios --ios-device --signed` | 为商店构建并签名。见[发布应用](../start/release-app.md) |
| `rnkit doctor ios --release` | 检查商店的要求 |
| `rnkit dev ios --env dev` | 使用某个[环境](../start/settings.md#environments)，适用于所有命令 |
| `rnkit test` | 运行测试 |
| `rnkit devtools` | 为运行中的应用打开 [DevTools](../devtools.md) |
| `rnkit look` | 列出运行中的应用显示的内容。`--picture screen.jpg` 保存图片 |
| `rnkit press "Save"` | 按下运行中应用的按钮，并说明发生了什么变化 |
| `rnkit logs` | 显示运行中的应用打印的内容 |
| `rnkit ai` | 让应用支持 [AI 助手](../start/ai.md) |
| `rnkit target add web` | 给应用添加平台 |
| `rnkit upgrade` | 一起更新 CLI、应用、同一仓库中的 crate 和原生项目。用 `--check` 查看哪些内容落后。见[升级到 0.4](../start/upgrade)。 |
| `rnkit clean` | 显示构建产物占用的空间，确认后删除 |

在任意命令后加上 `--help`，可以查看它的选项。

## 供编辑器、脚本和 CI 使用

可以在编辑器、脚本或 CI 中搜索 API、读取项目信息。

%%code 1%%

用 `rnkit api --summary` 可以查看原生 API 的绑定情况。针对单个目标平台时，报告会列出缺少 Rust 路径的主要原因。JSON 中有 `byKind`、附带示例源码行的 `unboundReasons`，还有单独统计的 `calls`。调用包括方法、构造函数、函数、setter、按索引或名称的访问、运算符和下标；类型、普通属性、字段和继承规则则在 `rows` 中。例如，final 类虽然不能派生子类，仍可能有公开的构造函数。有映射只说明存在 Rust 路径。想确认在某个系统上真的能用，还得构建出来实际调用。另外，Swift 与 Apple 头文件、Web 成员与它们的重载之间都有重叠，所以各部分的总数不要相加。

通用 API 的索引来自公开的 Rust 接口。结果中可能包含 Rust 签名、条件编译设置、匹配的示例，以及所选宿主创建控件的代码行。名称有重载时，请核对所属类型和声明。示例链接只是按拼写匹配到的，并没有核对调用者的类型。

查询原生 API 时，读取的是仓库中某个目标平台的表。如果构建 CLI 的源码目录已经移走，请用 `--kit-path` 指向一份可信的工具包源码。加上 `--simulator`，会计入 iOS 模拟器上的 Swift 差异。结果分三种：mapped 表示已有绑定；review 表示有候选，但要核对重载；unbound 表示没有绑定，并附上生成器给出的原因。运行时能否使用，还取决于设备、系统和启用的 feature，所以 JSON 中单独列出这个状态。用 `--limit` 和返回的 `next` 偏移可以分页查看搜索结果。

选中 RNKit 应用时，请检查 `rnkit api --json` 和 `rnkit context --json` 中的 `lock.status`。锁定的版本不同或无法确定时，终端也会显示警告。CLI 展示的是它自己那个版本的通用 API。如果都是本地源码，版本号相同也不代表内容相同。

第一页搜索没有结果时，最多会返回三个带源码位置的拼写建议。试试 `rnkit api Button.on_perss`，再查询 `Button::on_press`。有建议时，匹配数仍然是零。原生 API 的拼写建议按前缀筛选，并且只列出有绑定的候选。

## 查找网络调用

%%code 2%%

网络相关的结果包含 `features`、`guide` 的链接，以及签名和条件。常用入口还带有 `usage` 表达式。使用可选的 API 之前，请检查当前应用的 Cargo manifest。[网络检查](../devtools.md#network)读取调试宿主的元数据，不需要性能分析会话。

## 从编辑器或 CI 查询项目

%%code 3%%

- `context` 列出已配置的目标平台、所选宿主的路径，以及 Cargo.lock 中 `rust-native-kit` 的版本。有多个版本时，会一起报告。扫描只读取应用元数据和文件名，跳过符号链接和构建产物，最多列出 128 个文件，从不编译代码。使用结果之前，请检查 `truncated` 和锁文件信息中的 `source`。
- `doctor` 验证项目设置，并报告各目标平台的工具。`checks` 中的每一项都有 `name`、`suggestion` 和 `required`。如果某个平台要在别的操作系统上构建，`buildsHere` 为 false。只要你没有选择它，就不算失败。加上 `--tools`，缺少工具时会失败；加上 `--install`，不询问就直接安装。真机 SDK 使用 `--target ios --ios-device`。工具都在，也不代表编译器兼容、签名就绪。
- 类型检查失败时，`check --json` 最多报告 32 个编译器代码、相对源码位置和说明链接。普通命令则显示编译器的完整诊断。
- `build --json` 报告目标平台、Rust 三元组、阶段、耗时和产物的相对路径。`check --release` 和 `build --release` 都会拒绝启用的 RNKit 开发依赖，间接依赖也包括在内。写入同一平台宿主的构建会依次执行。
- `test --json` 报告标准 Rust 测试框架的计数，并单独报告宿主构建的结果。自定义测试框架的计数可能没有。如果过滤条件没有匹配到任何标准测试，会以 `NO_MATCHING_TESTS` 失败。

这些 JSON 命令只向 stdout 输出一个结果。请检查进程的退出状态。构建工具可能把进度或诊断信息写到 stderr。
