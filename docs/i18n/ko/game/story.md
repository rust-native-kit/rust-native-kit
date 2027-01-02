<!-- english: c6e902a2bd02 -->
# UI, 대화, 아이템

## 메뉴와 HUD

게임 위에 얹히는 것은 모두 **Widget**입니다. 글자, 버튼, 이미지, 게이지, 스틱, 패널이 있습니다. **Create → Add HUD button**을 고르고 가장자리나 가운데를 기준으로 놓으면 어떤 화면에도 맞습니다.

- 패널은 자식을 가로나 세로로 늘어놓고, **Scroll children**을 켜면 목록이 됩니다.
- **Several lines**를 켜면 줄이 자동으로 바뀝니다. 한국어와 일본어는 바꿔도 되는 곳이면 단어 안에서도 줄을 바꿉니다.
- 키보드와 컨트롤러로 버튼 사이를 이동하는 기능은 처음부터 들어 있습니다.
- **Carry as**와 **Accepts**를 쓰면 물건을 한 자리에서 다른 자리로 끌 수 있습니다.

%%code 1%%

버튼은 `player.button("Resume")`로 한 번만 찾습니다.

## 대화

사람, 아이템, 퀘스트를 텍스트 파일 하나에 쓰고 `story` 종류로 등록합니다.

%%code 2%%

1. Studio에서 **Add dialogue panel**을 고릅니다. 모양은 바꿔도 되지만 부품의 이름은 그대로 두세요.
2. 말할 사람에게 **Talker**를 추가하고 **Talk**에 `elder`를 적습니다.

새 프로젝트라면 코드가 필요 없습니다. 사람들이 말하는 동안 주인공은 가만히 서 있습니다.

틀린 곳은 게임이 시작하기 전에 파일과 줄 번호로 알려 줍니다. Studio에는 이 파일을 고치는 편집기도 있습니다.

| 줄 | 하는 일 |
| --- | --- |
| `Name: words` | 누군가 말합니다. `: words`는 해설입니다. |
| `> words`, `> [gold >= 10] words` | 대답, 그리고 조건이 있는 대답 |
| `if herb, not herbs.done` … `else` | 모두 참이어야 합니다 |
| `give`, `take`, `set` | 아이템과 숫자를 바꿉니다 |
| `start`, `finish` | 퀘스트. `finish`는 물건을 거두고 보상을 줍니다. |
| `tell open_gate` | `ProjectScene::told`에서 직접 쓴 코드를 호출합니다 |

## 아이템과 가방

`Progress`에는 가방, 숫자, 퀘스트, 업적이 들어 있습니다. 게임과 함께 저장하세요.

%%code 3%%

**Add bag panel**은 24칸짜리 가방을 만듭니다. I를 누르면 열립니다. 끌면 아이템이 옮겨지거나 합쳐집니다.

## 다른 언어

직접 쓴 문장이 그대로 키가 됩니다. `{ "Herb": "약초" }`를 `texts` 종류와 `texts.ko` id로 등록하고 `book.speak("ko")`를 호출합니다. 번역이 없는 문장은 쓴 그대로 나옵니다. `book.texts().template(&book.story)`는 번역가에게 줄 파일을 만듭니다.

## 업적

%%code 4%%

`progress.new_achievements(&book.story)`는 새로 딴 업적을 한 번씩만 알려 줍니다. [Game Center와 Google Play](/guide/scores)는 이 결과를 받아 씁니다.
