# 2D·3D 씬에 물리 넣기

[Studio 사용법](studio.ko.md) · [런타임 계약](runtime.ko.md#씬-강체와-충돌) · [실행 가능한 검사](../../crates/rnkit-game/tests/scene_bodies.rs)

## 공을 바닥에 떨어뜨리기

1. `rnkit game studio`에서 **2D** 또는 **3D**를 고른다. 두 개체를 만들 때까지 뷰와 카메라 중심을 유지한다.
2. **Create**에서 **Add fixed floor**와 **Add dynamic ball**을 차례로 고른다. 첫 페이지에 없으면 다음 페이지로 이동하거나 명령 검색에 `floor`와 `ball`을 입력한다.
3. **Play**를 누르고 Hierarchy에서 **Ball**을 선택한다. Inspector의 **Live values**에서 위치와 초당 속도, **Last**에서 바닥과 부딪힌 틱을 확인한다.
4. **Pause**로 멈추면 민트색 윤곽으로 충돌 범위를 볼 수 있다. **Step**은 한 틱을 진행한다. **Stop**하면 처음 편집한 위치로 돌아간다.
5. **Save**하고 `rnkit game doctor`와 `rnkit game test`를 실행한다. 게임 코드도 같이 보려면 신뢰하는 프로젝트에서 `rnkit game studio --with-game`을 실행해 **Run game**을 누른다. Rust 코드를 바꾸면 다시 빌드한다.

![2D에서 Pause를 누르면 오른쪽에 충돌한 시각과 바닥 이름, 현재 Y -0.75와 시작 Y 1.50이 함께 보인다](screenshots/studio-physics-step.png)

위 그림에서 **Hit · t82 · Floor**는 82번째 고정 틱에 바닥과 닿았다는 뜻이다. **Live values**의 Y는 −0.75, **Scene values**의 Y는 처음 저장한 1.50이다.

프로젝트가 직접 사용하는 SDK는 `rnkit-game`이다. 기본 템플릿의 CLI는 개발 중에는 저장된 `scenes/main.scene`을, 패키징할 때는 씬과 프리팹을 확인한다. 예를 들어 3D 장면에 2D 센서가 있으면 2D 물리도 필요하다. `cargo`로 직접 빌드할 때 새 템플릿은 `--features scene-physics2d`, `--features scene-physics3d` 또는 두 기능을 함께 지정한다. 자체 앱은 `rnkit-game` 의존성의 `physics2d`와 `physics3d`를 선택한다.

## 기존 개체에 붙이기

Inspector에서 **Components → Rigid body → Add**를 선택한다. 기본값은 현재 뷰에 맞고 스프라이트는 2D로 시작한다. 이미 직접 순찰 중인 개체는 Kinematic으로 시작한다.

| 원하는 효과 | 설정 |
|---|---|
| 벽·지형 | **Fixed**를 고른다. Velocity는 무시된다. |
| 중력과 충격 | **Dynamic**으로 두고 Gravity, Bounce, 회전 잠금을 조절한다. Velocity는 초기값이다. |
| 엘리베이터·순찰 | **Kinematic**과 Velocity, 경로 또는 게임 코드의 위치 명령을 쓴다. |
| 통과 알림 | **Sensor**를 켠다. 보라색으로 표시된다. **Enter**와 **Exit**가 발생하고 상대를 밀지 않는다. |
| 충돌 모양 수정 | **Auto fit**은 도형 또는 스프라이트 한 칸의 크기를 따른다. **Collider**에서 Box, Ball, Capsule, Cylinder를 고르고 적용하면 **Size**를 직접 편집할 수 있다. 모델의 실제 모양은 [Hull과 Every triangle](#모델-모양-그대로-부딪히기)을 쓴다. |
| 고급 설정 | **Advanced settings**에서 상대 중심, 마찰, 밀도, 감쇠와 충돌 레이어를 편집한다. 얇은 벽을 통과하는 빠른 물체에는 연속 충돌을 켠다. |

모든 길이는 m, 시간은 s, 각속도는 rad/s다. Size는 전체 크기로, Capsule은 양쪽 끝을 포함한 Y축 높이를 쓴다. 구는 가장 짧은 축에 맞춘다. 2D는 XY와 Z축 회전만 계산한다. Z 위치는 화면 순서를 위해 보존된다. 양쪽 모두 Y 위 방향이고 기본 중력은 아래 방향이다. 2D와 3D의 충돌 월드는 서로 독립적이다.

## 게임 코드로 제어하기

초기화할 때 `doc.find("Ball")?`로 ID를 보관한다. 이름이 중복되면 **Copy Rust**로 개체 경로나 ID를 복사할 수 있다. 동적 물체를 제어하는 코드에는 `ScenePlayer`의 메서드만 필요하다.

```rust
use rnkit_game::prelude::*;
use rnkit_game::scene::SceneResult;

fn jump(player: &mut ScenePlayer, ball: NodeId) -> SceneResult<()> {
    player.apply_impulse(ball, Vec3::Y * 4.0)
}
```

`ProjectScene::update`에서 입력에 따라 기존 `self.player.step_context(ctx)` 호출 전에 충격을 요청한다. 충격은 다음 스텝에서 한 번만 적용된다. 속도를 교체하려면 `set_body_velocity`를 쓴다. 두 명령 모두 월드 기준이다. 매 틱의 사건은 기존 호출 직후에 처리한다.

```rust
for hit in self.player.collisions() {
    if let Some(other) = hit.other(self.ball) {
        if hit.started && !hit.sensor {
            // other는 충돌한 상대의 NodeId다.
            println!("Hit {}", other.0);
        }
    }
}
```

한 틱에 최대 4,096개 전환을 제공한다. `dropped_collisions()`가 0보다 크면 레이어와 마스크로 불필요한 쌍을 줄인다. `last_collision(id)`는 선택 개체의 최신 사건 한 건과 그때까지 완료한 틱 수를 보관한다. 매 틱 반복해서 소비하면 같은 사건을 여러 번 처리하게 된다. 충돌이 많은 게임은 `TickStage::AfterPhysics`에서 `SceneCollisions::events()`를 읽을 수 있다. 물체가 없는 씬도 쓰는 시스템은 `Option<Res<SceneCollisions>>`를 사용한다.

## 모델 모양 그대로 부딪히기

개체에 GLB 모델이나 기본 도형을 붙인 뒤 **Collider**에서 고른다. 충돌 모양은 자동으로 만들어진다.

| 선택 | 어울리는 물체 | 제한 |
|---|---|---|
| **Hull of the model** | 바위, 상자, 가구처럼 움직이거나 떨어지는 것. 움푹한 곳은 메워진다. | 점 64개까지 자동으로 줄인다. 2D에서는 XY 윤곽을 쓴다. |
| **Every triangle** | 언덕, 동굴, 그릇처럼 안쪽이 빈 고정 지형 | 3D의 Fixed·Kinematic 전용, 삼각형 8,192개까지. 자식 충돌체와 함께 쓸 수 없다. |

- 결과는 `rnkit.collision_mesh`로 씬에 저장된다. 서버와 테스트는 모델 파일 없이도 같은 충돌을 계산한다.
- **모델 파일을 바꾸면 자동으로 따라가지 않는다.** 다른 모양을 골랐다가 다시 고르면 새로 만든다. 모델의 Scene을 바꾸면 바로 갱신된다.
- 뼈대 애니메이션은 반영하지 않는다. 기본 자세를 쓴다.
- 떨어지는 물체에 움푹한 모양이 필요하면 [자식 충돌체](#여러-도형으로-된-물체-만들기)를 여러 개 붙인다.

코드에서 만들 때는 `CollisionMesh::hull(&points)` 또는 `CollisionMesh::surface(points, triangles)`를 노드에 저장하고 `Body::with_points`로 연결한다.

**비용.** Mac의 최적화 빌드에서 물체 400개를 삼각형 8,192개짜리 울퉁불퉁한 바닥에 떨어뜨린 60Hz 한 틱이다.

| 모양 | 중앙값 | p95 |
|---|---:|---:|
| Box | 0.55ms | 1.89ms |
| Ball | 0.66ms | 1.10ms |
| Cylinder | 1.60ms | 4.07ms |
| Hull(점 64개) | 3.32ms | 6.15ms |

많이 나오는 작은 물체에는 Box나 Ball을 쓴다.

## 닿은 자리와 세기 알아내기

`collisions()`는 닿거나 떨어진 순간을 알려 준다. 지금 어디가 얼마나 세게 닿아 있는지는 따로 묻는다.

```rust
use rnkit_game::prelude::*;

fn landed_hard(player: &ScenePlayer, id: NodeId) -> bool {
    // normal은 상대에서 이 물체 쪽을 향한다. 바닥에 서 있으면 위쪽이다.
    player.contacts(id).iter().any(|c| c.normal.y > 0.7 && c.impulse > 5.0)
}
```

- `contacts(id)`는 월드 위치, 방향, 겹친 깊이와 충격량(N·s)을 준다. 충격량에 틱 수를 곱하면 힘(N)이다. 12kg 상자에서 117.72N이 나오는 것을 두 차원, 60·120Hz에서 확인했다.
- `touching(id)`는 닿은 상대의 ID만 준다. 센서와 겹친 것도 포함한다.
- 묻지 않으면 비용이 없다. 한 번 묻는 데 약 0.2~0.5µs다. 이동 규칙이 따로 있는 캐릭터는 `character(id)`로 접지를 확인한다.
- Studio에서 **Pause**한 뒤 물체를 고르면 닿은 점이 주황색으로 보인다. 선이 길수록 세게 닿은 것이다.

## 여러 도형으로 된 물체 만들기

탁자, 자동차, ㄱ자 벽처럼 도형 하나로 표현할 수 없는 물체는 자식 개체로 모양을 더한다.

1. 전체를 대표하는 개체에 **Rigid body**를 붙인다. 이 개체의 도형도 충돌한다.
2. 그 아래에 자식을 만들고 **Components → Collider → Add**를 고른다. 중간에 그룹이 있어도 된다. 가장 가까운 부모 강체에 합쳐진다.
3. 부모를 선택하면 모든 모양의 윤곽이 함께 보인다.

- 마찰, 반발, 밀도, 레이어와 센서 설정은 강체 하나에서 정한다. 자식 도형은 무게를 더한다. 접촉 사건은 자식이 아니라 강체의 ID로, 두 물체 사이에 한 번만 온다.
- 실행 중에 자식을 옮기거나 지우면 다음 틱부터 충돌도 바뀐다. 문이나 함정을 이렇게 만들 수 있다.
- 강체 하나에 최대 64개다. 한쪽으로 늘인 부모 아래에서 자식을 돌리면 상자가 찌그러지므로 오류로 알려 준다. 늘이는 배율은 자식에 직접 준다. 캐릭터와 타일맵에는 붙일 수 없다.

## 물체를 서로 연결하기

움직일 물체를 시작 위치에 놓고 **Components → Joint → Add**를 고른다. 강체가 없으면 함께 붙는다. **Connected to**가 비어 있으면 세계에 고정되고, 다른 강체를 고르면 둘을 잇는다. 씬에 놓은 자세가 0도 또는 0m다.

| 종류 | 쓰임 | 주요 설정 |
|---|---|---|
| Hinge | 문, 바퀴, 진자 | **Pivot**에서 **Axis** 둘레로 돈다. 2D에서는 언제나 화면 안쪽 축이다. 제한은 도(°), 모터 속도는 초당 도다. |
| Slider | 엘리베이터, 서랍 | **Axis** 방향으로만 움직인다. 제한은 m, 속도는 m/s다. |
| Ball | 사슬, 인형 관절 | 한 점에서 자유롭게 돈다. |
| Fixed | 떨어져 나가는 부품 | 시작 간격을 유지한다. |
| Rope | 밧줄, 갈고리 | 상대의 **Target point**까지 최대 길이만 제한한다. **Length** 0은 시작 거리다. |
| Spring | 현수장치, 탄성 줄 | 정한 길이로 당긴다. **Stiffness**는 1m당 힘(N)이다. |

- 모터는 **Strength** 안에서 속도를 맞춘다. 속도 0은 그 자리에 멈춰 버티는 브레이크다. 모터를 끄면 자유롭게 움직인다.
- **Break force**를 넘는 힘이 걸리면 끊어진다. 1kg을 매달면 약 9.8N이 걸린다. 끊어진 조인트는 재생을 다시 시작할 때 돌아온다.
- 피벗 좌표는 개체의 로컬 단위다. 폭 1인 도형의 왼쪽 끝은 배율과 관계없이 X −0.5다.

```rust
use rnkit_game::prelude::*;
use rnkit_game::scene::SceneResult;

fn drive(player: &mut ScenePlayer, lift: NodeId, rope: NodeId) -> SceneResult<()> {
    let height = player.joint(lift).map_or(0.0, |j| j.position());
    player.set_motor(lift, if height > 2.9 { 0.0 } else { 1.5 })?;
    if player.joint(rope).is_some_and(|j| j.broken()) {
        println!("The rope tore");
    }
    Ok(())
}
```

`force()`는 직전 틱에 걸린 힘(N)이다. `detach_joint`로 코드에서 놓을 수 있다. [2D와 3D, 60·120틱 검사](../../crates/rnkit-game/tests/scene_joints.rs)에서 무게, 제한 각도, 모터 속도, 밧줄 길이와 스프링의 평형 위치를 계산값과 비교한다.

## 자주 겪는 문제

- 공이 바닥을 통과하면 **World**가 일치하는지, Sensor가 꺼져 있는지, 양쪽 레이어와 마스크가 서로를 허용하는지 확인한다. 예를 들어 한쪽 Layers 1, Mask 2와 반대쪽 Layers 2, Mask 1은 서로 만난다. Mask 0은 모든 충돌을 끈다.
- 강체를 여러 개 묶을 때는 강체가 없는 그룹 아래 형제로 둔다. 부모는 양수 균일 스케일을 유지하고 개별 크기는 자식에서 변경한다. 2D 부모는 X와 Y의 배율을 맞춘다.
- 게임 코드가 실행 중 잘못된 변환을 넣으면 해당 물체를 일시 중지한다. `player.body(id)`의 `issue()`에서 원인을 읽고, 부모와 개체의 변환을 고치면 다음 유효 틱에 다시 참여한다.
- 새 템플릿의 프로파일러에서 Bodies와 Sleeping은 현재 개체 수다. Contact events와 Dropped contacts는 재생 시작부터 센 누적치다. Invalid bodies가 있으면 변환과 크기를 확인한다.

삼각형 메시와 볼록 껍질 콜라이더를 이 편집기에서 만드는 기능은 남아 있다. 별도 Bevy 월드에서 직접 물리를 구성하는 예는 [기존 Rapier 검사](../../crates/rnkit-game/tests/physics.rs)를 참고한다.
