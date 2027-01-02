<!-- english: d00d3449595a -->
# 게임의 구조

게임은 `GameScene`을 구현한 구조체입니다. `update`는 게임 시계의 스텝마다 호출됩니다.

%%code 1%%

새 프로젝트에는 `ProjectScene`이라는 구조체가 이미 있습니다. 여러 씬, 대화, 가방, 소리도 여기서 다룹니다. 필요한 필드를 여기에 추가하세요.

## 두 개의 시계

규칙은 게임 시간으로 1초에 60번 또는 120번 실행됩니다. 화면은 그릴 수 있을 때 그립니다. 엔진은 두 스텝 사이의 중간 위치를 그리므로, 화면 주사율이 얼마든 움직임이 부드럽습니다.

그래서 `update`는 지난 프레임부터 흐른 시간을 받지 않습니다. `ctx.delta()`는 한 스텝의 길이이며 바뀌지 않습니다. 점프 높이는 느린 휴대폰에서도 빠른 컴퓨터에서도 같습니다.

## ScenePlayer

ScenePlayer에는 실행 중인 씬이 들어 있습니다. 여기서 무엇을 바꾸든 저장된 파일은 그대로입니다.

| 하고 싶은 일 | 호출하는 것 |
| --- | --- |
| 오브젝트 찾기 | `doc.find("Door")`를 시작할 때 한 번 |
| 위치 읽기 | `player.node(id)` |
| 옮기기 | `player.move_by(id, offset)`, `player.set_local(id, transform)` |
| 숨기기 | `player.set_visible(id, false)` |
| 바디 밀기 | `player.apply_impulse(id, impulse)` |
| 무엇이 닿았는지 알기 | `player.collisions()`, `player.touching(id)`, `player.contacts(id)` |
| 빛, 물, 표면 바꾸기 | `player.set_light(..)`, `player.set_water(..)`, `player.set_surface(..)` |
| 버튼이 눌렸는지 묻기 | `player.ui().clicked(button)` |

Studio의 **Copy Rust**는 고른 오브젝트를 찾는 코드 한 줄을 복사해 줍니다.

## 바깥 앱과 주고받기

`Command`는 바깥에서 게임으로 보내는 것이고, `Event`는 게임이 바깥으로 보내는 것입니다. [앱 안의 게임](./apps.md)은 둘 다 씁니다.

%%code 2%%

## 느린 일 기다리기

`Later`는 게임이 실행되는 동안 요청을 처리합니다. 결제, 순위표, 직접 운영하는 서버에 쓰세요.

%%code 3%%

이 값을 드롭하면 요청이 멈춥니다.

## 테스트로 플레이하기

`SceneTest`는 창 없이 컴퓨터가 낼 수 있는 최고 속도로 씬을 플레이합니다.

%%code 4%%

버튼은 `click_button`으로 누르고, 화면은 `tap`으로 두드리고, 이벤트는 `take_events`로 읽습니다. `rnkit game test`는 프로젝트의 테스트를 모두 실행합니다.

누군가 보여 준 버그를 잡으려면 Studio의 **Input → Record**로 입력을 녹화하세요. 그런 다음 다시 재생합니다.

%%code 5%%

## Bevy 기반

엔진은 [Bevy](https://bevy.org) 위에 만들었고, `rnkit_game::bevy`로 같은 버전을 그대로 쓸 수 있습니다. 직접 만든 시스템은 `ScenePlayer::configure`로, 렌더링 플러그인은 `GameScene::install`에서 추가합니다. 대부분의 게임에는 둘 다 필요 없습니다.
