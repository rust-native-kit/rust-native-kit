<!-- english: c718dc529e2c -->
# AI와 함께 작업하기

Claude Code, Cursor 같은 AI가 앱을 만들고, 화면을 보고, 자기가 한 일을 확인하게 합니다.

새 앱은 이미 준비돼 있습니다. 기존 앱이라면 앱 폴더에서 다음을 실행하세요.

%%code 1%%

안내서와 연결 설정을 추가합니다. 그 파일들에 직접 쓴 줄은 그대로 둡니다.

| 파일 | 쓰임 |
| --- | --- |
| `AGENTS.md` | 안내서: 화면을 쓰는 방법, 흔한 실수, 결과를 확인하는 방법 |
| `CLAUDE.md` | Claude Code에 안내서의 위치를 알려 줍니다 |
| `.mcp.json` | Claude Code를 실행 중인 앱에 연결합니다 |
| `.cursor/mcp.json` | Cursor를 실행 중인 앱에 연결합니다 |

## 직접 해 보기

1. `rnkit dev web`이나 다른 플랫폼을 실행하고 켜 둡니다.
2. 앱 폴더에서 AI를 시작합니다. `rnkit` 도구를 써도 되는지 물을 수 있습니다.
3. 눈으로 확인할 수 있는 일을 시켜 보세요. "홈 화면의 버튼을 초록색으로 바꾸고 화면을 보여 줘."

AI가 코드를 고치면 열려 있는 앱에 반영되고, AI가 그 결과를 봅니다.

## 네트워크 기능 부탁하기

생성된 프로젝트 안내서에는 선택해서 쓰는 [네트워크 패키지](../guide/networking.md) 다섯 개가 설명돼 있습니다. AI에게 일을 맡길 때는 서버 API의 규격과 확인할 내용을 구체적으로 적어 주는 것이 좋습니다.

> 이미 있는 제목 엔드포인트를 써 줘. 요청은 `src/api.rs`에, 캐시는 책 화면 두 개가 함께 쓰는 모델에 둬. 키에는 계정을 넣고, 새로 고치는 동안 스크롤 컨테이너는 화면에 그대로 둬. 동시에 두 번 읽어도 GET이 한 번만 나가는지, 오프라인이었다가 다시 시도하면 되는지, 로그아웃하면 데이터가 지워지는지 확인해 줘. 인증 정보는 빼고 `rnkit_network`의 결과를 보여 줘.

코드를 쓰기 전에 `rnkit api QueryCache::query --common --json`을 찾아보게 하세요. 필요한 기능, 시그니처, 소스 위치, 예제, 안내 링크가 나옵니다. 앱에서 켠 타깃도 확인해야 합니다. 브라우저에서 gRPC를 호출하려면 gRPC-Web 엔드포인트가 필요합니다. 백그라운드 스트림에는 소유자와 취소 규칙이 있어야 합니다. 없는 엔드포인트, 성공 응답, 플랫폼 연결 코드를 지어내지 않게 하세요.

## AI가 할 수 있는 일

| 도구 | 셸에서 | 하는 일 |
| --- | --- | --- |
| `rnkit_look` | `rnkit look --picture screen.jpg` | 화면을 보여 줍니다. 그림과 함께 뷰마다 글자, 위치, 색, 상태, 코드 줄이 나옵니다 |
| `rnkit_press` | `rnkit press "Save"` | 버튼을 누르고 무엇이 바뀌었는지 알려 줍니다 |
| `rnkit_type` | `rnkit type "Email" "a@b.c"` | 입력란에 글자를 넣습니다 |
| `rnkit_set` | `rnkit set "Volume" 40` | 스위치, 슬라이더, 피커를 움직입니다 |
| `rnkit_network` | `rnkit inspect --target web network --json` | 디버그 호스트의 최근 HTTP, WebSocket, gRPC 정보를 보여 줍니다. 실행 중인 타깃을 고르세요 |
| `rnkit_logs` | `rnkit logs` | 출력, 패닉, 마지막 리로드 결과를 읽습니다 |
| `rnkit_notes` | `rnkit notes` | DevTools에 남긴 메모를 읽습니다 |
| `rnkit_api` | `rnkit api button --common` | 함수의 실제 시그니처를 찾습니다 |
| `rnkit_context` | `rnkit context` | 앱의 플랫폼과 소스 파일을 나열합니다 |

MCP가 없는 AI는 셸 명령을 쓰면 됩니다. Windows에서는 아직 그림이 나오지 않아 AI가 목록을 읽습니다.

## 고칠 곳 가리키기

`rnkit dev` 터미널에서 `d`를 눌러 [DevTools](../devtools.md)를 엽니다. 뷰를 고르고 "여기 간격을 줄여"라고 적은 뒤 AI에게 "내 메모를 봐"라고 하세요. AI는 그 뷰와 코드 줄, 지금 값을 받습니다.

## 다른 AI

MCP 클라이언트라면 무엇이든 앱 폴더에서 `rnkit mcp`를 시작할 수 있습니다. 표준 입출력으로 통신합니다.

%%code 2%%

앱을 여러 개 실행하고 있다면 인자에 `"--target", "web"`을 추가하세요. 도구가 없는 채팅에는 [llms.txt](https://rnkit.dev/llms.txt)나 더 긴 [llms-full.txt](https://rnkit.dev/llms-full.txt)를 붙여 넣으세요.

## 개인정보

도구는 `rnkit dev`가 실행되는 동안, 내 컴퓨터에서만 동작합니다. AI는 앱의 글자와 그림을 보므로 테스트 계정과 테스트 데이터를 쓰세요. 릴리스 빌드에는 이런 도구가 없습니다.
