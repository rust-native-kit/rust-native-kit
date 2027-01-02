<!-- english: 8094855fa242 -->
# 네트워크

앱에서 쓸 클라이언트를 켜고, 요청은 `src/api.rs`에 두고, 데이터는 `#[model]`로 함께 쓰고, 화면에서 결과를 읽습니다. HTTP, WebSocket, gRPC는 디버그 호스트에서 한 일을 [DevTools](../devtools.md)에 알립니다.

| 필요한 것 | Cargo 기능 | 패키지 | 처음 호출하는 것 |
| --- | --- | --- | --- |
| JSON, 바이너리 데이터, 올리기, 내려받기 | `http` | [rnkit-http](https://crates.io/crates/rnkit-http) | `ApiClient::new` |
| 여러 화면에서 읽은 것 다시 쓰기, 페이지 나눠 불러오기 | `query` | [rnkit-query](https://crates.io/crates/rnkit-query) | `QueryCache::new` 또는 `pager` |
| 양방향 소켓의 텍스트, 바이너리, JSON 프레임 | `websocket` | [rnkit-websocket](https://crates.io/crates/rnkit-websocket) | `Socket::new` |
| 이미 있는 protobuf 서비스 | `grpc` | [rnkit-grpc](https://crates.io/crates/rnkit-grpc) | `GrpcClient::new` |
| 크기가 제한된 진단 기록을 Rust에서 읽기 | `network` | [rnkit-network](https://crates.io/crates/rnkit-network) | `rust_native::network_events` |

한 번만 읽는 화면이라면 캐시 없이 [resource](./state.md)로 충분합니다. 코어 라이브러리는 크레이트를 하나씩 직접 의존해도 됩니다. 그때는 `rnkit_http::ApiClient`나 `rnkit_grpc::GrpcClient`로 가져옵니다. RNKit 앱에서는 클라이언트 이름이 `rust_native::prelude::*`에 들어 있습니다.

## 기능 켜기

`rnkit init`이 적어 둔 버전과 기존 기능은 그대로 두세요. 처음 두 예제를 쓰려면 워크스페이스 루트의 기존 항목을 고치고, 앱의 `rust-native-kit.workspace = true`는 그대로 둡니다.

%%code 1%%

`cargo check`를 한 번 실행해 lockfile을 업데이트합니다. 그런 다음 `rnkit check --target macos
--locked --json`이나 켜 둔 다른 타깃으로 확인하세요. 의존성을 추가하거나, 기능을 바꾸거나, 네이티브 함수를 바꾸면 호스트를 새로 빌드해야 합니다. 이미 출시한 앱이라면 이런 변경을 새 바이너리에 먼저 담은 뒤에 [OTA 업데이트](../ota.md)로 그 화면을 보내세요. 화면이 바뀌면 임시 쿼리는 사라질 수 있으니 오래 가야 하는 데이터는 호스트에 둡니다.

### 호스트와 화면

- 클라이언트, 인증 정보, 생성된 클라이언트, 네이티브 서비스 핸들은 호스트에 둡니다. `#[api]`는 자유 함수에 붙이고, 소유한 데이터와 직렬화할 수 있는 작은 오류를 반환하세요. serde와 콜백은 [API 안내](./api-functions.md)에서 다룹니다.
- 호스트에만 필요한 import, static, 헬퍼에는 `#[cfg(not(rnkit_vm_guest))]`를 붙입니다. 표시한 함수의 본문은 매크로가 처리합니다. 인자 타입과 반환 타입은 양쪽에 모두 있어야 합니다. 브라우저 빌드도 WebAssembly로 컴파일됩니다.
- 네이티브 비동기 메서드는 `task`, `resource`, `query`, 액션, 서비스 안에서 호출하세요. 거기서는 RNKit 호스트가 Tokio 런타임에 들어가 있습니다. 따로 쓰는 Rust 클라이언트에는 I/O와 시간을 켠 Tokio 런타임이 필요합니다. 브라우저 클라이언트는 브라우저의 이벤트 루프에서 실행됩니다.
- 운영 환경에서는 HTTPS와 WSS를 쓰세요. 시뮬레이터나 표준 Android 에뮬레이터에서는 `rust_native::dev::local_server(8080)`과 `rust_native::dev::local_socket(8080)`이 개발 컴퓨터를 찾아 줍니다. 실제 기기에는 닿을 수 있는 주소를 주세요. [Android의 인터넷 권한](./permissions.md), 로컬 통신 규칙, 브라우저의 [CORS 규칙](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS)도 확인하세요.

## HTTP

`src/api.rs`에 출처마다 클라이언트를 하나씩 정의합니다. 예제는 서버가 `"North"` 같은 JSON 문자열을 보낸다고 가정합니다. 출처와 경로를 실제 서비스의 것으로 바꾸세요.

%%code 2%%

`ApiClient::from_url`은 실행 중에 정한 문자열을 받습니다. 상대 경로는 맨 앞에 슬래시가 하나 있어도 기본 경로 아래에 머뭅니다. 매개변수는 `.query("q", term)`으로 인코딩하세요. 다른 출처로 가는 절대 경로, URL에 든 인증 정보, 프래그먼트, 기본 경로를 벗어나는 경로는 클라이언트가 거절합니다. 서버에서 받은 식별자를 경로에 그대로 이어 붙이지 마세요.

| 호출하는 것 | 하는 일 |
| --- | --- |
| `get`, `head`, `post`, `put`, `patch`, `delete` | 클라이언트를 빌려 요청 빌더를 시작합니다 |
| `header`, `bearer`, `auth` | 직접 적은 헤더, bearer 토큰, 갱신할 수 있는 세션을 정합니다 |
| `body(value)` | JSON 본문 하나를 직렬화합니다. 문자열은 따옴표가 있는 JSON 문자열이 됩니다 |
| `upload(bytes)` | 바이트를 그대로 보냅니다. 엔드포인트가 요구하는 content type을 정하세요 |
| `json::<T>().await` | 성공이어야 하고, JSON을 역직렬화하며, 데이터가 잘못됐으면 `ApiError::Decode`를 반환합니다 |
| `bytes().await` | `Vec<u8>`을 반환합니다 |
| `send().await` | 빈 204 응답까지 성공으로 받고, 모은 본문은 버립니다 |
| `response().await` | 호스트에서 성공 상태, 헤더, 바이트를 읽습니다. 반환하기 전에 DTO로 바꾸세요 |

기본값은 시도마다 30초, 네이티브 연결에 10초, 응답마다 16 MiB, 재시도 0번입니다. `retry(n)`은 GET과 HEAD에서 전송 오류, 시간 초과, HTTP 502–504가 났을 때 다섯 번까지 더 시도합니다. 시간이 초과돼도 서버에는 쓰기가 반영됐을 수 있습니다. 다시 보내기 전에 서버의 상태를 확인하세요. 네이티브 요청은 리디렉션을 따라가지 않습니다. 브라우저 요청은 플랫폼의 [Fetch 동작](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API)을 따르며, 연결 시간과 응답 헤더 접근은 브라우저가 정합니다.

`ApiError::Status(code)`를 어떻게 다룰지는 제품에 맞게 정하세요. 시간 초과, 오프라인, 디코딩, `ResponseTooLarge`는 서로 나눠 처리합니다. 이 열거형은 non-exhaustive입니다. 화면에는 사용자의 언어로 된 문구를 보여 주세요. 전송에 성공해도 디코딩 오류는 날 수 있습니다.

### 세션 갱신

로그인한 계정마다 `BearerSession::new(&token, refresh)`를 하나 만듭니다. `refresh`는 `Result<String, ApiError>`를 반환하는 비동기 함수입니다. 갱신에는 별도의 클라이언트나 그 세션이 없는 요청을 쓰세요. 호스트에서 `BOOKS.get("me").auth(&session).json::<Profile>().await`처럼 호출합니다. GET이나 HEAD가 401을 받으면 한 번 갱신하고 한 번 다시 보냅니다. 같은 토큰으로 동시에 읽는 요청들은 성공한 갱신 하나를 함께 씁니다. 쓰기는 절대 저절로 다시 보내지 않습니다. 로그아웃하면 `session.clear()`를 호출하고 계정 데이터를 버리세요. 늦게 끝난 갱신이 비운 세션을 되살리지는 못합니다. 토큰을 화면 상태, URL, 진단 이름, 로그에 두지 마세요.

### 전송

믿을 수 있는 서명된 저장소 URL에는 `ApiClient::signed_urls()`를 따로 만듭니다. 이 클라이언트는 절대 HTTP(S) URL을 받고 `bearer`와 `auth`를 거절합니다. 서명한 쪽이 요구하는 헤더만 넣으세요.

%%code 3%%

작은 파일을 위한 예라 바이트가 화면 경계를 지나갑니다. 비공개 서명 URL이나 큰 전송이라면 파일 ID만 넘기고 URL과 바이트는 모두 호스트에서 얻으세요. 클라이언트는 본문을 메모리에 모읍니다. 진행 상황에는 방향, 바이트, 전체 크기(없을 수도 있음), 시도 번호가 있습니다. 전체 크기를 모르는 경우를 처리하고, 다음 시도에서는 진행 표시를 처음으로 되돌리세요. 브라우저의 올리기 진행은 버퍼에 넘긴 양입니다. 성공했는지는 응답을 기다려 확인하세요.

## 쿼리

다음 모델은 위의 HTTP 함수 두 개를 씁니다. `mod api;`를 추가하고 필요한 곳에서 모델을 가져오세요. 화면의 반응형 키는 작게 두세요.

%%code 4%%

화면에서는 `let title = model::<Library>().title(selected_id);`로 읽고 `title.with(...)`나 `title.get()`에 묶습니다. `AsyncState::Idle`, `Pending`, `Ready(value)`, `Failed(error)`를 처리하세요. `switch_view`는 바뀌는 부분만 감쌉니다. 스크롤 컨테이너와 입력 컨트롤을 그대로 두면 연결 상태가 바뀌어도 위치와 포커스가 남습니다.

- 기본 모델 핸들은 64개를 30초 동안 캐시합니다. 직접 정하려면 함께 쓰는 소유자 안에서 `QueryCache::new(ttl)`이나 `QueryCache::bounded(ttl, capacity)`를 쓰세요. 페이지만 한 스냅샷은 UI 안에서 `Rc`로 둘 수 있습니다.
- 읽기를 구분하는 **모든** 조건을 키에 넣으세요. 비공개 책이라면 계정, 공간, 책, 필터, 날짜, 언어가 필요할 수 있습니다. 키 공간마다 불러오는 함수는 하나만 씁니다. 숫자 ID 하나로 충분한 것은 공개된 예제뿐입니다.
- 키가 같으면 진행 중인 요청을 함께 씁니다. 결과 상태는 화면마다 따로입니다. 마지막으로 기다리던 쪽이 사라지면 진행 중인 작업도 버립니다. 실패는 캐시하지 않습니다. `fetch(key, loader)`는 한 번만 읽고, `peek(&key)`는 구독하지 않고 아직 유효한 값을 읽습니다.
- 만료는 그다음 읽기부터 적용됩니다. `refresh_on_focus`는 앱이 다시 앞으로 나올 때 오래된 데이터인지 확인하며, 주기적인 타이머는 쓰지 않습니다. `query.reload()`와 `cache.invalidate(&key)`는 화면에 있는 쪽을 다시 불러오고, `set(key, value)`는 확인된 값을 알립니다. 로그아웃할 때는 캐시를 비우는 일과 계정을 바꾸거나 화면을 내리는 일을 함께 하세요.
- `optimistic`은 바꿀 값을 바로 보여 줍니다. 실패하거나 취소하면, 그 사이 더 새로운 작업이 없었을 때 마지막으로 확인된 값으로 돌아갑니다. 서로 이어지는 쓰기는 `task_queue`로 차례대로 하세요. 서버가 이미 받아들인 변경은 요청을 드롭해도 되돌릴 수 없습니다.

### 커서로 페이지 나누기

`Option<Cursor>`를 받아 `Result<QueryPage<Item, Cursor>, E>`를 반환하는 함수를 만듭니다. `let pages = pager(api::load_page);`로 만들고, 처음 나타날 때와 목록 끝에서 `pages.load_more()`를 호출합니다. `pages.rows()`, `pages.status()`, `pages.has_more()`를 읽으세요. 진행 중이면 겹쳐 호출하지 않습니다. 페이지를 불러오지 못하면 앞의 항목과 커서를 유지하므로 다시 시도할 수 있습니다. 끝이면 `next: None`을 반환하세요. 같은 커서가 또 나오면 더 불러오지 않습니다. 필터나 계정이 바뀌면 `pages.reset()`을 호출하고 첫 페이지를 다시 불러옵니다.

## WebSocket

`websocket`을 켭니다. 다음 네이티브 구독은 프레임마다 JSON 문자열 하나를 받습니다. 화면은 구독하는 화면이나 컴포넌트가 소유한 콜백을 넘깁니다.

%%code 5%%

소유자에서 한 번만 시작하세요. 예를 들면 `task(api::watch_titles(callback(move |event| latest.set(Some(event)))));`입니다. `Callback::forward`는 네이티브 헬퍼로, 소유자가 떠나거나 게스트가 바뀌면 스트림을 드롭합니다. 브라우저 코드에서는 화면이 소유한 비동기 작업에서 `futures_util::StreamExt`로 스트림을 읽고, `next().await`를 호출하기 전에 스트림을 고정(pin)하세요. 평범한 텍스트나 바이너리 데이터에는 `socket.frames()`를 씁니다. 스트림이 있는 동안 소켓도 살아 있습니다.

- `connect().await`는 첫 핸드셰이크를 기다리고 처음 오류를 반환합니다. `start()`는 바로 핸들을 반환합니다. 핸들을 복제하면 연결을 함께 쓰고, 두 번 시작하면 연결이 두 개 열립니다.
- `states()`는 지금 상태와 이후의 변화를 내보냅니다. 빠르게 바뀌면 합쳐질 수 있습니다. `state()`는 지금 값 하나를 읽습니다. `set_active(false)`로 멈추고 `set_active(true)`로 다시 시작합니다. `close()`는 완전히 끝냅니다.
- 다시 연결하기는 직접 켜야 합니다. 일시적인 실패는 다시 시도하기 전에 구독자에게 알립니다. 다시 연결되면 앱의 구독을 새로 맺고 데이터를 다시 맞추세요. 코드 1000의 정상 종료는 거기서 끝입니다.
- `send(&message)`는 JSON으로 인코딩하고, `send_text`와 `send_bytes`는 프레임을 보냅니다. 쓰기에 성공했다는 것은 전송 계층이 받았다는 뜻입니다. 상대가 받았는지는 서버가 정한 방식으로 확인하세요. 연결이 끊긴 동안의 쓰기는 실패하며, 다시 연결돼도 절대 다시 보내지 않습니다.
- 기본값은 핸드셰이크와 쓰기 제한 시간 10초, 메시지 1 MiB, 대기열 32개입니다. 시작하기 전에 `timeout`, `max_message_bytes`, `capacity`로 바꿉니다. `QueueFull`, `Lagged(n)`, `Decode`, `TooLarge`를 처리하고, 뒤처진 쪽은 데이터를 다시 맞추세요.

## gRPC

`grpc`를 켜고, 생성된 tonic 0.14 코드는 프로토콜 크레이트에 둡니다. RNKit은 전송만 제공합니다. 서비스 정의, 인증, 메타데이터, 압축, 스트림 이어 받기는 앱이 맡습니다. 예를 들어 호스트 의존성에 `tonic-health = "0.14"`를 넣고 생성된 상태 확인 서비스를 쓰면 단항 요청은 이렇게 됩니다.

%%code 6%%

실제 앱에서는 설정한 출처를 쓰세요. 여러 번 호출할 때는 `GrpcClient` 하나를 다시 씁니다. 복제본은 네이티브 채널을 함께 씁니다. 여러 창이 같은 서버를 쓴다면 서비스 안에서 초기화하세요. `GrpcEndpoint::new(origin)`에서는 `connect_lazy()`를 호출하기 전에 `connect_timeout(seconds)`, `keep_alive(interval_seconds, timeout_seconds)`, `keep_alive_while_idle(bool)`을 정할 수 있습니다. 연결은 필요할 때 맺습니다. 출처는 경로, 쿼리, 인증 정보가 없는 HTTP(S)여야 합니다.

네이티브 호스트에서 생성된 클라이언트는 HTTP/2를 씁니다. 단항 헬퍼는 gRPC 마감 시간을 붙입니다. 긴 스트림에는 취소 규칙을 따로 정하세요. 생성된 메시지는 직렬화할 수 있는 앱의 값으로 바꿔 화면에 보냅니다. 소유자가 떠나면 읽기를 멈추세요. API 경계를 넘는 상태는 `GrpcError::Status(code)`가 됩니다.

웹에서는 클라이언트를 [gRPC-Web 엔드포인트나 프록시](https://github.com/grpc/grpc-web)로 보냅니다. CORS에서 필요한 요청 헤더와 응답 헤더를 허용하세요. 단항 호출이나 그 엔드포인트가 지원하는 서버 스트리밍을 씁니다. HTTP/2 keepalive와 `channel()`에 직접 접근하는 것은 네이티브에서만 됩니다. 서버의 실제 스트리밍 방식과 프록시의 버퍼링을 테스트해 보세요.

## DevTools

클라이언트는 디버그 호스트에서 알아서 기록합니다. `rnkit dev`를 시작하고 [DevTools](../devtools.md)에서 **Network**를 여세요. 따로 있는 `network` 기능은 코드에서 기록을 직접 읽거나 지울 때만 필요합니다.

%%code 7%%

기록은 프로세스마다 최근 이벤트 256개까지 남습니다. 작업, 프로토콜, 걸린 시간, 확인한 바이트 수, 결과, 있으면 상태를 적습니다. HTTP 작업은 고정된 `label`로 구분할 수 있으니 계정 정보가 없는 짧은 이름을 쓰세요. gRPC는 메서드 이름을 알립니다. URL, 헤더, 요청과 응답의 본문, 닫힌 이유, 자유 형식의 오류는 남기지 않습니다. 앱이 따로 남기는 로그는 별개입니다.

직접 만든 도구에서는 `rust_native::network_events(after, limit)`을 0부터 호출합니다. `next`로 페이지를 넘긴 다음 `cursor`부터 계속 확인하세요. `dropped`는 덮어쓴 항목 수입니다. `clear_network_events()`는 프로세스의 기록을 지웁니다. 디버그 단언을 끈 릴리스 프로필은 기록을 남기지 않습니다. 화면 VM은 호스트의 통신을 직접 기록하지 않습니다. MCP 도구 `rnkit_network`는 최근 이벤트 32개를 반환합니다.

## 출시하기 전에

실패한 요청, 만료, 이동할 때의 취소, 동시에 읽기, 다시 연결, 갱신 중의 로그아웃을 테스트하세요. 다시 연결할 때 관계없는 뷰가 바뀌지 않는지도 확인합니다. 네이티브와 웹을 모두 출시한다면 엔드포인트도 둘 다 테스트하세요. 릴리스 프로필에서 디버그 단언이 꺼져 있는지 확인하고, CLI, 설치된 앱, lockfile은 [앞 번호가 같은 릴리스](../start/upgrade.md)로 맞추세요.
