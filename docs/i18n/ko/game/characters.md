<!-- english: 7a4db8cfcad3 -->
# 캐릭터와 조작

**Create → Add player and floor**를 고르거나 `rnkit game init --player`로 시작합니다. 이미지나 모델을 플레이어로 만들려면 선택한 뒤 **Make player from selection**을 누릅니다.

| 모드 | 용도 |
| --- | --- |
| Platformer | 옆에서 보는 화면. 달리고 점프하고 대시합니다. |
| Top-down | 중력 없이 여덟 방향 |
| Walker | 3D. 뒤에서, 고정된 옆에서, 또는 눈높이에서 봅니다 |

## 조작감 맞추기

| 설정 | 하는 일 |
| --- | --- |
| Speed, Acceleration | 얼마나 빠른지, 얼마나 금방 빨라지는지 |
| Jump height, Time to apex | 이 둘에서 중력이 정해집니다 |
| Coyote time | 가장자리를 벗어난 직후에도 점프가 됩니다 |
| Jump buffer | 착지 직전에 누른 점프도 인정합니다 |
| Air jumps, Dash speed | 0이면 꺼집니다 |
| Step height, Max slope | 걸어 올라갈 수 있는 높이와 경사 |
| Camera lag, Yaw, Pitch, Distance | 카메라가 따라가는 방식 |
| View, Look speed | `first_person`은 눈높이에서 봅니다. 마우스, 오른쪽 스틱, 드래그로 돌립니다. |

사다리, 움직이는 발판, 물, 물살은 코드 없이 됩니다. 깊은 물에서 3D 캐릭터는 헤엄칩니다.

## 코드로 읽고 조종하기

%%code 1%%

게임 코드로 조종할 캐릭터는 **Control**을 **Game code**로 두세요.

## 키, 컨트롤러, 터치

| | 키보드 | 컨트롤러 |
| --- | --- | --- |
| 이동 | W A S D, 화살표 | 왼쪽 스틱 |
| 둘러보기 | 마우스 | 오른쪽 스틱 |
| `Action::JUMP` | Space | 아래쪽 버튼 |
| `Action::ATTACK` | J, 마우스 왼쪽 버튼 | 왼쪽 버튼 |
| `Action::DODGE` | 왼쪽 Shift | 오른쪽 버튼 |
| `Action::INTERACT` | E | 위쪽 버튼 |
| `Action::GUARD` | L | 왼쪽 숄더 |
| `Action::AIM` | Q, 마우스 오른쪽 버튼 | 오른쪽 숄더 |
| `Action::MENU` | Escape | Start |
| `Action::INVENTORY` | I | Select |

`Action::new(slot)`으로 더 만들 수 있습니다. 어느 키가 무엇을 하는지는 `ActionMap`으로 바꿉니다.

%%code 2%%

휴대폰용으로는 **Create → Add touch controls**를 고릅니다. 스틱과 버튼은 평범한 화면 부품입니다. 옮기고, 색을 바꾸고, 휴대폰 비율에서 확인하세요. 엄지 두 개를 동시에 써도 됩니다.

## 진동

`ctx.feel(Feel::Heavy)`는 휴대폰을 진동시키고, 컨트롤러를 쓰고 있으면 컨트롤러도 진동시킵니다. `Select`, `Light`, `Medium`, `Heavy`, `Success`가 있습니다. 버튼마다 **Vibration**에서 따로 정할 수도 있습니다.

## 자동차

자동차 크기의 강체에 **Vehicle**을 추가합니다. 이름이 `Wheel 1`부터 `Wheel 4`까지인 자식 네 개가 구르고 방향을 바꿉니다. **Drive**, **Top speed**, **Grip**, **Spring travel**이 움직임을 정합니다. 점프 키는 핸드브레이크입니다.

%%code 3%%
