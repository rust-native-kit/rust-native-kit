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

用 `rnkit api --summary` 检查原生目录。针对单个目标平台的报告会列出缺少 Rust 路径的主要原因。JSON 包含 `byKind`，带有示例源码行的 `unboundReasons`，以及单独的 `calls` 计数，后者涵盖方法、构造函数、函数、setter、按索引或名称的访问、运算符和下标。类型、普通属性、字段和继承规则仍在 `rows` 中。例如，final 类虽然不能派生子类，仍可能有公开的构造函数。映射只表示有一条 Rust 路径。要确认它在所选系统上可用，请构建目标平台并实际调用。各层之间有重叠，尤其是 Swift 和 Apple 头文件，以及 Web 成员和它们的重载，所以总数要分开看。

CLI 的通用索引来自公开的 Rust 接口。结果中可能包含 Rust 签名、条件编译设置、匹配的示例，以及所选宿主创建控件的代码行。名称有重载时，请核对所属类型和声明。示例链接只表示示例中出现了这个拼写，不解析接收者的类型。

原生查询读取仓库中一个目标平台的表。如果构建 CLI 时使用的源码目录已经移动，请用 `--kit-path` 指向一份可信的工具包源码。`--simulator` 会应用 iOS Swift 的差异。mapped 表示声明在表中有绑定，review 表示有一个需要检查重载的候选，unbound 附有生成器给出的原因。运行时是否可用，仍取决于设备、系统和启用的 feature，JSON 结果单独保存这个状态。用 `--limit` 和返回的 `next` 偏移可以分页查看搜索结果。

选中 RNKit 应用时，请检查 `rnkit api --json` 和 `rnkit context --json` 中的 `lock.status`。锁定的版本不同或无法确定时，终端也会显示警告。CLI 描述的是它自己那个版本的通用 API。即使版本字符串相同，也无法区分不同的本地源码。

第一页搜索没有结果时，最多会返回三个带源码位置的拼写建议。试试 `rnkit api Button.on_perss`，再查询 `Button::on_press`。给出建议时，匹配数仍为零。原生 API 的拼写提示使用筛选过的前缀，并且只包含已映射的候选。

## 查找网络调用

%%code 2%%

网络相关的结果包含 `features`、`guide` 的链接，以及签名和条件。常用入口还带有 `usage` 表达式。使用可选的 API 之前，请检查当前应用的 Cargo manifest。[网络检查](../devtools.md#network)读取调试宿主的元数据，不需要性能分析会话。

## 从编辑器或 CI 查询项目

%%code 3%%

- `context` 列出已配置的目标平台、所选宿主的路径，以及 Cargo.lock 中 `rust-native-kit` 的版本。有多个版本时，会一起报告。扫描只读取应用元数据和文件名，跳过符号链接和构建产物，最多列出 128 个文件，从不编译代码。使用结果之前，请检查 `truncated` 和锁文件信息中的 `source`。
- `doctor` 验证项目设置，并报告各目标平台的工具。`checks` 中的每一项都有 `name`、`suggestion` 和 `required`。如果平台需要其他操作系统，`buildsHere` 为 false。除非你选择了这个平台，否则它不会让报告失败。加上 `--tools`，缺少工具时会失败；加上 `--install`，不询问就直接安装。真机 SDK 使用 `--target ios --ios-device`。仅有工具存在，并不能说明编译器兼容或签名已经就绪。
- 类型检查失败时，`check --json` 最多报告 32 个编译器代码、相对源码位置和说明链接。普通命令则显示编译器的完整诊断。
- `build --json` 报告目标平台、Rust 三元组、阶段、耗时和产物的相对路径。`check --release` 和 `build --release` 都会拒绝启用的 RNKit 开发依赖，间接依赖也包括在内。写入同一平台宿主的构建会依次执行。
- `test --json` 报告标准 Rust 测试框架的计数，并单独报告宿主构建的结果。自定义测试框架的计数可能没有。如果过滤条件没有匹配到任何标准测试，会以 `NO_MATCHING_TESTS` 失败。

这些 JSON 命令只向 stdout 输出一个结果。请检查进程的退出状态。构建工具可能把进度或诊断信息写到 stderr。
