<!-- english: c718dc529e2c -->
# 与 AI 助手协作

让 Claude Code、Cursor 或其他助手帮你写应用，自己看运行效果，自己检查结果。

新建的应用开箱即用。已有的应用，在它的文件夹中运行：

%%code 1%%

它会添加一份指南和一个连接，并保留你在这些文件中写过的内容。

| 文件 | 用途 |
| --- | --- |
| `AGENTS.md` | 指南：如何编写界面、常见错误，以及如何检查工作 |
| `CLAUDE.md` | 让 Claude Code 去看这份指南 |
| `.mcp.json` | 把 Claude Code 连接到运行中的应用 |
| `.cursor/mcp.json` | 把 Cursor 连接到运行中的应用 |

## 试一试

1. 运行 `rnkit dev web` 或其他平台，并让它一直开着。
2. 在应用的文件夹中启动助手。它可能会询问是否使用 `rnkit` 工具。
3. 提一个看得见结果的要求：“把首页的按钮改成绿色，然后给我看看界面。”

助手修改代码，打开着的应用重新加载，助手再查看结果。

## 让助手编写网络功能

生成的项目说明里介绍了五个可选的[网络包](../guide/networking.md)。交给编程助手的任务，要把服务器的约定和需要验证的内容说清楚。

> 使用现有的标题接口。把请求放在 `src/api.rs` 中，把缓存放进两个书籍界面共用的模型。键里要包含账号。刷新期间保持滚动容器挂载。验证两个同时发生的读取只发送一次 GET，离线重试可以成功，并且退出登录会清除数据。展示 `rnkit_network` 的结果，不要包含凭据。

写代码之前，先查一下 `rnkit api QueryCache::query --common --json`。结果中包含所需的 feature、签名、源码位置、示例和指南链接。还要检查应用启用了哪些目标平台：浏览器中的 gRPC 调用需要 gRPC-Web 端点，后台流需要有归属和取消策略。不要凭空编造端点、成功响应和平台胶水代码。

## 助手能做什么

| 工具 | 在 shell 中 | 作用 |
| --- | --- | --- |
| `rnkit_look` | `rnkit look --picture screen.jpg` | 显示界面：一张图片，以及每个视图的文字、位置、颜色、状态和代码行 |
| `rnkit_press` | `rnkit press "Save"` | 按下按钮，并说明发生了什么变化 |
| `rnkit_type` | `rnkit type "Email" "a@b.c"` | 在输入框中填入文字 |
| `rnkit_set` | `rnkit set "Volume" 40` | 调整开关、滑块或选择器 |
| `rnkit_network` | `rnkit inspect --target web network --json` | 显示调试宿主最近的 HTTP、WebSocket 和 gRPC 元数据。请选择正在运行的目标平台 |
| `rnkit_logs` | `rnkit logs` | 读取打印内容、panic 和上次重新加载的结果 |
| `rnkit_notes` | `rnkit notes` | 读取你在 DevTools 中留下的备注 |
| `rnkit_api` | `rnkit api button --common` | 查找函数的真实签名 |
| `rnkit_context` | `rnkit context` | 列出应用的平台和源文件 |

不支持 MCP 的助手可以使用 shell 命令。Windows 暂时不提供图片，助手在那里读取的是列表。

## 指给助手看

在 `rnkit dev` 的终端里按 `d` 打开 [DevTools](../devtools.md)。选中一个视图，写下“这里间距小一点”，再告诉助手：“看一下我的备注”。它会得到这个视图、对应的代码行和当前的值。

## 使用其他助手

任何 MCP 客户端都可以在应用的文件夹中启动 `rnkit mcp`，通过标准输入输出通信。

%%code 2%%

同时运行多个应用时，在参数中加上 `"--target", "web"`。如果聊天助手不能调用工具，可以粘贴 [llms.txt](https://rnkit.dev/llms.txt) 或更长的 [llms-full.txt](https://rnkit.dev/llms-full.txt)。

## 隐私

这些工具只在 `rnkit dev` 运行期间、并且只在你的电脑上工作。助手能看到应用的文字和图片，所以请使用测试账号和测试数据。发布版中没有这些工具。
