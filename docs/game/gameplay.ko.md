# 7단계 게임 제작 기능

2026-12-31 설계 기준. [설계 순서](design.ko.md#진행-순서)와 [콘텐츠 계약](content.ko.md#5-게임-제작-기능-간-연결)을 따른다. 공개 진입점은 `rnkit_game`이다. 실행 결과는 아래 검증 기록에서 별도로 다룬다.

## 위치와 이동 경로

- 2D와 평면 지형에서는 `navigation::NavGrid`, `Pathfinder`, `FlowField`를 유지한다. 3D 지형은 `NavMesh::bake`로 y축이 위인 삼각형 표면을 구성한다. 실제 보행 영역을 제공하는 메시를 입력한다. 바닥이 없는 공간을 채우거나 임의의 벽을 통과 가능한 지면으로 바꾸지 않는다.
- 입력은 월드 좌표의 정점과 세 인덱스의 목록이다. 모든 인덱스와 수치, 개수, 경사 설정을 검사한다. 중복 위치의 정점은 결합하고 허용 경사 밖의 면은 제외한다. 한 변을 세 면 이상이 공유하거나 같은 쪽을 겹쳐 연결하면 오류를 반환한다. 경사 위의 높이와 층을 보존한다. 선택적 격자 스냅은 실제로 같은 가장자리가 되도록 저장 위치까지 일치시킨다.
- 구조는 베이크 후 여러 게임 개체가 공유한다. 위치 질의는 공간 인덱스로 후보를 줄이고 삼각형 내부의 높이를 보간한다. 검색은 기본적으로 지정한 높이 허용 범위 안에서 가장 가까운 층을 사용한다. 면 비용은 양수, 차단은 0이다. 장애물 변경은 베이크한 구조를 다시 만들지 않는다. 경로에는 해당 지도와 변경 버전을 확인하는 방법이 필요하다.
- 경로 요청별로 방문 한도, 허용 높이, 필요한 통로 너비를 지정한다. 실패 이유를 시작·도착 영역, 단절, 예산 소진으로 구분한다. 경로는 A*로 선택한 삼각형 통로 내부에서 꺾이는 지점을 줄이고 경사 변화 지점에서 높이를 보존한다. 위치 보정과 실제 이동 허용 여부는 물리 제어기가 최종 판정한다. 너비 검사는 벽과의 모든 충돌을 보장하는 반지름 검사가 아니다.
- 검증은 단일 평면, 계단식 경사, 겹친 층, 연결되지 않은 섬, 우회, 차단·비용 변경, 잘못된 입력, 예산 소진과 재검색을 포함한다. 큰 지도에서 질의할 때 매번 지도 전체를 초기화하지 않고 검색 버퍼를 재사용한다.

## 판단과 입력

게임의 `ai::Agent`와 전술 설정을 유지한다. 복합 행동은 여러 개체가 공유하는 행동 트리와 개체별 실행 상태로 구분한다. 조건, 행동, 순차 실행, 우선순위 선택, 시간 제한 및 취소를 고정 틱으로 처리한다. 상태를 중단할 때 진행 중인 행동을 취소하고 다음 개체나 다시 시작한 게임에 이전 타이머가 남지 않아야 한다. 트리가 직접 물리 월드를 변경하지 않도록 게임이 제공한 동작을 호출한다.

## 효과와 게임 안의 UI

파티클은 별도 난수와 한도가 있는 풀을 사용한다. 방출, 위치와 속도 분포, 수명에 따른 크기·색상 변화를 설정으로 조절한다. 예산 초과나 비표시 상태가 전투에 영향을 주지 않아야 한다. 제작자가 같은 문서에서 설정을 조절하고 다시 열어 확인할 수 있어야 한다.

게임 안의 HUD는 네이티브 화면의 레이아웃과 분리한다. 안전 영역, 기준 화면, 계층, 영역 자르기, 그리기 순서와 적중 순서를 일치시킨다. 하나의 터치가 겹치는 버튼 두 개를 동시에 누르지 않아야 한다. 여러 손가락, 비활성화, 화면 회전, 손을 떼기 전 위젯 삭제, 키보드 이동과 선택을 검증한다.

## 씬 이펙트의 데이터 계약

공개 타입은 `rnkit_game::particles::Effect`와 `EffectPlayer`다. 효과는 월드 좌표에서 시뮬레이션하며 노드의 위치와 방향을 방출 시점에 적용한다. 노드 배율은 초기 발사 영역에만 영향을 준다. 이미 방출한 입자가 움직이는 발사 원점으로 다시 끌려가지 않는다. 속도와 크기는 월드 단위다. XY 평면 부채꼴과 3차원 원뿔을 구분하고 고정 틱에서 수명을 갱신한다. 시작 효과는 한 번, 초당 방출량은 분수 잔량을 유지한다. 허용량을 넘은 입자는 즉시 버리고 다음 틱에 몰아서 방출하지 않는다.

각 발생기는 최대 4,096개, 문서 하나는 총 16,384개와 발생기 256개까지다. 틀린 필드와 한도 초과는 문서에 원자적으로 적용하기 전에 거부한다. 런타임에 장면마다 풀과 난수를 새로 보유한다. 직렬화한 설정에 런타임 월드나 GPU 핸들을 넣지 않는다. 같은 효과를 원래 시드로 다시 시작할 수 있어야 한다.

`rnkit-particles`는 기존의 `Vec3`와 같은 버전의 glam, 데이터 직렬화용 serde에만 의존한다. 씬 검사기가 뷰·렌더러 없이 이 타입을 검증하고 2D와 3D 표시 계층은 별도로 그린다. 일반적인 RNKit 레이아웃은 영향을 받지 않는다.

## HUD의 편집·실행 계약

게임뷰 자체의 크기는 계속 RNKit이 배정한다. 그 안에서 동작하는 `rnkit_game::ui::Widget`은 프로젝트 문서의 `rnkit.widget` 속성이다. `rnkit-game-ui`는 데이터 정의와 검증만 쓰는 경우 기본 기능을 끌 수 있다. 이 구성에서 씬 검사기는 Bevy와 터치 호스트를 불러오지 않는다. SDK의 `rnkit-game`과 호스트는 기본 컨트롤과 실행 기능을 켠다. 화면 내부의 앵커와 단순 가로·세로 정렬에는 현재의 논리 좌표와 안전 여백을 쓴다.

- 위젯이 붙은 가장 가까운 선조를 화면 부모로 한다. 중간의 씬 그룹은 계층 표시 여부에만 영향을 준다. 월드 좌표, 카메라 이동과 HUD 배치는 독립적이다.
- 앵커, 피벗, 부모 길이에 곱하는 비율, 점 단위의 오프셋과 크기로 사각형을 구한다. 비율이 1이고 크기가 -20이면 부모보다 20점 작다. 자식은 부모의 패딩을 제외한 영역에 배치한다. 가로·세로 정렬은 같은 부모에서 지정한 순서로 배치한다. 깊은 트리의 순서가 형제 사이에 끼어들지 않는다.
- 버튼을 누르는 순간 포인터 소유권을 부여하고 해당 손가락이 같은 버튼 위에서 끝났을 때 클릭을 전달한다. 손가락을 옮겨 다른 버튼 위에서 놓아도 그 버튼이 눌리지 않는다. 한 액션에 여러 손가락이 닿아도 마지막 하나가 끝나야 뗌을 전달한다. 캡처한 포인터에 대해서만 후속 이동과 종료를 소비한다.
- 같은 틱의 누름과 뗌, 클릭과 취소를 구분한다. 키보드 선택도 같은 액션 상태와 클릭 규칙을 공유한다. 앱이 다시 활성화되거나 안전 영역이 변하거나 트리를 교체하면 진행 중인 입력을 취소한다. 숨김·비활성화된 서브트리는 포커스 대상에서 제외한다.
- 한 문서의 UI는 최대 1,024개, 캡처는 포인터 32개와 키보드 1개다. 입력 기록은 한 틱에 256개까지 저장하며 누락을 계수한다. 이벤트 한도를 넘어도 캡처 해제와 액션 상태 갱신은 계속한다.

## 여러 줄 글자

대화창이나 설명처럼 긴 글은 **Widget → Several lines**를 켠다. 칸의 너비에서 줄을 바꾸고, 높이를 넘으면 전체가 들어갈 때까지 글자를 줄인다. 꺼 두면 전처럼 한 줄에 맞춰 작아진다.

- **Align text**로 왼쪽, 가운데, 오른쪽을 고른다. 위아래로는 항상 가운데다.
- 원하는 곳에서 줄을 바꾸려면 Caption에 `\n`을 적는다. 코드에서는 `"하나\n둘"`처럼 넣는다. 최대 2,048바이트이며 한글로 약 680자다.
- 한글과 일본어는 단어 중간에서도 줄이 바뀔 수 있다. 문장 일부만 색을 바꾸는 기능은 없다.
- 직접 그릴 때는 `canvas.text(..).wrapped(240.0).align(Justify::Left)`를 쓴다. 위치는 글상자의 가운데다.

## 한글과 프로젝트 글꼴

내장 글꼴에는 영문과 숫자만 있다. 한글, 가나, 한자처럼 없는 글자는 기기에 설치된 글꼴로 그린다. 기기마다 모양과 폭이 조금 다를 수 있다.

모든 기기에서 같은 모양을 쓰려면 `.ttf`나 `.otf` 파일을 프로젝트에 넣고 `assets.json`에 ID `font`로 등록한다.

```json
{"id": "font", "source": "fonts/game.ttf", "kind": "font"}
```

새 템플릿은 개발 실행과 패키지에서 이 글꼴을 읽는다. 글꼴에 없는 글자는 여전히 기기 글꼴로 채운다. 직접 만든 앱은 `GameScene::install`에서 `streaming::project_font`나 `sprites::use_font`를 부른다. 배포할 때 글꼴의 앱 포함 라이선스를 확인한다.

## 긴 목록을 스크롤하기

인벤토리, 설정, 순위표처럼 화면보다 긴 목록은 패널로 만든다. 패널의 **Arrange children**을 **column** 또는 **row**로 두고 **Scroll children**을 켠다. 자식의 크기를 합쳐 넘칠 때만 움직이고 막대가 나타난다.

- 손가락이 목록 방향으로 8pt 넘게 움직이면 버튼 누름을 취소하고 목록을 옮긴다. 그보다 짧으면 그대로 누름이다. 놓으면 관성으로 더 가다가 멈추고, 끝에서는 튕기지 않고 선다. 움직이는 목록을 짚으면 버튼을 누르지 않고 멈추기만 한다.
- 마우스 휠은 포커스가 있는 목록, 없으면 가장 위에 있는 목록을 움직인다. 키보드와 게임패드로 가려진 항목에 가면 목록이 따라 움직인다.
- 코드에서는 `player.ui().scroll_offset(id)`로 읽고 `player.ui_mut().set_scroll(id, 0.0)`으로 옮긴다. 단위는 화면 배율과 무관한 포인트다. 목록 내용을 바꾸면 처음으로 되돌리는 데 쓴다.
- 글자는 잘라서 그릴 수 없으므로 한 줄이 온전히 들어올 때 나타난다. 예전 씬에는 이 설정이 없으며 그대로 열린다.

`Actions::scroll`은 휠 한 칸을 1로 센다. 트랙패드는 40pt마다 1이다.

## 대화, 아이템, 퀘스트

글 파일 하나에 적는다. 여러 파일로 나눠도 하나처럼 쓴다.

```text
item herb "약초"
  icon herb_green
  stack 20

quest herbs "약초 모으기"
  need herb 3
  give gold 50

talk elder
  if herbs.ready
    촌장: 정말 고맙네!
    finish herbs
    : 금화 {gold}개를 가졌다.
    end
  촌장: 약초 [#ffd24a]세 개[/]만 구해 주겠나?
  > 네, 해 볼게요.
    start herbs
  > [gold >= 10] 돈으로 드릴게요.
    take gold 10
  > 다음에요.
    촌장: 아쉽군.
```

1. 파일을 `assets.json`에 `{"id":"story.village","kind":"story","source":"story/village.story"}`로 등록한다.
2. Studio에서 **Add dialogue panel**을 실행하면 대화 창이 생긴다. 모양은 자유롭게 바꿔도 된다. 안에 든 `Line`, `Speaker`, `Choice 1`… 의 이름만 그대로 둔다. 창 이름은 `Dialogue`다.
3. 말을 걸 개체에 **Talker**를 붙이고 **Talk**에 `elder`를 적는다. **Begins**는 상호작용 키를 누를 때(`interact`)와 가까이 갔을 때(`near`) 중 고른다.

새로 만든 프로젝트는 여기까지 하면 코드 없이 대화가 된다. 대화하는 동안 주인공은 멈춰 선다.

| 줄 | 하는 일 |
|---|---|
| `이름: 말` / `: 말` | 말한다. 이름이 비면 이름 칸을 숨긴다 |
| `> 말` / `> [조건] 말` | 고를 것. 조건이 맞지 않으면 누를 수 없다 |
| `if 조건` / `else` | 쉼표로 여러 조건을 적으면 모두 맞아야 한다 |
| `give`·`take`·`set 이름 수` | 아이템이나 숫자를 바꾼다. 0보다 작아지지 않는다 |
| `start`·`finish 퀘스트` | 시작하고 끝낸다. 끝낼 때 필요한 아이템을 거두고 보상을 준다. 퀘스트에 `keep`을 적으면 거두지 않는다 |
| `tell 말` | 게임 코드의 `told`로 보낸다 |
| `talk 이름` / `end` | 다른 대화로 가거나 끝낸다 |

조건은 `gold >= 10`, `herb`(1개 이상), `not herb`, `herbs.active`·`herbs.ready`·`herbs.done`이다. 틀리면 실행 전에 파일과 줄 번호로 알려 준다.

- **저장.** `Progress`(가방, 숫자, 퀘스트)를 게임의 저장 데이터에 넣는다. 대화 도중이라면 `TalkBox::talk`도 함께 넣고 `resume`으로 잇는다.
- **가방.** `progress.add(&book.story, "herb", 3)`은 들어가지 못한 개수를 돌려준다. `carry`는 칸을 옮기고 합친다.
- **번역.** `{"약초": "Herb"}`처럼 적은 문장을 열쇠로 쓴다. `{"id":"texts.en","kind":"texts","source":"story/en.json"}`로 등록하고 `book.speak("en")`을 부른다. 번역이 없는 문장은 적은 그대로 나온다. `book.texts().template(&book.story)`가 번역가에게 줄 파일을 만든다.
- 아직 없는 것: Studio 안에서 이야기 글 편집.

### 가방 화면

Studio에서 **Add bag panel**을 실행하면 24칸 가방이 생긴다. 새 프로젝트는 `I` 키나 이름이 `Open bag`인 버튼으로 연다. 아이템의 `icon` 그림과 개수가 나오고, 그림이 없으면 이름이 나온다. 칸 사이로 끌어 옮기고 같은 것은 합친다. 칸을 눌렀을 때 할 일은 `BagEvent::Pressed`에 적는다. 다른 위젯(상점, 쓰레기통)에 놓으면 `BagEvent::GivenTo`가 온다.

## 컷신

개체에 **Cutscene**을 붙이고 시각과 할 일을 한 줄씩 적는다. 카메라 자리는 씬에 놓은 개체의 위치와 방향이다.

```text
0   camera "Shot 1"
1   camera "Shot 2" look Hero over 3
2   move Door 0,3,0 over 1
2   animate Guard wave
3   talk elder
4   follow over 1
5   end
```

`camera`(뒤에 `look 개체`, `zoom 수`, `over 초`), `follow`(게임 카메라로), `move`·`turn 개체 x,y,z`, `animate 개체 신호`, `show`·`hide 개체`, `talk`, `tell`, `end`를 쓴다. `over` 뒤에 `linear`, `in`, `out`을 적으면 속도가 달라진다.

- **Begin with the scene**을 켜면 씬과 함께 시작한다. 코드에서는 `player.play_cutscene(id)`를 부른다.
- `talk` 동안은 시간이 멈춘다. 재생 중에는 주인공이 움직이지 않는다.
- 새 프로젝트는 메뉴 키로 건너뛴다. 건너뛰면 남은 일이 한 번에 끝나 끝까지 본 것과 같은 상태가 된다.

## 1인칭과 시점 돌리기

3D 캐릭터의 **View**를 `first_person`으로 바꾸면 눈 위치에서 본다. **Look speed**는 마우스 1포인트에 도는 각도이고 0이면 돌지 않는다. 오른쪽 스틱과, 화면 오른쪽에서 시작한 드래그로도 돈다. 1인칭에서는 창을 한 번 누르면 마우스가 숨고 Esc로 돌아온다. 앱 안에 넣은 화면에서는 마우스를 숨기지 않는다.

## 맵 자동 생성과 주사위

```rust
let plan = Plan::rooms(seed, [64, 48], Rooms::default())?; // 동굴은 Plan::caves
player.edit_tiles(walls, |map| lay_plan(map, &plan, [0, 0], 1, None))?;
let enemies = plan.spots(&mut Dice::new(seed), 8, 6);
```

같은 씨앗이면 모든 기기에서 같은 맵이다. 열린 칸은 모두 이어져 있고 `start`와 `end`는 가장 멀리 떨어진 두 곳이다. `Dice::weighted`는 확률이 다른 보상을 뽑는다. `Dice`는 저장할 수 있다.

## 2D 뼈대 애니메이션

몸 조각 그림을 부모·자식 개체로 놓고(예: `Body` 아래 `Arm L`, `Leg L`), 맨 위 개체에 **Puppet**을 붙인다. 동작마다 조각의 값을 시각별로 적는다.

```text
clip walk 0.7 loop
"Leg L" turn 0:25 0.35:-25 0.7:25
Body move 0:0,0 0.35:0,0.05 0.7:0,0
clip hit 0.2
"Arm L" turn 0:0 0.1:80 0.2:0
```

`turn`은 각도, `move`는 거리, `size`는 배율이고 모두 씬에 놓은 모양에 더해진다. 캐릭터 아래에 두면 `idle`, `walk`, `jump`, `fall`, `climb`, `swim`을 상태에 맞춰 고르고 왼쪽으로 갈 때 뒤집는다. 코드에서는 `player.play_puppet(id, "hit")`을 부른다.

## 자동차

차 크기의 3D 강체(**Dynamic**)에 **Vehicle**을 붙인다. 앞은 −Z 방향이다. 아래에 `Wheel 1`~`Wheel 4`(앞 왼쪽, 앞 오른쪽, 뒤 왼쪽, 뒤 오른쪽)라는 개체를 두면 바퀴가 돌고 꺾인다. 앞뒤 입력은 가속과 제동·후진, 좌우는 핸들, 점프 키는 손 브레이크다. 모퉁이에서는 바퀴가 가리키는 만큼만 돌도록 차를 잡아 주고, 손 브레이크를 당기는 동안에는 잡지 않아 뒤가 미끄러진다. **Grip**이 1보다 작으면 덜 잡아 준다. 속도와 바퀴 상태(미끄러짐 포함)는 `player.vehicle(id)`로 읽고, 다른 차는 `queue_vehicle`로 몬다.

## 유닛 여러 개 조종하기

`rnkit_game::ai::crowd`에 있다. `Selection`은 클릭과 드래그 상자로 고르고, `formation`은 목적지에 설 자리를 나누고, `Crowd::step`은 서로 피하며 걷게 한다. 벽을 피하는 길은 기존 길 찾기로 구해 다음 모퉁이를 `goal`로 준다.

## 음악 박자

`rnkit_game::audio`의 `Beat`는 시각과 박자를 바꾸고, `SongClock`은 들리는 소리에 맞춘 고른 시계다. `Lane::press`가 `Perfect`, `Good`, `Miss`를 정한다. 소리가 늦게 들리는 기기를 위해 `delay`를 플레이어가 맞추게 한다.

## 업적과 점수판

이야기 파일에 적는다.

```text
achievement rich "부자"
  about "금화 100개를 모았다."
  need gold 100
```

`progress.new_achievements(&book.story)`가 새로 이룬 것을 한 번만 알려 준다. `Scores::highest(10)`과 `Scores::lowest(10)`은 이 기기의 가장 좋은 기록이다. Game Center와 Google Play 연결은 아래 순위표를 본다.

## 게임 컨트롤러

연결하면 바로 쓸 수 있다. 버튼 배치는 `Controls`에서 바꾼다.

| 기기 | 컨트롤러 | 컨트롤러 진동 | 기기 진동(`ctx.feel`) |
|---|---|---|---|
| iPhone, iPad | 된다 | 된다 | 된다 |
| Android | 된다 | 된다(실제 컨트롤러로 확인 전) | 된다 |
| Windows, Linux | 된다 | 된다 | 없음 |
| Mac | 된다 | 된다(실제 컨트롤러로 확인 전) | 없음 |

## 순위표와 업적

[rnkit-scores](../guide/scores.md)가 Game Center와 Google Play Games에 점수와 업적을 보낸다. 로그인하지 않은 사람에게는 오류만 돌아오고 게임은 그대로 진행된다.

```rust
// 게임을 켤 때
let mut sign = Later::new(rnkit_scores::sign_in());
// update에서
if let Some(answer) = sign.take() { /* 대답이 왔다 */ }
```

`Later`는 오래 걸리는 일을 게임을 멈추지 않고 기다린다. 결제, 순위표, 서버 요청에 모두 쓴다. 버리면 일도 멈춘다.

| | RNKit 앱 안의 게임 | 게임 하나로 된 앱(`rnkit game build`) |
|---|---|---|
| iPhone, Mac | 된다 | 된다 |
| Android | 된다 | 된다 |
| Windows | 결제만 된다 | 결제만 된다 |

## 결제

이야기 파일에 상품을 적는다. 이름은 스토어에 등록한 상품 ID다.

```text
product com.example.game.gems_100 "보석 100개"
  give gem 100
product com.example.game.no_ads "광고 제거"
  keep
```

실제 결제는 [rnkit-store](../../crates/rnkit-store/README.md)가 한다. 앱을 켤 때 RNKit 화면에서는 `listen`을 걸고, 게임 하나로 된 앱에서는 `rnkit_store::updates()`를 만들어 `update`마다 `next()`로 꺼낸다. 들어온 구매마다 다음 순서로 처리한다.

1. `purchase.pending`이면 아직 주지 않는다.
2. `progress.deliver(&book.story, &purchase.product, &purchase.id)`를 부른다. 같은 구매를 두 번 들어도 한 번만 준다.
3. `Now`나 `Before`면 **저장을 마친 뒤** `finish`(되풀이해서 사는 것은 `consume`)를 부른다. `NoRoom`과 `Unknown`이면 부르지 않는다.

`progress.owns("…no_ads")`로 산 것을 확인한다. 값비싼 상품은 서버에서 `proof`를 검사한다.

## 스토어에 올릴 빌드

`game.json`에 적는다.

```json
"icon": "icon.png", "release": "1.2.0", "build": 7, "orientation": "portrait"
```

- **icon**은 1024×1024 PNG이고 투명하면 안 된다. iOS, Mac과 Android에서 쓴다.
- **build**는 올릴 때마다 키운다. **orientation**은 `landscape`(기본), `portrait`, `any`다.
- iOS 앱에는 개인정보 파일(`PrivacyInfo.xcprivacy`)이 들어간다. 데이터를 모으면 프로젝트에 같은 이름의 파일을 두어 바꾼다.
- **Android**: `game.json`에 `"android": {}`가 있으면 게임 화면 하나만 보여 주는 RNKit 앱으로 포장한다. 새 프로젝트에는 들어 있다. 결제, 순위표, 컨트롤러, 진동이 여기서 된다. 안에는 `[package.metadata.rnkit.android]`와 같은 설정을 적는다. 이 칸이 없으면 예전처럼 가장 작은 앱으로 포장하고 네 기능은 쓸 수 없다.
- **Google Play에 올리려면** `"android": {"signing": {"keystore": "up.jks", "alias": "up"}}`를 적고, `RNKIT_ANDROID_STORE_PASSWORD`와 `RNKIT_ANDROID_KEY_PASSWORD`에 비밀번호를 넣고 `rnkit game build --target android`를 부른다. 서명한 `.aab`가 나온다. 열쇠를 적지 않으면 기기에서 시험하는 `.apk`가 나온다.
- 배포용 인증서와 프로파일로 서명하면 `.ipa`도 만든다. `IOS_SIGN_IDENTITY`, `IOS_PROFILE`, `IOS_ENTITLEMENTS`를 쓴다.

## 꺼 둔 동안의 시간

저장 데이터에 `Away`를 넣는다. 저장할 때 `leave()`, 시작할 때 `come_back()`을 부르면 지난 시간을 한 번만 돌려준다. 가장 긴 시간을 정할 수 있고, 기기 시계를 뒤로 돌려도 같은 시간을 두 번 주지 않는다.

## 끌어다 놓기

카드, 가방 속 아이템, 퍼즐 조각에 쓴다. 손가락과 마우스로 끈다.

1. 끌 위젯의 **Carry as**에 이름표를 적는다. 예: `card`.
2. 놓을 위젯의 **Accepts**에 받을 이름표를 적는다. 여러 개면 쉼표로 나눈다. 예: `card, token`.
3. 게임 코드에서 놓은 것을 읽어 옮긴다.

```rust
if let Some((card, place)) = self.player.ui().dropped()
    && self.player.ui().inside(place).next().is_none()
{
    self.player.ui_mut().put(card, place)?;
}
```

- 끄는 동안 안에 든 것까지 맨 위에 그려지고, 받을 수 있는 자리는 테두리가 밝아진다.
- 받지 않는 곳에 놓거나 화면이 돌아가면 제자리로 돌아간다. 게임이 `put`을 부르지 않아도 돌아간다.
- 버튼에도 쓸 수 있다. 짧게 누르면 클릭이고 6포인트 넘게 끌면 옮기기다.
- 스크롤되는 목록 안에서는 목록 방향으로 밀면 스크롤, 옆으로 끌면 옮기기다.
- 끄는 중인 것은 `ui().drags()`, 이번 틱에 놓은 것 전부는 `ui().drops()`로 읽는다.
- 키보드와 게임패드로는 끌 수 없다. 누르기로도 할 수 있는 방법을 함께 만든다.

## 위젯에 그림 넣기

Project에서 그림을 고르고 버튼이나 패널을 선택한 뒤 **Assign**을 누른다. 비율을 지켜 위젯 안에 가장 크게 그린다. **Padding**으로 여백을, 그림의 **Columns**·**Rows**로 시트의 칸을 정한다. 캡션은 그림 위에 그려지므로 필요 없으면 비운다.

## 글자 일부의 색

캡션에 `금화 [#ffd24a]250개[/]를 얻었다`처럼 적는다. `[#rrggbb]`부터 `[/]`까지 그 색이 된다. `set_label`로 바꾼 글자에도 쓸 수 있다. 형식이 틀린 괄호는 적은 그대로 나온다.

## 진동

버튼이나 끌 수 있는 위젯은 **Vibration**에서 고르면 누르거나 들 때 울린다. 코드에서는 한 줄이다.

```rust
ctx.feel(Feel::Heavy);
```

`Select`, `Light`, `Medium`, `Heavy`, `Success`, `Warning`, `Failure`가 있다. 한 화면에 여러 번 부르면 가장 센 것 하나만 울린다. iPhone은 진동을, 마지막으로 게임패드를 썼으면 그 패드를 울린다. Mac의 게임패드와 Android는 아직 울리지 않는다.

## Studio에서 버튼 하나로 시작하기

1. `rnkit game init --dimension 2d workshop`으로 빈 프로젝트를 만든다. 3D라면 `--dimension 3d`를 쓴다. `rnkit game studio --project workshop`에서 편집한다.
2. 왼쪽 **Create**를 열고 **Add HUD button**을 선택한다. 새 노드의 이름은 `Interact`다. 화면 아래쪽에 생긴 버튼을 드래그해 옮기거나 오른쪽 아래 손잡이를 잡아 크기를 조절한다. **Apply**와 **Save**로 속성과 문서를 저장한다.
3. 프로젝트의 `src/lib.rs`를 연다. `ProjectScene`에 `start: WidgetId,` 필드를 선언한다. `from_document`에서 `player`를 만든 뒤 `let start = player.button("Interact")?;`를 추가하고 `Self` 초기화 목록에 `start,`를 넣는다.
4. 생성된 `update`의 `self.player.step_context(ctx);` 다음에 아래 코드를 넣는다. `step_context`는 게임 시뮬레이션도 한 틱 진행한다. 같은 틱에 `step`을 또 호출하면 시간이 두 번 진행된다.

```rust
if self.player.ui().clicked(self.start) {
    if let Err(error) = self.player.ui_mut().set_label(self.start, "Started") {
        eprintln!("{error}");
    }
    ctx.emit(());
}
```

5. 신뢰하는 프로젝트에서 `rnkit game studio --project workshop --with-game --play`로 앱의 실제 코드를 실행한다. 버튼을 한 번 누르면 문구가 바뀌고 이벤트 수가 하나 증가한다. 실행을 중지하고 편집으로 돌아가면 원래 문구가 보인다. Rust 코드를 바꾼 경우 명령을 다시 실행한다.
6. 생성된 3D 앱을 Cargo에서 단독 실행할 때는 `cargo run --manifest-path workshop/Cargo.toml --profile play --features scene-ui`를 쓴다. Studio의 프로젝트 실행은 새 프로젝트가 선언한 `scene-ui`를 켠다. `rnkit game build`는 컴파일한 씬 또는 프리팹에 HUD가 있을 때 해당 기능을 켠다. 이전 템플릿은 자동으로 덮어쓰지 않는다. 기존 3D 앱은 `rnkit-game/2d`를 켜고 `GameScene`에 `CANVAS = true`, `OVERLAY = true`와 `present`의 `self.player.draw_ui(canvas);`를 추가한다.

이름 조회는 씬 트리의 노드 이름을 기준으로 한다. 표시 문구는 번역하거나 게임 도중 변경할 수 있다. 중복 이름 또는 잘못된 역할을 시작 단계에서 알려 준다. 새로 불러온 씬에서는 ID도 다시 구한다. 별도의 숫자 슬롯을 지정하지 않고 개별 버튼의 클릭을 읽을 수 있다. `actions().held(Action::INTERACT)`처럼 여러 버튼을 하나의 논리 입력으로 묶어도 된다.

**앵커와 패널.** 패널을 선택한 상태에서 HUD 버튼을 추가하면 패널의 자식이 된다. 기본 패널은 세로 정렬이다. 자유 배치하려면 패널의 `Arrange children`을 `overlay`로 바꾼다. `Advanced settings`에서 앵커·피벗·여백·색·테두리 곡률을 조절한다. 화면 좌표는 왼쪽 위가 원점이며 Y가 아래로 증가한다. 편집은 한 번의 드래그에 이력 한 건을 만든다. 손을 놓기 전에 취소하거나 기준 화면이 바뀌면 원래 위치로 돌아간다.

**직접 입력을 처리하려면.** `ScenePlayer::begin_ui`로 화면과 초기화 여부를 전달하고, `WidgetTree::pointer`가 거부한 입력만 월드나 카메라로 전달한다. `command(UiCommand::Next)`, `command(UiCommand::Activate(true))`와 `Activate(false)`로 포커스와 클릭을 만든다. 이후 `ScenePlayer::step`을 한 번 호출한다. 기본 `step_context`는 방향키와 이동 스틱의 방향 전환, 상호작용과 메뉴 액션을 사용한다. 게임별 키 충돌이나 HUD가 소모한 포인터를 월드에서 제외하는 동작은 직접 라우팅한다.

**정해진 모습 없이 그리려면.** `WidgetTree::views()`가 그리기 순서로 노드별 최종 영역과 클립, 포커스, 눌림을 반환한다. 기본 그리기는 단색 패널과 버튼·라벨·가로 게이지, 한 줄 문구를 지원한다. 잘리거나 상위 도형에 가려진 문구는 숨긴다. 다국어 글꼴 대체, 스크롤 목록과 복잡한 텍스트 편집은 별도 과제다.

### 창 없이 한 번 눌리는지 확인하기

위 예제의 `src/lib.rs` 맨 아래에 붙여 넣고 프로젝트 폴더에서 `rnkit game test`를 실행한다. `SceneTest`는 프로젝트의 `update`와 큐, 버튼 배치와 입력 판정을 그대로 사용한다.

```rust
#[test]
fn start_fires_once() {
    let mut game = SceneTest::new(ProjectScene::load().unwrap());
    game.step(Input::default()); // 먼저 HUD 위치를 계산한다.
    game.click_button("Interact", |scene| scene.player.ui()).unwrap();
    game.step(Input::default()); // 다음 틱에 중복 이벤트가 없는지도 본다.
    assert_eq!(game.take_events(), [()]);
    let scene = game.scene();
    assert_eq!(scene.player.ui().get(scene.start).unwrap().label, "Started");
}
```

화면을 바꿀 때는 `game.viewport(vec2(390., 844.), Insets { top: 47., bottom: 34., ..Default::default() }).unwrap();` 뒤에 한 틱을 진행한다. `click_button`은 화면에 보이는 부분의 가운데를 두 틱에 걸쳐 눌렀다 뗀다. 버튼이 가려지거나 비활성화됐을 때 입력을 보내지 않는다. 직접 좌표를 주려면 `game.tap(vec2(x, y))`를 사용한다. 이름은 버튼의 표시 문구가 아니라 Hierarchy에서 지정한 노드 이름이다. [검사 경계와 오류 처리](runtime.ko.md#창-없이-사용자의-게임을-검사하기)를 참고한다.

## 이펙트의 첫 실행

**Create → Add particle emitter**를 누른 뒤 **Play**로 확인한다. 새 발생기의 `Distribution`은 현재 2D·3D 보기에 맞춰 정해진다. 다른 모드로 보기를 전환해도 기존 발생기 설정은 유지한다. 시작 입자 수와 초당 개수, 수명, 속도와 색은 기본 속성에 있고 중력과 감속, 분포 각도, 난수 시드와 한도는 고급 설정에 있다. 색은 `#FF5C14`와 같은 여섯 자리 값이다.

일반 Rust 코드에서는 `Effect::default().play(42)?`로 별도 발생기를 만들고 틱에서 `step(dt, Some(world))`, 표시할 때 `samples(alpha)`를 쓴다. 씬에 붙인 발생기는 `ScenePlayer`가 갱신한다. 고정 틱 시스템에서 `SceneEmitter::trigger(24)`를 호출하면 그 틱의 최종 월드 위치에서 24개 방출을 요청한다. `particle_stats()`로 사용량과 초과분을 읽는다. 2D는 `draw_planar` 다음에 `lens.draw_particles(canvas, &player);`를 호출한다. 3D는 `SceneSource::scene_player`가 플레이어를 반환하는 장면을 하나의 카메라 정렬 메시로 그린다.

## 길찾기와 행동 트리를 붙이는 위치

- 월드를 불러올 때 `NavMesh::bake(&vertices, &triangles, BakeSettings::default())?`로 이동 가능한 표면을 준비한다. `NavQuery::default()`를 요청마다 다시 만들지 않고 재사용한다. `query.find(&mesh, start, goal)?.waypoints`로 이동할 월드 좌표를 얻는다. 요청별 비용과 경로 길이를 구별한다. [실행 가능한 예시](../../crates/rnkit-game-navigation/tests/walk.rs)에서 경사면, 여러 층, 막힌 길, 탐색 한도를 확인한다.
- `BehaviorTree::compile(root, nodes)?`로 공통 행동을 준비하고 개체마다 `tree.runner()`를 둔다. 고정 틱에서 `runner.tick(&mut context)`를 호출한다. 추적을 중지하거나 개체를 교체할 때 `cancel`로 실행 중인 동작을 정리한다. [실행 가능한 테스트](../../crates/rnkit-game-ai/tests/trees.rs)에 분기 중단과 반복 예가 있다.
- 시뮬레이션 코드는 `rnkit_game::navigation`과 `rnkit_game::ai`에서 가져온다. 씬에 저장하고 Studio에서 고치는 행동은 [Brain](studio.ko.md#적의-행동을-문장으로-정하기)을 쓴다. 3D 내비게이션 표면을 칠하는 도구는 아직 없다.

## HUD 레이아웃 성능 기준

1024개까지의 위젯을 지원한다. 레이아웃과 입력은 한 번 생성한 `WidgetTree`를 재사용한다. 크기와 안전 영역, 배치가 유지될 때 프레임마다 다시 정렬하지 않는다. 위치와 크기를 바꾸는 드래그, 안전 영역 변경과 레이블 변경은 별도로 측정한다.

- 글자는 원래 영역이 전부 보이고 더 앞에 그려지는 버튼·패널·미터와 겹치지 않을 때 표시한다. 레이블은 다른 레이블을 가리지 않는다. 테두리끼리 닿기만 하면 겹침이 아니다. 클립된 항목은 실제 보이는 영역만 가림에 참여한다.
- 단순한 레이아웃은 추가 저장 비용을 피한다. 많은 위젯에서는 겹칠 가능성이 있는 것부터 고르고 원래 좌표로 최종 판정한다. 모서리, 화면 비율, 쌓인 패널, 배율과 드래그 중의 입력 캡처가 달라지지 않아야 한다. 레이블이 비어 있는지 여부를 바꿔도 다른 노드의 기하·가림 여부는 변하지 않는다.

## 씬 순찰과 목표 추적

2026-12-31 구현 계약. 7단계의 게임 AI·길찾기를 9단계의 제작 도구에 연결한다. ScenePlayer의 기본 경로와 프로젝트 실행에서 같은 문서를 재생한다. 아래는 설계며 검증 결과는 진행 기록에 분리한다.

- `rnkit-game-navigation`은 기존 벡터 타입의 원본인 glam 0.33을 사용한다. `PatrolRoute`는 검증한 월드 위치와 각 지점에서 머무는 시간을 공유한다. `RouteFollower`는 한 개체의 다음 지점, 이동 방향과 남은 대기 시간을 소유한다. 일반적인 한 번 이동, 반복과 왕복을 지원한다. 이동 속도는 월드 단위/초이며 대기 시간은 초다. 경로 하나당 1~4096개 지점을 받는다. 한 틱에 여러 짧은 구간을 통과할 수 있다. 중복된 점이나 아주 빠른 반복이 한 틱을 독점하지 않게 최대 64회 도착 후 남은 시간은 버리고 예산 소진을 알려 준다.
- `rnkit.patrol`은 움직일 노드에 붙이는 설정이다. 경로 그룹과 선택한 관찰 대상은 일반 `$node` 링크다. 그룹 바로 아래의 `rnkit.waypoint`가 붙은 노드를 순서 값과 ID 순으로 방문한다. 월드 좌표는 로드할 때 확정하고 동일한 경로는 플레이어 안에서 공유한다. 처음부터 따라다니는 이동 목표는 매 틱 현재의 고정 위치를 사용한다. 경로와 관찰 대상 둘 다 없는 설정은 편집 중 정지 상태로 둘 수 있다. 자신이나 자기 아래의 그룹과 관찰 대상, 잘못된 수치·참조, 지점이 없는 연결은 원인과 함께 거부한다. 한 씬의 순찰 개체 수는 4096개로 제한한다.
- `xy`와 `xz`는 깊이 또는 높이를 보존한다. `xyz`는 세 축을 모두 이동한다. 고정 틱에서 게임이 예약한 포즈를 반영한 뒤 모든 개체가 같은 위치 표본으로 판단한다. 부모의 이동·회전·비균등 배율을 고려해 월드 이동량을 로컬로 변환한다. 이동은 내장 속도와 물리 시스템 전에 적용한다. 내장 직선 이동은 벽을 자동으로 피하지 않는다. 게임이 물리와 길찾기를 담당할 때는 의도만 꺼내 캐릭터 컨트롤러에 넘길 수 있어야 한다. 실제로 도착하기 전에는 다음 지점으로 건너뛰지 않는다.
- `ai::Agent`는 관찰 대상을 발견하면 순찰 위치를 기억하고 추적·공격 준비·공격·회복을 거친다. 목표를 놓치면 마지막 위치로 추적한 뒤 이탈 지점에 돌아가 이어 간다. 타격 여부와 피해량은 프로젝트가 결정한다. 보이지 않는 대상과 제거된 대상은 새 관측을 만들지 않는다. 게임은 진행 상태와 공격 시작을 고정 틱마다 읽는다. 중지하고 재생하면 새 상태로 시작한다. 문서에 타이머나 ECS 엔티티 번호를 저장하지 않는다.
- Studio는 하나의 실행 취소로 되돌릴 수 있게 순찰 개체와 경로를 생성한다. 경유점은 기존 이동 도구와 Inspector로 편집한다. 편집 중에만 방향과 경유 지점을 표시한다. 이름 변경, 복제, 저장·복구, 프리팹 인스턴스, 대기와 추적 중 재시작, 다른 고정 주기, 수백 개체와 순찰 없는 장면의 비용을 검사한다.

### 순찰을 게임 코드에 연결하기

[Studio에서 경로를 만든 뒤](studio.ko.md#씬에서-순찰-경로-만들기) 기본 이동·대기·왕복은 `Play`, `rnkit game run`과 번들에서 바로 동작한다. 표준 프로젝트에 공격 판정을 연결하려면 `ProjectScene`에 `agent: NodeId,`를 넣는다. `from_document`에서 `let agent = doc.find("Agent")?;`로 한 번 찾고 `Self`를 만들 때 `agent,`를 추가한다. 같은 이름이 여러 개면 Studio의 **Copy Rust**가 출력한 경로나 ID를 사용한다.

`update`의 기존 `self.player.step_context(ctx);` 바로 뒤에서 이번 틱의 결과를 읽는다. 기본 템플릿의 이벤트 타입이 `()`일 때 다음처럼 공격 시작을 알릴 수 있다.

```rust
if let Some(patrol) = self.player.patrol(self.agent) {
    let intent = patrol.intent();
    if intent.attack {
        ctx.emit(());
    }
}
```

- `intent.attack`은 공격 시작 틱에만 참이다. `intent.behavior`는 현재 단계다. `intent.waypoint`는 다음 지점, `intent.arrived`는 이번 틱의 마지막 도착 지점이다. 한 틱에 여러 지점을 지났다면 `intent.arrivals`에서 건수를 확인한다.
- **Direct**는 이미 이동했다. **Game code**(`PatrolDrive::Intent`)에서는 `intent.offset`을 월드 좌표로 물리 컨트롤러에 넘기고 실제로 이동한 위치를 반영한다. 벽에 막히면 다음 경유점으로 넘어가지 않는다. `move_by`는 부모 기준 이동이므로 부모의 회전과 배율이 있다면 좌표를 변환해야 한다.
- 틱을 진행하기 전에 `self.player.patrol_mut(self.agent)`로 제어한다. `enabled = false`는 순찰과 판단 타이머를 멈추고, `sight = false`는 벽에 가려진 표적의 새 관측을 끊는다. `Memory (s)` 동안의 추적은 계속될 수 있다. 경로 자체는 초기 씬에서 읽으며 실행 중 경유점을 움직이는 경우 경로가 자동 재계산되지는 않는다.

## 씬 가상 스틱과 터치 조작

2026-12-31 10:43 KST 설계. 7단계 HUD와 9단계 편집 도구를 연결한다. 모바일 기기에서 한 손으로 이동하며 다른 손으로 점프할 수 있어야 한다. 일반 RNKit 앱과 게임뷰의 바깥 레이아웃은 바뀌지 않는다.

- 공개 `WidgetKind`에 `Stick`을 추가한다. 기존 문서는 그대로 읽는다. 외부 Rust 코드의 전체 열거 `match`에는 새 분기가 필요하다. 구버전 엔진은 스틱이 있는 새 문서를 읽지 못한다.
- 스틱은 보이는 직사각형과 둥근 모서리 규칙을 따른다. 누를 때 원점은 컨트롤 중심, 반경은 짧은 변의 절반이다. 안쪽 12%는 중립, 바깥은 길이 1까지 연속 보간한다. 화면 오른쪽과 아래가 양수다. 캡처 후 영역 밖으로 나가도 끊기지 않는다. 스틱은 클릭, 키보드 포커스, 버튼 액션을 만들지 않는다. 같은 스틱의 첫 포인터만 방향을 소유한다.
- `WidgetTree::stick(id)`는 잡고 있을 때 방향을 돌려준다. 표준 캐릭터는 먼저 잡은 스틱의 방향을 사용한다. 버튼은 슬롯 0을 점프, 2를 대시로 사용한다. 입력 장치와 포인터를 함께 쓸 때 중립 스틱이 키보드 이동을 막지 않도록 한다. HUD가 받은 입력은 일반 게임의 탭 영역에 전달되지 않는다.
- 재생 종료, 안전 영역 변경, 화면 전환, 비활성화, 트리 교체와 포인터 취소 시 방향을 해제한다. 최대 캡처와 이벤트 수는 기존 HUD와 같다. Studio의 120Hz 입력과 60Hz 플레이 사이의 짧은 버튼 눌림도 다음 게임 틱에 한 번 전달한다.
- `Add touch controls`는 플레이어의 이동 모드에 필요한 컨트롤만 만들고 한 번의 실행 취소로 되돌린다. 빈 씬에는 플레이어를 먼저 넣을 수 있도록 안내한다. 새 프로젝트는 `--player --touch`를 선택하면 같은 조작 화면을 사용한다. 표준 경로에선 씬을 저장하면 앱과 Studio가 모두 같은 위젯을 사용한다.
표준 `GameContext::input_after_ui`에서 `WidgetTree::has_stick()`이 참이면 해당 트리가 터치 조작을 명시적으로 정의한다. 트리 생성 때 한 번 결정하고 교체 때 갱신한다. 스틱을 숨기거나 잠시 비활성화해도 빈 공간을 누르면 점프나 대시가 발동하는 기본 영역과 왼쪽 드래그는 되살리지 않는다. 키보드와 패드의 방향·버튼은 유지한다. 기본 포커스 이동도 이 필터를 통과한 방향을 사용한다. 직접 전달한 `Input`이나 별도 입력 규칙을 쓰는 프로젝트에는 영향이 없다. 스틱이 없는 트리는 HUD가 소유하지 않은 손가락의 기본 영역을 유지한다.

## 타일 벽을 피하는 2D 경로

2026-12-31 설계. 탑다운 지도에서 벽을 그린 사람이 길찾기용 지도를 따로 그리지 않아도 되게 한다. 기존 `Patrol`, `PatrolIntent` 구조와 직선 이동의 기본값을 보존한다. 실제 검증 범위는 [진행 기록](progress.ko.md)에 남긴다.

1. **게임 코드에서 한 번 묻기.** 앱은 `rnkit_game`을 통해 `TileMap2D`의 사각형을 `NavGrid`로 가져온다. 음수 타일 좌표는 변환 함수로 다룬다. 기본 비용은 빈칸과 장식 1, 팔레트의 Solid 0이다. 물리 바디가 없는 보조 레이어도 사용할 수 있다. 게임은 비용을 지정하거나 같은 목표로 가는 여러 개체에서 `FlowField`를 공유한다. 그리드는 만드는 시점의 스냅숏이다. 새 지형을 받아 갱신하면 기존 흐름장의 유효성 검사가 이를 구분한다.
2. **질의와 예산.** 기존 `Pathfinder::find`를 유지한다. 상한이 있는 A*는 잘못된 출발과 도착, 막힌 칸, 연결되지 않은 구역, 탐색 예산 소진을 구분한다. 대각선은 양쪽 직교 이웃이 열려 있을 때만 허용한다. 탐색 버퍼는 이전 데이터를 매번 전체 초기화하지 않고 재사용한다. 다른 크기의 그리드 재사용과 실패 후 복구도 확인한다.
3. **순찰에서 반복 사용.** 선택 기능 `rnkit.tile_navigation`은 XY 순찰 노드에서 벽 레이어 하나를 안정적인 `$node`로 가리킨다. 두 위치 주변의 유한한 범위만 탐색한다. 새 길을 찾기 전, 길이 끊긴 경우와 설정 한도에 걸렸을 때는 정지하고 원인을 반환한다. 자동으로 벽을 통과하지 않는다. 중간 칸은 저작한 경유점이 아니다. 실제 위치가 목적지에 닿아야 방문 횟수와 대기를 갱신한다. 깊이는 보존한다. 활동이 없는 씬에는 그리드를 만들지 않는다.
4. **수명과 실패 복구.** 고정 틱 위치와 레이어 변환으로 길을 구한다. 경로와 실패도 같은 조건에서 재사용하고 목적지 칸, 레이어 변경이나 경로 이탈 시 다시 구한다. 재생 중 `ScenePlayer::edit_tiles`에서 실패한 수정은 경로에 영향을 주지 않는다. 이동은 점을 기준으로 하며 물리 충돌, 플랫폼 점프, 이동 개체 사이의 회피나 공격 판정은 따로 다룬다. 탐색과 이동 제어가 정한 한계를 편집기와 런타임에서 같은 문구로 설명한다.
5. **편집.** Studio에서 레이어를 이름으로 연결하고 경유점 사이의 경로와 막힌 구간을 볼 수 있게 한다. 저장·복구, 복제·참조, 실행 중 진단, 길이 열렸을 때 복구와 60/120Hz 이동을 확인한다.

### 타일 경로를 게임에서 사용하기

[Studio에서 벽을 고르거나](studio.ko.md#2d-순찰이-벽을-돌아가게-만들기) 순찰이 있는 씬에서 아래처럼 연결한다. `Walls`를 고르기 전에는 기존 순찰 이동을 유지한다.

```rust
use rnkit_game::{prelude::*, scene::*};

fn connect_walls(doc: &mut SceneDocument) -> SceneResult<()> {
    let actor = doc.find("Agent")?;
    let walls = doc.find("Walls")?;
    doc.edit(|edit| edit.set_patrol_walls(actor, Some(walls)))
}
```

게임에서 한 번만 경로를 구한다면 `ScenePlayer::tile_path`에 월드 XY 좌표를 넣는다. 한 개의 `Pathfinder`를 보관해서 여러 질의에 재사용한다.

```rust
use rnkit_game::{prelude::*, scene::*};

fn route(player: &ScenePlayer, search: &mut Pathfinder, layer: NodeId,
         from: Vec2, to: Vec2) -> Result<TilePath, TilePathError> {
    let walls = TileNavigation::new(layer);
    player.tile_path(search, walls, from, to)
}
```

- 반환값의 `points`는 실제 출발점과 도착점 사이에 방향이 바뀌는 칸의 중심을 담는다. `cost`는 직선 10, 대각선 14 기준의 격자 비용이다. 음수, 이동·회전·반전된 레이어도 같은 월드 단위를 쓴다. 씬의 XY 평면에서 레이어가 납작하게 사라지면 변환을 고쳐야 한다.
- `TileNavigation::new`의 `margin`은 12, `clearance`는 0, `diagonal`은 켜짐이다. 한 질의는 65,536칸, 4,096회 방문, 1,024회 방향 전환까지다. 한도에 걸리면 도중에 경유점을 추가한다. 더 큰 탐색이 필요하면 `map.navigation(bounds)?` 또는 `map.navigation_with_clearance(bounds, 1)?`로 스냅숏을 만들고 `grid.find`, `grid.find_with_limit`나 `FlowField`를 선택한다.
- 순찰은 한 씬 한 틱에 새 경로를 최대 4개 구한다. 최근 결과 64개와 각 개체가 따라가는 경로를 재사용한다. `TilePathState::Queued`면 다음 틱에 먼저 기회를 주고 `Blocked`면 실패 원인을 담는다. 벽이 바뀌거나 목적지가 다른 칸으로 이동하면 다시 요청한다. 직접 호출하는 `tile_path`는 이 대기열을 쓰지 않는다.
- 지형을 여는 작업은 `player.edit_tiles(walls, |map| map.erase([2, 1]))?;`처럼 한 번에 적용한다. `player.patrol(actor)`의 `path_state()`와 `intent()`로 이동, 도착, 다음 경유점을 확인한다. 주어진 게임이 캐릭터 컨트롤러로 움직이는 경우 `PatrolDrive::Intent`에서 `intent().offset`을 사용하고 실제 위치를 반영한다.
- [엔진 통합 검사](../../crates/rnkit-game/tests/tile_navigation.rs)는 별도의 경로 라이브러리를 앱에 추가하지 않고 `rnkit_game`을 import한다.

## 고정 바닥과 벽을 이용한 3D 순찰

2026-12-31 14:22 KST 설계. 7·8·9단계의 3D 경로 작성, 진단과 최적화를 연결한다. 사용자가 이미 놓은 3D 고정 충돌체를 활용해 **평평한 바닥 하나**에서 순찰과 추적을 준비한다. 높이가 달라지는 일반 표면은 기존 `NavMesh::bake`와 삼각형 쿼리의 영역이다. 고급 렌더링 후속 작업과 별개다.

1. **경로 기하**. `rnkit_game::navigation::NavMesh::bake_floor`에 XZ 바닥·장애물 직사각형과 바닥 높이, 개체 반경을 준다. 바닥 가장자리에서 반경만큼 안쪽을 취하고 장애물은 그만큼 확장한다. 장애물이 겹치거나 바깥에서 걸치거나 문이 닫혀도 표면 안의 빈 공간만 삼각형으로 만든다. 꼭짓점 하나만 공유하는 곳으로는 건너가지 않는다. 면적과 월드 해상도에 비례해 셀을 만들지 않는다. 쿼리와 경로는 기존 `NavQuery`와 `MeshRoute`를 재사용한다.
2. **공개 진입점과 저장**. `rnkit-game`만 추가한다. `rnkit.floor_navigation`은 새 선택 컴포넌트다. `Patrol`의 필드 구성과 기본 직선 이동은 유지한다. `FloorNavigation`에 고정 박스 바닥의 `$node`, 반경과 높이를 둔다. 바닥 후보와 유효성은 앱·Studio에서 공유한다. 축은 XZ이고 개체의 피벗 높이는 보존한다. 2D 타일 우회와 동시에 지정할 수 없다.
3. **소유와 순서**. `ScenePlayer`가 고정 충돌체에서 수평 바닥과 위쪽 여유 공간을 계산한다. 고정 센서와 동적·키네마틱 개체는 장애물에서 뺀다. 회전한 벽이나 곡면은 바닥의 두 축으로 투영한 보수적인 경계를 사용한다. 바닥 공간과 설정이 같은 개체가 결과를 공유한다. 정해진 고정 틱에서 같은 위치 관측을 기반으로 경유·목표·표면을 검사한 다음 이동 의도를 낸다. 직접 이동과 프로젝트의 `Intent` 둘 다 지원한다. 깨진 표면을 직선으로 통과하거나 경유점을 건너뛰지 않는다.
4. **한도와 복구**. 잘못된 바닥, 시작점과 끝점이 벽 안, 끊긴 경로, 지나치게 복잡한 표면과 검색 한도를 구별한다. 큰 장면이 한 틱을 독점하지 않도록 표면 생성과 검색량을 별도로 제한한다. 정적 기하나 목적지 변경 시 캐시를 구별하고, 같은 실패를 반복하지 않는다. 편집 중 씬 사본과 게임 결과를 분리한다. Studio의 이름 선택, 경로 미리보기, 저장·복구, 측정 카운터까지 같은 기준을 검증한다.

### 프로젝트에서 바로 사용하기

앱 의존성은 `rnkit-game` 하나이며 물리 바닥을 사용하려면 `physics3d`를 켠다. 이미 [Studio에서 바닥을 고른 씬](studio.ko.md#3d에서-벽을-피해-순찰하기)은 `ScenePlayer`가 순찰을 처리한다. 코드로 연결하려면 기존 XZ 순찰과 고정 박스의 이름을 이용한다.

```rust
use rnkit_game::{prelude::*, scene::*};

fn connect_floor(doc: &mut SceneDocument) -> SceneResult<()> {
    let actor = doc.find("Agent")?;
    let floor = doc.find("Floor")?;
    doc.edit(|e| e.set_patrol_floor(actor, Some(floor)))
}
```

기본 반경은 0.35, 서 있을 때 필요한 높이는 1.8 월드 단위다. 반경이나 높이도 지정할 때는 같은 편집 안에서 `e.node(actor)?.set(FloorNavigation::KEY, FloorNavigation { radius: 0.5, height: 2., ..FloorNavigation::new(floor) })`을 쓴다. `set_patrol_floor(actor, None)`은 바닥 연결을 끊고 기존에 조정한 반경·높이는 남긴다.

직접 길찾기가 필요한 경우에는 관측 시점의 바닥을 한 번만 만들고 같은 `NavQuery`를 재사용한다. `find`는 시작점의 Y를 유지한다. `boundary_edges()`는 바닥 윗면에서 반경만큼 여유를 둔 경계다. `contains`는 XZ만 검사한다.

```rust
use rnkit_game::{navigation::NavQuery, prelude::*, scene::*};

fn route(player: &ScenePlayer, floor: NodeId, from: Vec3, to: Vec3)
    -> Result<FloorPath, FloorPathError>
{
    let surface = player.floor_surface(FloorNavigation::new(floor))?;
    let mut query = NavQuery::default();
    surface.find(&mut query, from, to)
}
```

- **고정 경로와 움직이는 목표**. `Waypoint` 위치는 씬을 열 때 정해진다. 쫓아갈 대상을 게임 도중 움직이려면 `Patrol.target = Some(id)`로 연결한다. 고정 틱마다 대상의 위치를 읽는다. `PatrolDrive::Intent`는 게임 코드가 `player.patrol(actor).unwrap().intent().offset`으로 직접 이동 결과를 적용한다. 실제로 움직이지 않으면 다음 코너로 넘어가지 않는다.
- **캐시 갱신**. 고정 벽을 `player.queue_local(wall, pose)?`로 옮기면 다음 틱에서 자동 순찰이 바닥과 경로를 갱신한다. 코드가 직접 만든 `FloorSurface`는 해당 시점의 스냅숏이므로 포즈 적용 뒤 다시 만든다. 조명이나 카메라의 이동은 바닥을 바꾸지 않는다.
- **한도**. 한 바닥에는 높이가 겹치는 벽 128개, 한 번의 경로 탐색에는 최대 4,096개 면을 방문하는 탐색과 1,024개 코너 한도를 둔다. 씬마다 바닥·반경·높이 조합을 32종까지 쓸 수 있다. 조합 수는 저장 전 문서 검증에서 확인한다. 순찰은 고정 틱마다 바닥 하나와 새 탐색 4개까지 처리한다. 직접 `floor_surface`와 `find`를 호출하면 그 자리에서 계산한다.
- **문제 찾기**. `player.patrol(actor)`에서 `floor_state()`와 `intent()`를 함께 확인한다. `Queued`는 탐색 차례를 기다리고, `Blocked(reason)`은 이동을 보류한다. [오류와 비용 진단](quality.ko.md#3d-바닥과-순찰의-비용), [실행 가능한 통합 검사](../../crates/rnkit-game/tests/floor_navigation.rs).

### 출발점이 다른 개체가 같은 통로를 사용할 때

2026-12-31 14:50 KST. 1,024개 개체가 서로 다른 좌표에서 같은 목적지로 출발하면 동일 좌표만 재사용하는 초기 구현은 마지막 개체가 움직일 때까지 256틱이 걸렸다. 120틱 기준 2.13초다. 한 틱의 비용과 기다리는 시간을 함께 줄여야 한다.

- 고정된 표면의 A*는 출발 면과 도착 면, 비용과 통과 폭으로 통로를 결정한다. 이 조건과 탐색 한도가 일치할 때만 면의 순서를 공유한다. 각 개체의 실제 좌표로 직진 가능 여부와 꼭짓점을 다시 구한다. 개체가 다른 높이나 반경을 사용하거나 기하·비용이 바뀌면 이전 통로를 사용하지 않는다. 양 끝 좌표가 정확히 같으면 기존 경로를 그대로 공유한다.
- 기본 `NavQuery`의 독립 질의와 경로 선택은 유지한다. 공유는 고정 순찰에서만 자동으로 켜고 앱은 필요할 때 명시적으로 사용할 수 있다. 통로 재계산은 고정 틱당 횟수와 누적 작업량을 제한한다. 기존 4회의 새 탐색과 대기 순서는 유지한다.
- 개별 길찾기 결과와 모든 코너를 대조한다. 직진·우회가 바뀌는 경우와 문 개폐, 차단, 경로 변경과 캐시 해제를 검사한다. 지연은 마지막 개체가 실제 움직이는 틱과 그동안의 총 CPU로 보고한다.

`ScenePlayer`가 관리하는 순찰은 별도 설정 없이 통로를 공유한다. `NavMesh`로 직접 이동을 구현할 때는 오래 유지할 질의 객체를 한 번 만든다. `route`는 새 경로와 재사용 가능한 통로를 한 번에 처리한다.

```rust
use rnkit_game::{
    navigation::{MeshRoute, NavError, NavMesh, NavQuery},
    prelude::Vec3,
};

fn plan_group(mesh: &NavMesh, starts: &[Vec3], goal: Vec3)
    -> Vec<Result<MeshRoute, NavError>>
{
    let mut query = NavQuery::with_corridors();
    starts.iter().map(|&start| query.route(mesh, start, goal)).collect()
}
```

`route.sample(&mesh, distance)`로 경로를 따라간다. 표면의 비용이나 구조가 바뀌면 `None`을 반환하므로 경로를 새로 구한다. 통과 폭과 방문 한도가 필요하면 `route_with`에 `QueryOptions`를 전달한다. 한 틱에 실행할 새 탐색의 개수를 직접 제한하는 경우 `try_reuse` 후 남은 예산이 있을 때만 `find_with`를 호출한다. 두 함수는 질의 객체에서 임시 결과를 빌리므로 코너를 즉시 사용할 수 있다. `try_reuse`는 공유할 수 없거나 입력이 잘못된 경우 `None`을 반환한다. 이어서 `find_with`가 상세 오류나 경로를 반환한다.

통로를 최대 64개, 각 1,024면까지 보관한다. 면 번호의 총 크기는 최대 256KiB이며 임시 계산 공간과 결과 저장 비용은 별도다. `clear_corridors()`는 통로를 비우고 다음 탐색에 사용할 임시 공간은 유지한다.

고정 순찰은 같은 좌표의 경로를 먼저 확인한다. 다른 좌표의 통로를 재사용할 때 `refinement_steps()`로 직선 검사, 새로 만든 경계, 경로 단순화 반복 횟수를 센다. 매 틱 32,768회 분량에서 시도당 최소 128회를 차감한다. 따라서 최대 256회까지 시도하며 마지막 한 건은 끝까지 계산한다. CPU 속도와 관계없이 같은 순서로 처리한다. 벽과 출발 위치에 따른 [실행 비용과 대기 시간](quality.ko.md#여러-개체가-같은-목적지로-출발할-때)을 참고한다.
