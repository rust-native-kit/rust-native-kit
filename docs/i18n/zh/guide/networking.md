<!-- english: 8094855fa242 -->
# 网络

启用应用需要的客户端，把请求写在 `src/api.rs` 中，用 `#[model]` 共享数据，再从界面读取结果。在调试宿主中，HTTP、WebSocket 和 gRPC 会把活动报告给 [DevTools](../devtools.md)。

| 需求 | Cargo feature | 包 | 从哪里开始 |
| --- | --- | --- | --- |
| JSON、二进制数据、上传或下载 | `http` | [rnkit-http](https://crates.io/crates/rnkit-http) | `ApiClient::new` |
| 在多个界面间复用读取结果，或加载分页 | `query` | [rnkit-query](https://crates.io/crates/rnkit-query) | `QueryCache::new` 或 `pager` |
| 在双向套接字上收发文本、二进制或 JSON 帧 | `websocket` | [rnkit-websocket](https://crates.io/crates/rnkit-websocket) | `Socket::new` |
| 已有的 protobuf 服务 | `grpc` | [rnkit-grpc](https://crates.io/crates/rnkit-grpc) | `GrpcClient::new` |
| 在 Rust 中读取有限的诊断信息 | `network` | [rnkit-network](https://crates.io/crates/rnkit-network) | `rust_native::network_events` |

只用一次的界面可以直接使用 [resource](./state.md)，不需要缓存。核心库可以直接依赖单个 crate，导入 `rnkit_http::ApiClient` 或 `rnkit_grpc::GrpcClient`。在 RNKit 应用中，客户端的名称来自 `rust_native::prelude::*`。

## 启用 feature

保留 `rnkit init` 写入的版本和已有的 feature。前两个示例只需修改工作区根目录中已有的条目，应用中的 `rust-native-kit.workspace = true` 保持不变。

%%code 1%%

运行一次 `cargo check` 来更新锁文件。检查时使用 `rnkit check --target macos --locked --json`，或换成其他已启用的目标平台。添加依赖、更改 feature 或修改原生函数，都需要重新构建宿主。对于已经发布的应用，先把这些改动放进新的二进制版本，再用 [OTA 更新](../ota.md)更新它的界面。替换界面可能丢弃临时的查询，需要长期保留的数据请放在宿主中。

### 宿主和界面

- 客户端、凭据、生成的客户端代码和原生服务句柄放在宿主中。`#[api]` 加在普通函数上，返回自有的数据和可序列化的小型错误。serde 和回调见 [API 指南](./api-functions.md)。
- 仅供宿主使用的导入、静态变量和辅助函数，用 `#[cfg(not(rnkit_vm_guest))]` 限定。标记函数的函数体由宏处理，但参数和返回类型必须在两侧都存在。浏览器构建同样会编译成 WebAssembly。
- 在 `task`、`resource`、`query`、操作或服务中调用原生异步方法，RNKit 宿主会在那里进入 Tokio 运行时。独立的 Rust 客户端需要启用了 I/O 和时间的 Tokio 运行时。浏览器客户端在浏览器事件循环上运行。
- 生产环境请使用 HTTPS 和 WSS。在 iOS 模拟器或标准 Android 模拟器中，`rust_native::dev::local_server(8080)` 和 `rust_native::dev::local_socket(8080)` 会找到开发电脑。真机请使用可以访问到的端点。还要检查 [Android 的网络权限](./permissions.md)、本地传输策略，以及浏览器的 [CORS 规则](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS)。

## HTTP

在 `src/api.rs` 中，为每个源定义一个客户端。示例期望收到 `"North"` 这样的 JSON 字符串。请把源和路由换成你自己的服务。

%%code 2%%

`ApiClient::from_url` 接受运行时的字符串。相对路径始终位于基础路径之下，以单个斜杠开头的也一样。参数用 `.query("q", term)` 编码。客户端会拒绝指向其他源的绝对路径、URL 中的凭据、片段，以及解析后超出前缀的路径。服务器提供的标识符不要直接拼成原始路径。

| 调用 | 行为 |
| --- | --- |
| `get`、`head`、`post`、`put`、`patch`、`delete` | 创建一个请求构建器，它借用客户端 |
| `header`、`bearer`、`auth` | 设置请求头、bearer 令牌或可刷新的会话 |
| `body(value)` | 序列化一个 JSON 正文。字符串会变成带引号的 JSON 字符串 |
| `upload(bytes)` | 原样发送字节。请设置端点要求的内容类型 |
| `json::<T>().await` | 要求请求成功并反序列化 JSON，数据无效时返回 `ApiError::Decode` |
| `bytes().await` | 返回 `Vec<u8>` |
| `send().await` | 接受成功响应，包括空的 204，并丢弃收到的正文 |
| `response().await` | 在宿主中读取成功响应的状态、响应头和字节。返回之前请转换成 DTO |

默认设置：每次尝试最长 30 秒，原生连接最长 10 秒，单个响应最大 16 MiB，不重试。`retry(n)` 允许 GET 和 HEAD 在遇到传输错误、超时或 HTTP 502–504 时，最多再尝试五次。即使超时，写入也可能已经在服务器上生效，重新提交之前请先与服务器核对。原生请求不跟随重定向。浏览器请求遵循平台的 [Fetch 行为](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API)，连接的超时和能读取哪些响应头由浏览器决定。

`ApiError::Status(code)` 该怎么处理，由产品需求决定。超时、离线、解码失败和 `ResponseTooLarge` 要分别处理。这个枚举以后可能增加新的值。给用户看的本地化文字，放在界面里处理。即使传输成功，仍可能出现解码错误。

### 刷新会话

为每个登录账号创建一个 `BearerSession::new(&token, refresh)`。`refresh` 是返回 `Result<String, ApiError>` 的异步工厂函数。刷新时，使用独立的客户端，或使用不带这个会话的请求。在宿主中调用 `BOOKS.get("me").auth(&session).json::<Profile>().await`。GET 或 HEAD 收到 401 时，可以刷新一次并重放一次。使用同一令牌的并发读取共享一次成功的刷新。写入绝不会自动重放。退出登录时，调用 `session.clear()` 并丢弃账号数据。会话清除之后，迟到的刷新结果不会让它恢复。令牌不要出现在界面状态、URL、诊断标签和日志中。

### 传输文件

对于可信的签名存储 URL，创建单独的 `ApiClient::signed_urls()`。这个客户端接受绝对的 HTTP(S) URL，并拒绝 `bearer` 和 `auth`。只提供签名方要求的请求头。

%%code 3%%

这个小文件示例让字节经过界面边界。对于私有的签名 URL 或较大的传输，请改为传递文件 ID，在宿主中取得 URL 和字节。客户端会把正文缓冲在内存中。进度包含方向、字节数、可能为空的总数和尝试次数。请处理总数未知的情况，并在下一次尝试时重置进度显示。浏览器的上传进度表示数据已交给缓冲区，是否成功要等响应确认。

## 查询

下面的模型使用前面的两个 HTTP 函数。添加 `mod api;`，并在需要的地方导入模型。界面中的响应式键要尽量小。

%%code 4%%

界面用 `let title = model::<Library>().title(selected_id);` 读取，再绑定到 `title.with(...)` 或 `title.get()`。需要处理 `AsyncState::Idle`、`Pending`、`Ready(value)` 和 `Failed(error)`。`switch_view` 只包住会变化的部分。让滚动容器和输入控件保持挂载，连接状态改变时，位置和焦点就不会丢失。

- 默认的模型句柄缓存 64 个条目，时长 30 秒。要自定义缓存，在共享的所有者中使用 `QueryCache::new(ttl)` 或 `QueryCache::bounded(ttl, capacity)`。整页大小的快照可以在 UI 内使用 `Rc`。
- 键中要包含读取所依赖的**所有**条件。一本私人的书可能需要账号、空间、书、筛选条件、日期和语言。每个键空间使用一个加载函数。单个数字 ID 只够用于这个公开的示例。
- 相同的键共享正在进行的获取，每个界面拥有自己的结果状态。最后一个等待者离开时，进行中的任务也会丢弃。失败的结果从不缓存。`fetch(key, loader)` 是一次性的写法。`peek(&key)` 读取未过期的值，不进行订阅。
- 过期只影响之后的读取。`refresh_on_focus` 在应用从非活动变为活动时检查数据是否过期，不会安排定时器。`query.reload()` 和 `cache.invalidate(&key)` 会让已挂载的读取者重新获取。`set(key, value)` 发布已经确认的值。退出登录时，清空缓存的同时，要切换当前账号或卸载它的界面。
- `optimistic` 立即显示新值。失败或取消时，只要之后没有新的操作取代它，就恢复到最后确认的值。互相依赖的写入，请在 `task_queue` 中依次执行。丢弃请求不能撤回服务器已经接受的修改。

### 游标分页

加载函数接收 `Option<Cursor>`，返回 `Result<QueryPage<Item, Cursor>, E>`。创建 `let pages = pager(api::load_page);`，在首次出现时和列表末尾调用 `pages.load_more()`。用 `pages.rows()`、`pages.status()` 和 `pages.has_more()` 读取结果。有请求在进行时，重复的调用会被忽略。某一页失败时，会保留之前的条目和游标，以便重试。到达末尾时，返回 `next: None`。如果游标重复，就停止继续加载。筛选条件或账号改变时，调用 `pages.reset()`，然后重新加载第一页。

## WebSocket

启用 `websocket`。下面的原生订阅每帧接收一个 JSON 字符串。界面提供一个回调，它归该订阅所在的界面或组件所有。

%%code 5%%

在所有者中启动一次，例如 `task(api::watch_titles(callback(move |event| latest.set(Some(event)))));`。`Callback::forward` 是原生平台的辅助函数，所有者离开或 guest 被替换时，它会丢弃流。在浏览器代码中，请在归界面所有的异步任务里用 `futures_util::StreamExt` 读取流，并在调用 `next().await` 之前固定（pin）流。纯文本或二进制数据使用 `socket.frames()`。只要流还在，套接字就保持连接。

- `connect().await` 等待第一次握手，并返回最初的错误。`start()` 立即返回句柄。克隆句柄会共享连接，启动两次则会打开两个连接。
- `states()` 依次给出当前状态和之后的变化，很快的更新可能会合并。`state()` 读取一次快照。用 `set_active(false)` 暂停，用 `set_active(true)` 恢复。`close()` 之后不能再使用。
- 重新连接需要主动启用。临时故障会在重试之前报告给订阅者。重新连接后，请重新建立应用层的订阅并同步数据。以代码 1000 正常关闭后，不会再重连。
- `send(&message)` 编码 JSON，`send_text` 和 `send_bytes` 发送帧。写入成功只表示传输层已经接受，是否送达由服务器定义的回执说明。断线时的写入会失败，重新连接后也不会重放。
- 默认设置是：握手和写入超时 10 秒，消息上限 1 MiB，队列容量 32。启动之前，可以用 `timeout`、`max_message_bytes` 或 `capacity` 修改。请处理 `QueueFull`、`Lagged(n)`、`Decode` 和 `TooLarge`。处理不过来的接收者需要重新同步。

## gRPC

启用 `grpc`，并把生成的 tonic 0.14 代码放在你的协议 crate 中。RNKit 提供传输层。服务定义、认证、元数据、压缩和流的恢复仍由应用负责。例如，宿主依赖中有 `tonic-health = "0.14"` 生成的健康检查服务时，一元请求可以这样写。

%%code 6%%

实际应用中，请使用配置好的源。重复调用时，复用同一个 `GrpcClient`，它的克隆共享原生通道。多个窗口使用同一台服务器时，在服务中初始化它。`GrpcEndpoint::new(origin)` 可以在 `connect_lazy()` 之前加上 `connect_timeout(seconds)`、`keep_alive(interval_seconds, timeout_seconds)` 和 `keep_alive_while_idle(bool)`。连接在需要时才建立。源必须是 HTTP(S)，不能带有路径、查询或凭据。

在原生宿主上，生成的客户端使用 HTTP/2。一元请求的辅助函数会附加 gRPC 截止时间。长时间的流请另外决定取消策略。把生成的消息发送到界面之前，先转换成应用中可序列化的值。所有者离开时，停止读取。状态码跨过 API 边界后，会变成 `GrpcError::Status(code)`。

在 Web 上，让客户端连接到 [gRPC-Web 端点或代理](https://github.com/grpc/grpc-web)。在 CORS 中允许所需的请求头和响应头。只使用该端点支持的一元调用或服务器流。HTTP/2 keepalive 和直接访问 `channel()` 仅限原生平台。请测试服务器实际的流模式和代理的缓冲行为。

## DevTools

在调试宿主中，各客户端会自动记录。启动 `rnkit dev`，在 [DevTools](../devtools.md) 中打开 **Network**。只有需要通过统一入口直接读取或清除记录时，才需要额外的 `network` feature。

%%code 7%%

记录器在每个进程中最多保留最近 256 个事件，内容包括操作、协议、耗时、观察到的字节数、结果，以及可用时的状态。固定的 `label` 可以用来区分 HTTP 操作，请使用简短的操作名称，不要包含账号信息。gRPC 报告方法名称。URL、请求头和响应头、请求和响应正文、关闭原因和自由格式的错误都不会记录。应用自己的其他日志不受这些限制。

编写自己的工具时，调用 `rust_native::network_events(after, limit)`，从零开始。用 `next` 翻页，之后从 `cursor` 开始轮询。`dropped` 是被覆盖的条目数。`clear_network_events()` 清空进程的缓冲区。关闭了调试断言的发布版不保留任何记录。界面 VM 从不记录宿主的流量。MCP 工具 `rnkit_network` 返回最新的 32 个事件。

## 发布之前

请测试请求失败、数据过期、离开界面时取消、并发读取、重新连接，以及刷新期间退出登录。确认重新连接不会替换无关的视图。你要发布的原生端点和 Web 端点都要测试。确认发布配置关闭了调试断言。CLI、已安装的应用和锁文件要保持在同一个[版本系列](../start/upgrade.md)。
