<!-- english: 6c07e18700e8 -->
# 崩溃报告

了解应用在用户设备上出了什么问题。在 `rust-native-kit` 的 feature 中加上 `"crash"`。

%%code 1%%

`send_report` 是你自己的 [API 函数](api-functions.md)。没有任何内容会自动离开设备，报告会一直保留到调用 `forget`。最多保留最新的 20 份。

| | Rust 中的 panic | Rust 之外的崩溃 | 应用没有响应 |
| --- | --- | --- | --- |
| iOS、macOS | 是 | 是，来自 MetricKit | 是 |
| Android | 是 | 是，Android 11 起 | 是，Android 11 起 |
| Windows | 是 | 否 | 否 |
| Web | 是 | 脚本错误 | 否 |

- `kind` 是 `Panic`、`Native`、`Hang` 或 `Script`。没有导致应用退出的 panic，例如任务失败，也会报告。
- 系统要到之后某次启动时才会报告原生崩溃，Apple 的报告可能还要再等一会儿。请稍后或在下次启动时再次查询 `pending`。
- 在 Android 上，导致应用退出的 panic 可能出现两次：一次来自 Rust，一次来自系统。
- panic 消息中可能带有你的应用写进去的内容。把它发到服务器之前，请检查自己的 panic 是否包含个人数据，并在商店的隐私信息中说明会收集崩溃数据。

## 读懂调用栈

发布的应用中没有函数名称。每一行给出文件和文件内的地址：

%%code 2%%

请在同一次构建的符号文件中查找地址。在 Apple 系统上使用 `atos -o App.app.dSYM/Contents/Resources/DWARF/App -arch arm64 -offset 0x1a2b3c`，在 Android 上使用 `llvm-symbolizer --obj=<unstripped library> 0x1a2b3c`。
