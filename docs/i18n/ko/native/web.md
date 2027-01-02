<!-- english: c5d3baf9a8e3 -->
# 웹 바인딩

`web-sys`와 `js-sys`에 없는 웹 플랫폼 API를 다룹니다.

브라우저의 바인딩은 [`web-sys`](https://docs.rs/web-sys)와 [`js-sys`](https://docs.rs/js-sys)이고, 거기에 없는 것은 `rnkit-web-sdk`에 있습니다. 이 크레이트는 `tools/rnkit-codegen`이 생성합니다. [`@webref/idl`](https://www.npmjs.com/package/@webref/idl)이 표준 문서에서 모은 표준 349개의 Web IDL을 읽고, 두 크레이트의 소스에서 선언을 하나하나 찾아보고, 없는 것마다 바인딩을 만듭니다. [`api.tsv`](../../platforms/web/api.tsv)에는 모든 선언이 있습니다. 쓸 수 있는 Rust 이름과 필요한 Cargo 기능, 또는 이름이 없는 이유가 적혀 있습니다. 열 세 개는 [`@mdn/browser-compat-data`](https://www.npmjs.com/package/@mdn/browser-compat-data)를 바탕으로 Chrome, Firefox, Safari의 어느 버전부터 있는지 알려 줍니다.

기본 표에는 멤버마다 대표 함수 하나가 있습니다. `web tables`는 기본 표 옆에 [api.overloads.tsv](../../platforms/web/api.overloads.tsv)도 만듭니다. 호출할 수 있는 IDL 시그니처를 인자 수에 따라 펼치고 Rust import 경로, 매개변수와 결과의 타입, 기능, cfg, 출처를 적은 것입니다. 브라우저 지원 여부는 앞의 세 열로 이어 붙여 보세요. `input types`는 typedef와 union을 펼친 뒤 타입 표기가 맞았다는 뜻이고, `generated`는 그 IDL 호출을 위해 만든 import라는 뜻입니다. 인자 수가 정해지지 않은 호출을 길이별로 나눈 것은 행이 따로 있습니다. 묶은 인자, 타입을 지운 입력, 배열이나 숫자 변환은 표기가 정확히 맞은 것과 구분합니다. 특히 JavaScript의 숫자는 64비트 정수를 모두 정확히 나타내지 못합니다. 일부만 맞은 것, 인자 수만 맞은 것, 비공개 import는 직접 살펴봐야 합니다. 찾지 못한 시그니처와 짝이 없는 import도 그대로 보여 줍니다. 컴파일되는지, 브라우저가 지원하는지, 실제로 어떻게 동작하는지는 서로 다른 확인입니다.


언어 자체를 Web IDL로 선언한 표준은 없습니다. [`api-js.tsv`](../../platforms/web/api-js.tsv)는 브라우저 데이터에 나온 `Array`, `Promise`, `Intl`, `Temporal` 같은 언어의 객체를 담은 같은 형식의 표입니다. 브라우저 데이터에는 이름만 있으므로, 생성기가 설치된 Rust 크레이트와 아래에서 설명하는 검토된 JavaScript 시그니처 목록을 여기에 잇습니다.

| 표 | 선언 | Rust 이름이 있음 | Chrome, Firefox, Safari에 모두 있음 | 그중 Rust 이름이 있음 |
| --- | ---: | ---: | ---: | ---: |
| 웹 플랫폼, 표준 349개 | 23,437 | 23,135 | 7,637 | 7,637 (100%) |
| 언어, 객체 85개 | 1,034 | 1,034 | 1,015 | 1,015 (100%) |

crates.io는 기능을 300개까지만 받는데 `rnkit-web-sdk`에는 타입 1,540개마다 기능이 하나씩 있습니다. 그래서 crates.io에는 없습니다. 앱은 쓸 타입의 기능을 골라 git에서 가져옵니다. `cargo update`를 하기 전까지 `Cargo.lock`이 커밋을 유지합니다.

%%code 1%%

`[profile.dev.package.rnkit-web-sdk]` 아래에 `incremental = false`와 `debug = false`를 두면 디버그 빌드가 빨라집니다.

%%code 2%%

- 선언은 인터페이스, 딕셔너리, 열거형, 네임스페이스, 콜백, typedef를 말하고, 생성자, 상수, 속성과 그 설정자, 메서드, 인덱스나 이름으로 읽는 getter, 딕셔너리의 필드, 열거형의 값도 하나씩 셉니다. mixin이나 partial이 선언한 것은 그것을 쓰는 타입마다 행이 있습니다. 크레이트는 web-sys 0.3.107과 js-sys 0.3.107입니다.
- 이름 23,135개 가운데 13,454개는 두 크레이트에만 있고 9,550개는 `rnkit-web-sdk`에만 있습니다. 131개는 양쪽에 있습니다. 81개는 표준이 허용하는 인자 수를 `web-sys`가 다 받지 않는 경우이고, 50개는 `web-sys`에 값이 빠진 열거형을 주고받는 경우입니다.
- 이름이 없는 302행은 바인딩할 것이 없습니다. 76개는 콜백, 149개는 typedef입니다. 콜백은 `js_sys::Function`이고 typedef는 그것이 가리키는 타입입니다. 77개는 페이지가 정의한 클래스의 요소만 만드는 생성자인데, Rust는 그런 클래스를 정의할 수 없습니다.
- `web-sys`나 `js-sys`에 있는 타입은 그 크레이트의 타입 그대로입니다. 빠진 것은 `web_sys::Element`의 `ElementExt`처럼 트레이트에 있고, 트레이트를 가져오면 함수를 쓸 수 있습니다. 두 크레이트에 모두 없는 타입은 `rnkit-web-sdk`에 있으며 이름은 `web-sys` 방식을 따릅니다. `URLPattern`은 `UrlPattern`입니다. 네임스페이스는 함수 모듈입니다. 크레이트에는 타입 1,095개(인터페이스 397개, 딕셔너리 467개, 열거형 231개), 두 크레이트의 타입을 위한 트레이트 327개, 네임스페이스 3개가 있고, JavaScript를 호출하는 함수가 8,181개, 상수가 106개 있습니다.
- 타입마다 그 이름의 기능이 있어 모두 1,540개이고, `all`은 전부 켭니다. `web-sys` 타입의 기능을 켜면 그 크레이트의 기능도 켜집니다. 함수는 시그니처에 나오는 타입의 기능이 켜져 있을 때 생깁니다.
- 3,552행에는 `--cfg=web_sys_unstable_apis`가 필요하며 기능 열에 그렇게 적혀 있습니다. WebGPU, WebCodecs, WebXR, Web Bluetooth, WebUSB 등입니다. 그중 585개는 세 브라우저에 모두 있고 WebGPU만 265개입니다. `web-sys`에서 이 cfg가 있어야 나오는 것은 `rnkit-web-sdk`에서도 그래야 나옵니다.
- `web-sys`의 열거형 19개에는 값 37개가 빠져 있습니다. `RequestDestination`의 `json`이 그 예입니다. Rust 열거형에는 밖에서 값을 추가할 수 없으므로, `rnkit-web-sdk`에 같은 이름의 온전한 열거형이 있습니다. `web-sys`가 자기 열거형으로 바인딩한 것도 온전한 쪽으로 다시 있습니다: `request.destination_()`.
- 타입에 이미 같은 이름이 다른 뜻으로 있으면 끝에 무언가를 붙입니다. `web-sys`에 다른 인자 수가 있으면 인자 수(`new_0`), 클래스 자체의 메서드면 `_static`(`Response::json_static`), 나머지는 `_`입니다.
- 메서드를 호출하거나 값을 만드는 함수는 `Result`를 반환하고, JavaScript가 던진 것이 오류가 됩니다. 속성을 읽고 쓸 때는 그렇지 않습니다. 표준이 여러 타입 가운데 하나를 받으면 함수는 `JsValue`를 받고, 모두 객체면 `Object`를 받습니다. 목록은 `JsValue`로 받고 `Array`로 줍니다. 표준과 비교한 것은 `web-sys`의 이름과 인자 수뿐이고 타입은 비교하지 않았습니다.
- 브라우저 데이터에는 선언 10,480개가 있습니다. 인터페이스와 그 생성자, 속성, 메서드입니다. 상수는 없고 딕셔너리와 열거형도 거의 없어서 그런 행은 열이 비어 있습니다. `rnkit-web-sdk`에만 있는 9,550개 가운데 데이터가 아는 것은 3,128개입니다. 1,217개는 세 브라우저에 모두, 1,568개는 한두 곳에 있고, 343개는 어디에도 없습니다. 1,217개에는 `Element`와 `ElementInternals`의 ARIA 속성, CSS Typed OM, 앵커 위치 지정, `URLPattern`이 들어 있습니다.
- 표준 349개 가운데 189개는 `rnkit-web-sdk`에서만 바인딩합니다. 큰 것은 선언 813개인 WebNN, 334개인 CSS Typed OM, 262개인 WebXR Layers입니다.
- 멤버 57행에는 이름 대신 경로가 있습니다. 크레이트가 그 멤버를 상속 관계에 있는 다른 타입에 두었기 때문입니다. `Document.cookie`는 `web_sys::HtmlDocument::cookie`입니다. 상수 네임스페이스는 모듈이라 `GPUBufferUsage.MAP_READ`는 `web_sys::gpu_buffer_usage::MAP_READ`입니다.
- JavaScript는 딕셔너리의 이름을 보지 않고 필드만 봅니다. 크레이트에 대소문자만 다른 이름이 있거나(`RTCInboundRTPStreamStats`는 `RTCInboundRtpStreamStats`), 네임스페이스를 뺀 이름이 있으면(`js_sys::WebAssembly::CompileOptions`는 `WebAssemblyCompileOptions`) 찾아냅니다. 표준이 이름을 새로 바꾼 딕셔너리는 찾지 못합니다.
- 언어 표에서 행 하나는 객체, 생성자, 멤버, `parseInt` 같은 전역입니다. 데이터는 멤버가 함수인지 값인지, 객체의 것인지 인스턴스의 것인지 알려 주지 않으므로, 도구는 그 이름의 바인딩이면 받아들입니다. `Temporal`과 `Date.toTemporalInstant`의 234행에는 `temporal` 기능과 `--cfg=js_sys_unstable_apis`가 필요합니다.
- 생성기는 기본 크레이트를 먼저 확인한 다음, 선언 139개를 더 [검토된 시그니처 목록](../../tools/rnkit-codegen/src/web/js.rs)에서 찾습니다. 목록의 항목마다 `rust_native::web::sdk::js`에 호출할 수 있는 Rust 함수가 생깁니다. 더 새로운 브라우저 데이터에 나온 모르는 이름은 시그니처를 확인할 때까지 바인딩하지 않습니다. 합계는 이 스냅샷에 있는 경로를 센 것입니다. 실제로 호출하려면 기능 플래그, 특정한 수신 객체, 브라우저 버전, 보안 컨텍스트가 필요할 수 있습니다.
- [TypedArray 내장 객체](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/TypedArray)는 구체적인 생성자의 부모에서 얻고, [Iterator 생성](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Iterator/Iterator)에는 하위 클래스를 씁니다. [AsyncFunction 생성자](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/AsyncFunction)를 얻으려면 그런 함수의 견본을 넘기세요. 리플렉션 오류와 예외는 `Err(JsValue)`로 넘어옵니다. DataView의 읽기와 쓰기는 직접 import하며 부호 있는 64비트와 부호 없는 64비트 값을 씁니다.
- [브라우저 테스트](../../platforms/web/rnkit-web-sdk/tests/browser/language.cjs)는 139개 경로를 모두 페이지 안의 값과 비교하거나, 기능이 똑같이 없는지 확인합니다. Chromium은 121개가 맞고 18개가 없었고, Windows의 Firefox는 125개와 14개, Playwright WebKit은 117개와 22개였습니다. 프록시 트랩 13개 전부, 유니코드 반복, 두 바이트 순서, 범위를 벗어난 오류도 확인합니다. 언어만 확인하려면 SDK 테스트 실행기에 `RNKIT_JS_BROWSER=firefox`나 `RNKIT_JS_BROWSER=webkit`을 넘기세요.
- 크레이트에는 어느 표에도 없는 것도 있습니다. web-sys에는 타입 287개와 멤버 2,489개가 있습니다. Firefox만의 인터페이스와, WebVR이나 `SVGPathSeg`처럼 표준에서 빠진 것입니다. js-sys에는 타입 124개와 멤버 525개가 있는데, 대부분 함수가 옵션으로 받거나 반환하는 평범한 객체와 그 필드, 문자열 열거형입니다.

%%code 3%%

두 패키지는 데이터일 뿐이며 그 안의 것을 실행하지 않습니다. 도구는 자체 파서로 `.idl` 파일을 읽고 모르는 선언이 나오면 멈춥니다. 그래서 나중 버전에 새로운 형식이 생기면 행이 빠지는 대신 오류가 납니다. 크레이트를 생성하는 데 0.5초쯤, 두 표를 생성하는 데도 그만큼 걸립니다. 마지막 명령은 `Cargo.lock`에 있는 크레이트 버전으로 다시 생성해 모든 바이트를 저장소와 비교합니다.

생성된 크레이트에서 확인하는 것은 다음과 같습니다.

- `wasm32-unknown-unknown`에서 타입 검사를 통과합니다. 모든 기능을 켠 채 `--cfg=web_sys_unstable_apis`가 있을 때와 없을 때, 기능이 하나도 없을 때, 기능 1,540개를 하나씩만 켰을 때를 봅니다.
- 페이지의 JavaScript를 생성하는 도구 `wasm-bindgen` 0.2.130이 크레이트 전체를 받아들입니다. 이 도구는 모듈에 남아 있는 import만 읽으므로, 모든 함수를 남기고 내보낸 채로 링크합니다. 그러면 모듈은 크레이트가 선언한 JavaScript 함수를 모두 import합니다. 딕셔너리의 `new` 뒤에 있는 비공개 함수까지 8,309개와 타입 1,190개이고, 도구는 하나마다 JavaScript 함수를 만듭니다. 명령은 [워크플로](../../.github/workflows/ci.yml)에 있습니다.
- [`tests/browser`](../../platforms/web/rnkit-web-sdk/tests/browser)는 바인딩의 종류마다 하나씩 Chromium에서 호출하고, 답을 표준의 내용과 비교합니다. 타입, 트레이트, 네임스페이스, 딕셔너리, 열거형, 상수, 식별자로 쓸 수 없는 이름, 인덱스, 맵과 반복할 수 있는 타입이 뜻하는 것, 프로미스입니다. 확인은 17개이고, [예제의 스위치](../../examples/counter/src/platform.rs)가 바인딩 하나를 더 써서 `role`을 정합니다. 나머지 함수를 브라우저에서 하나하나 호출하는 테스트는 없습니다.
