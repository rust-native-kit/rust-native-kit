<!-- english: 047db96bfa63 -->
# 첫 게임

Rust 1.97.1 이상이 필요합니다. Mac에는 Xcode를, Windows에는 Visual Studio의 C++ 빌드 도구를 설치하세요.

%%code 1%%

처음 실행할 때는 엔진을 컴파일하느라 몇 분 걸립니다. 그다음부터는 직접 쓴 코드만 다시 컴파일합니다. 창이 열리고 바닥과 캐릭터가 나타납니다. W, A, S, D로 걷고 Space로 점프합니다.

## 시작할 템플릿 고르기

| 명령 | 만들어지는 것 |
| --- | --- |
| `rnkit game init walk --dimension 3d --player` | 캐릭터, 바닥, 따라다니는 카메라 |
| `rnkit game init walk --dimension 3d --player --landscape` | 위 구성에 언덕, 풀, 호수 추가 |
| `rnkit game init hop --player` | 옆에서 보는 화면. 캐릭터가 달리고 점프하고 대시함 |
| `rnkit game init hop --player --tiles` | 위 구성에서 바닥을 타일로 직접 칠함 |
| `rnkit game init room --multiplayer` | 플레이어 둘, 함께 쓰는 규칙, 서버 |
| `rnkit game init empty` | 도형 하나만 있는 빈 프로젝트 |

`--player`에 `--touch`를 추가하면 화면에 스틱과 버튼이 생깁니다. `--hz 120`을 추가하면 규칙을 1초에 60번이 아니라 120번 계산합니다.

## 바꿔 보기

엔진의 편집기인 Studio에서 씬을 엽니다. Studio는 처음 실행할 때 설치됩니다.

%%code 2%%

1. 왼쪽 목록에서 **Player**를 고릅니다.
2. 오른쪽에서 **Jump height**를 바꾸고 Return을 누릅니다.
3. **Run game**을 누릅니다. 아직 저장하지 않았어도 바꾼 값이 게임에 반영됩니다.
4. **Stop game**을 누르고, 마음에 들면 **Save**를 누릅니다.

`--with-game`은 프로젝트의 Rust 코드를 컴파일해서 실행합니다. 믿을 수 없는 프로젝트를 열어 볼 때는 빼세요.

## 규칙 추가하기

게임 규칙은 `src/lib.rs`에 있습니다. `ProjectScene::update`는 게임 시계의 스텝마다 한 번 호출됩니다. 다음은 캐릭터가 발판에 서 있는 동안 문을 여는 코드입니다.

%%code 3%%

발판은 **Fixed**이면서 **Sensor**인 **Rigid body**입니다. 문에는 위로 움직이는 **Tween**이 있고 **Start playing**은 꺼져 있습니다.

오브젝트는 씬이 시작할 때 이름으로 한 번만 찾아 저장해 둡니다.

%%code 4%%

## 확인하기

%%code 5%%

창 없이 씬을 플레이합니다. 새 프로젝트에는 1초 동안 돌려 보는 테스트가 이미 있습니다. `--player`로 만들었다면 걷고, 돌아서고, 두 번 점프하는 테스트가 하나 더 있습니다.

## 배포하기

%%code 6%%

명령이 끝나면 만들어진 앱의 위치가 나옵니다. 휴대폰, 아이콘, 스토어는 [게임 출시하기](./release.md)에서 다룹니다.

## 문제가 생겼을 때

%%code 7%%

`FIX`는 어느 파일에서 무엇을 바꿔야 하는지 알려 줍니다. `NOTE`는 하지 않아도 되는 선택 사항입니다.
