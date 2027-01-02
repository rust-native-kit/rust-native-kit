<!-- english: c5d3baf9a8e3 -->
# Web 绑定

`web-sys` 和 `js-sys` 之外的 Web 平台 API。

浏览器的绑定以 [`web-sys`](https://docs.rs/web-sys) 和 [`js-sys`](https://docs.rs/js-sys) 为主，它们缺少的内容由 `rnkit-web-sdk` 补上，后者用 `tools/rnkit-codegen` 生成。工具读取 349 份标准的 Web IDL，它们由 [`@webref/idl`](https://www.npmjs.com/package/@webref/idl) 从标准原文中整理而来。工具在前两个 crate 的源码中逐个查找声明，找不到的就生成绑定。[`api.tsv`](../../platforms/web/api.tsv) 列出了每个声明的 Rust 名称和该名称需要的 Cargo feature，没有名称时则说明原因。另有三列根据 [`@mdn/browser-compat-data`](https://www.npmjs.com/package/@mdn/browser-compat-data)，给出 Chrome、Firefox 和 Safari 从哪个版本开始支持。

主表为每个成员给出一个有代表性的函数。`web tables` 还会在主表旁边写出 [api.overloads.tsv](../../platforms/web/api.overloads.tsv)，它按参数数量展开可调用的 IDL 签名，并记录 Rust 导入路径、参数和结果类型、feature、cfg 和来源。想知道浏览器的支持情况，用前三列与主表关联即可。`input types` 表示展开 typedef 和联合类型之后，类型的写法一致。`generated` 表示为该 IDL 调用生成的导入。可变参数的调用会按固定长度展开，各占一行。参数被打包、输入类型被擦除、需要转换数组或数字的情况，都不算写法完全一致，会分开列出。要特别注意，JavaScript 的 number 无法精确表示所有 64 位整数。只有部分匹配、只有参数数量匹配，以及私有导入，都需要人工检查。未解析的签名和没有配对的导入仍会列出。能否编译、浏览器是否支持和实际行为，是三项独立的检查。


JavaScript 语言本身没有 Web IDL 形式的标准。[`api-js.tsv`](../../platforms/web/api-js.tsv) 是同样的表，内容是 `Array`、`Promise`、`Intl`、`Temporal` 等语言对象，依据的是浏览器数据中的列表。浏览器数据只提供名称，生成器再把它与已安装的 Rust crate 以及下文所述的、经过审查的 JavaScript 签名目录对应起来。

| 表 | 声明 | 有 Rust 名称 | Chrome、Firefox 和 Safari 都支持 | 其中有 Rust 名称 |
| --- | ---: | ---: | ---: | ---: |
| Web 平台，349 份标准 | 23,437 | 23,135 | 7,637 | 7,637 (100%) |
| 语言，85 个对象 | 1,034 | 1,034 | 1,015 | 1,015 (100%) |

crates.io 最多允许 300 个 feature，而 `rnkit-web-sdk` 的 1,540 个类型各有一个，所以它不在 crates.io 上。应用从 git 获取它，并启用所用类型的 feature。在运行 `cargo update` 之前，`Cargo.lock` 会固定提交版本。

%%code 1%%

在 `[profile.dev.package.rnkit-web-sdk]` 下设置 `incremental = false` 和 `debug = false`，可以加快调试构建。

%%code 2%%

- 声明包括接口、字典、枚举、命名空间、回调和 typedef，以及每个构造函数、常量、属性及其 setter、方法、按索引或名称的 getter、字典字段和枚举值。mixin 或 partial 中声明的内容，在拥有它的每个类型下各占一行。所用的 crate 是 web-sys 0.3.107 和 js-sys 0.3.107。
- 在 23,135 个名称中，13,454 个只在前两个 crate 中，9,550 个只在 `rnkit-web-sdk` 中，131 个两边都有：其中 81 个是因为 `web-sys` 没有覆盖标准允许的所有参数数量，50 个是因为它们接收或返回的枚举在 `web-sys` 中缺少某个值。
- 没有名称的 302 行没有可绑定的内容。其中 76 个是回调，149 个是 typedef：回调就是 `js_sys::Function`，typedef 就是它所指的类型。另外 77 个是构造函数，只能用来创建页面自定义类的元素，而 Rust 无法定义这种类。
- `web-sys` 或 `js-sys` 已有的类型，仍使用原来 crate 的类型。其中缺少的内容放在 trait 里，例如 `web_sys::Element` 的 `ElementExt`，引入 trait 之后就能使用其中的函数。两个 crate 都没有的类型由 `rnkit-web-sdk` 提供，名称采用 `web-sys` 的命名方式，例如 `URLPattern` 对应 `UrlPattern`。命名空间是一个函数模块。这个 crate 有 1,095 个类型（397 个接口、467 个字典和 231 个枚举）、用于前两个 crate 类型的 327 个 trait，以及 3 个命名空间，共有 8,181 个调用 JavaScript 的函数和 106 个常量。
- 每个类型都有同名的 feature，共 1,540 个，`all` 会启用全部。`web-sys` 类型的 feature 会同时启用该 crate 的对应 feature。函数还需要签名中各类型的 feature 都已启用。
- 有 3,552 行需要 `--cfg=web_sys_unstable_apis`，feature 列中会注明，其中包括 WebGPU、WebCodecs、WebXR、Web Bluetooth 和 WebUSB。其中 585 个在三种浏览器中都支持，光 WebGPU 就占 265 个。`web-sys` 中需要这个 cfg 的内容，在 `rnkit-web-sdk` 中同样需要。
- `web-sys` 有 19 个枚举共缺少 37 个值，例如 `RequestDestination` 的 `json`。Rust 枚举不能从外部增加变体，所以 `rnkit-web-sdk` 用相同的名称提供了完整版。`web-sys` 中用到旧枚举的函数，也另有一份使用完整枚举的版本：`request.destination_()`。
- 如果名称在该类型上已有其他用途，会加上后缀：`web-sys` 已有其他参数数量时，加上参数数量（`new_0`）；属于类本身的方法加 `_static`（`Response::json_static`）；其他情况加 `_`。
- 调用方法或创建值的函数返回 `Result`，错误就是 JavaScript 抛出的内容。读取和设置属性的函数不返回它。如果标准允许多种类型，参数就是 `JsValue`；这些类型全是对象时，参数是 `Object`。列表作为参数时是 `JsValue`，作为返回值时是 `Array`。对于 `web-sys`，只核对了名称和参数数量，没有核对类型。
- 浏览器数据涵盖其中 10,480 个声明：接口及其构造函数、属性和方法。它没有常量，也几乎没有字典和枚举，这些行的对应列为空。在只有 `rnkit-web-sdk` 提供的 9,550 个声明中，数据涵盖 3,128 个：1,217 个三种浏览器都支持，1,568 个有一两种支持，343 个都不支持。这 1,217 个中包括 `Element` 和 `ElementInternals` 的 ARIA 属性、CSS Typed OM、锚点定位和 `URLPattern`。
- 349 份标准中，有 189 份只由 `rnkit-web-sdk` 绑定。最大的是 WebNN（813 个声明）、CSS Typed OM（334 个）和 WebXR Layers（262 个）。
- 有 57 行成员给出的不是名称，而是路径。在 crate 中，这些成员属于另一个类型，也就是本行类型的子类或父类：`Document.cookie` 对应 `web_sys::HtmlDocument::cookie`。常量命名空间是一个模块，所以 `GPUBufferUsage.MAP_READ` 对应 `web_sys::gpu_buffer_usage::MAP_READ`。
- JavaScript 看不到字典的名称，只看得到它的字段。如果 crate 中的名称只是大小写不同（`RTCInboundRtpStreamStats` 对应 `RTCInboundRTPStreamStats`），或者去掉了命名空间（`WebAssemblyCompileOptions` 对应 `js_sys::WebAssembly::CompileOptions`），都能找到。如果标准给字典换了新名称，就找不到。
- 在语言的表中，每一行是一个对象、它的构造函数、一个成员，或 `parseInt` 这样的全局函数。数据没有区分成员是函数还是值，也没有区分它属于对象本身还是实例，所以只要有同名的绑定，工具就算找到。`Temporal` 和 `Date.toTemporalInstant` 的 234 行需要 `temporal` feature 和 `--cfg=js_sys_unstable_apis`。
- 生成器先检查基础 crate，再用[经过审查的签名目录](../../tools/rnkit-codegen/src/web/js.rs)补充 139 个声明。目录中的每一项都会在 `rust_native::web::sdk::js` 中生成一个可调用的 Rust 函数。较新的浏览器数据中的未知名称，确定签名之后才会绑定。总数只统计这份快照中的路径，实际调用时仍可能需要 feature、特定的接收者、浏览器版本或安全上下文。
- [TypedArray 内部对象](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/TypedArray)取自具体构造函数的父级。[Iterator 的构造](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator/Iterator)使用子类。要取得 [AsyncFunction 构造函数](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/AsyncFunction)，请提供一个这种函数的样本。反射错误和异常以 `Err(JsValue)` 跨过边界。DataView 的读写使用直接导入，支持有符号和无符号的 64 位值。
- [浏览器测试](../../platforms/web/rnkit-web-sdk/tests/browser/language.cjs)检查全部 139 条路径：浏览器支持的，与页面内直接运行的结果比较；不支持的，确认它确实不存在。结果是 Chromium 有 121 条一致、18 条不存在，Windows 上的 Firefox 是 125 条和 14 条，Playwright WebKit 是 117 条和 22 条。检查内容包括全部 13 个代理陷阱、Unicode 迭代、两种字节序和越界错误。只运行语言检查时，向 SDK 测试运行器传入 `RNKIT_JS_BROWSER=firefox` 或 `RNKIT_JS_BROWSER=webkit`。
- 这两个 crate 还绑定了两张表中都没有的内容。web-sys 中有 287 个类型和 2,489 个成员：Firefox 自己的接口，以及已经从标准中移除的内容，例如 WebVR 和 `SVGPathSeg`。js-sys 中有 124 个类型和 525 个成员，大多是函数作为选项接收或返回的普通对象，以及它们的字段和字符串枚举。

%%code 3%%

这两个包只是数据，其中的内容不会被执行。工具用自己的解析器读取 `.idl` 文件，遇到不认识的声明就停止。所以如果以后的版本出现新写法，会直接报错，不会悄悄漏掉。写出 crate 大约需要半秒，写出两张表也差不多。最后一条命令根据 `Cargo.lock` 中的 crate 版本重新生成，并与仓库逐字节比较。

对生成的 crate 做了以下检查：

- 在 `wasm32-unknown-unknown` 上通过类型检查，涵盖以下情况：启用全部 feature、带或不带 `--cfg=web_sys_unstable_apis`、不启用任何 feature，以及单独启用 1,540 个 feature 中的每一个。
- 为页面生成 JavaScript 的工具 `wasm-bindgen` 0.2.130 可以处理整个 crate。这个工具只看模块里还留着的导入，所以测试时链接并导出了全部函数。这样模块就导入了 crate 声明的所有内容：8,309 个 JavaScript 函数（包括字典 `new` 背后的私有函数）和 1,190 个类型。工具为每一个都生成了 JavaScript 函数。具体命令见[工作流](../../.github/workflows/ci.yml)。
- [`tests/browser`](../../platforms/web/rnkit-web-sdk/tests/browser) 在 Chromium 中对每类绑定各调用一个，并把结果与标准的规定比较：类型、trait、命名空间、字典、枚举、常量、不是标识符的名称、索引、映射和可迭代类型的对应内容，以及 promise。共有 17 项检查。[示例中的开关](../../examples/counter/src/platform.rs)还通过另一个绑定设置它的 `role`。其余的函数没有在浏览器中逐个测试。
