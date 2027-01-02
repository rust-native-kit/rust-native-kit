# 2D 타일맵 만들기

[Studio 시작하기](studio.ko.md#시작하기) · [물리와 캐릭터](physics.ko.md) · [파일 형식과 한도](content.ko.md#2d-타일맵-제작-계약)

짧은 방이나 스테이지 하나는 **Studio에서 칠하고 저장**하면 된다. 그림 파일 없이 기본 팔레트로 시작할 수 있다. 넓은 배경에서 로딩 시간과 메모리를 줄이고 싶을 때 [파일 스트리밍](#큰-배경을-카메라에-맞춰-읽기)을 사용한다.

## 바닥을 만들고 걸어 보기

```sh
cargo build --locked -p rnkit
target/debug/rnkit game init ../walk --player --tiles --touch --hz 120
target/debug/rnkit game studio --project ../walk
```

1. 왼쪽 **Floor**를 선택하고 **B**를 누른다. 0.5 단위 타일 28개로 된 바닥에는 이미 고정 충돌이 켜져 있다.
2. 아래 팔레트의 **1번**을 고른다. **U**로 사각형을 선택하고 발판 끝에 이어 붙일 영역을 드래그한다. 버튼을 놓을 때 한 번의 편집으로 기록된다.
3. **D**를 누르고 몇 칸을 지워 구멍을 만든다. 처음에는 Player 바로 아래 칸을 남겨 둔다. **Esc**로 그리기를 끝내고 **Play**에서 점프해 본다. **Pause**와 한 틱 진행으로 접지 상태를 보고 **Stop**으로 편집에 돌아온다.
4. **Undo**로 구멍을 복구하고 **Save**를 누른다. 저장한 버전은 저장소 루트에서 `target/debug/rnkit game test --project ../walk --headless --check walk`로 창 없이 확인한다. 입력은 `checks/walk.input.json`, 이동 거리와 점프·착지 조건은 `tests/walk.rs`에 있다. 바닥을 모두 지워 저장하면 검사에서 접지 실패를 알려 준다. 바닥을 복구하고 저장한 다음 같은 명령을 실행한다.
5. 내 프로젝트의 Rust 로직도 확인하려면 `target/debug/rnkit game studio --project ../walk --with-game`으로 연다. [프로젝트 실행과 편집 상태](studio.ko.md#studio에서-프로젝트-게임-실행하기)를 참고한다.

**기존 프로젝트**에서 플레이어와 바닥을 같이 넣으려면 **Create → Add 2D player on tiles**를 선택한다. 코드에서는 `edit.add_player_on_tiles(Vec3::ZERO)?`가 플레이어 ID를 돌려준다. 로컬 플레이어가 있다면 **Create → Add 2D tilemap**으로 레이어만 추가한다. 새 레이어는 배경으로도 쓸 수 있도록 충돌이 꺼져 있다.

**Tile palette**의 **Collision**은 이 레이어의 충돌 전체를 제어한다. **Solid**는 선택한 타일 번호를 쓰는 모든 칸에 적용된다. 기본 팔레트에서 1·2번은 단단하고 3·4번은 통과할 수 있다.

![좁은 Mac 창에서 타일 시트와 충돌을 편집하는 화면](screenshots/studio-tilemap.webp)

| 타일 편집 중 | 동작 |
|---|---|
| B, U | 자유롭게 칠하기, 사각형 그리기 |
| I, D | 기존 칸에서 번호 추출, 지우기 |
| G | 같은 번호로 연결된 상하좌우 칸 채우기. 빈 공간은 U로 범위를 지정한다. |
| 1~9 | 해당 번호 선택. 더 큰 시트는 팔레트의 좌우 이동을 쓴다. |
| Esc | 진행 중인 획 취소. 그리는 중이 아니면 타일 편집 끝내기 |

**한 번에 65,536칸**까지 바꿀 수 있다. 범위를 넘는 획을 놓으면 작업 전 지도로 돌아간다. 좌표 원점은 로컬 [0, 0] 칸의 왼쪽 아래다. 오른쪽과 위 방향으로 번호가 커진다. 여러 레이어를 겹치면 Foreground를 켠 레이어는 스프라이트와 도형 앞에 표시된다. 아주 멀리서 65,536개를 넘는 사각형이 보이면 2·4·8·16칸 단위로 축소한 개요를 표시한다. 구멍 선택과 충돌은 원래 칸 단위다.

### NPC가 같은 지도를 쓰게 하기

[2D 순찰에서 벽을 피하는 방법](studio.ko.md#2d-순찰이-벽을-돌아가게-만들기)에 따라 **Walls**에 이 레이어를 연결한다. **Collision**은 물리 바디 생성 여부이고 **Solid**는 길찾기가 피하는 칸이다. 필요하면 보이지 않는 별도 레이어에 이동 금지 구역만 칠해도 된다.

## 그림 시트 연결

**Project**에서 이미지를 가져오고 타일맵을 선택한 채 **Assign**을 누른다. Inspector의 **Cols**, **Rows**를 확인하고 **Set**으로 확정한다. 예를 들어 256×64 그림에 64×64 타일 네 개가 있으면 4열 1행이다. 번호는 시트의 왼쪽 위 1번부터 가로로 센다. 지도의 위쪽이 양수라는 규칙과 구별한다.

- 시트를 교체할 때는 기존 격자와 칸 번호를 유지한다. 사용 중인 번호보다 작은 시트는 거절한다. **Detach sheet**로 색상 팔레트만 사용해도 칠한 칸은 남는다.
- 격자보다 작은 그림이 만들어지면 해당 이미지의 `texture.mobile_max_edge`를 높이거나 시트 열·행을 줄인다. 이미지 하나를 스프라이트와 타일맵에 같이 쓸 수 있다.
- 같은 장면의 충돌 윤곽이 길게 이어지면 합쳐진 바닥이다. 새 프로젝트의 프로파일러에서 `Painted tiles`, `Tile chunks`, `Terrain boxes`를 확인할 수 있다.

## Rust에서 편집하기

`rnkit-game`을 추가한 프로젝트에서 `rnkit_game::prelude::*`로 시작한다. 지형을 실제로 밟으려면 `physics2d`를 켠다. 생성 프로젝트는 연결된 물리를 감지한다.

```rust
use rnkit_game::prelude::*;

fn terrain() -> Result<(ScenePlayer, NodeId), Box<dyn std::error::Error>> {
    let mut doc = SceneDocument::new("Stage")?;
    let mut ground = TileMap2D::new(0.5)?;
    ground.line([-20, -1], [20, -1], 1)?;
    let floor = doc.edit(|edit| {
        let id = edit.add_tilemap("Floor", ground)?;
        edit.set_tile_collision(id, true)?;
        Ok(id)
    })?;
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_120)?;
    player.edit_tiles(floor, |map| map.erase([3, -1]))?;
    Ok((player, floor))
}
```

실행 중 `edit_tiles`의 변경은 현재 플레이 인스턴스에 적용된다. 다음 물리 틱에 바닥이 바뀌고 원본 씬은 남는다. 작업을 저장하려면 `SceneDocument::edit` 안의 `edit.edit_tiles(id, …)`를 사용한다. [공개 API 회귀 검사](../../crates/rnkit-game/tests/scene_tiles.rs)에 조합 예시가 있다.

## 큰 배경을 카메라에 맞춰 읽기

타일 레이어가 수십만 칸 이상이면 시작 시 모든 칸을 읽는 비용부터 확인한다. 일반 렌더러도 카메라 근처만 그린다. 파일 스트리밍은 **시작 시 파싱할 칸 수와 메모리 점유**를 줄일 때 쓴다.

### 저장한 배경 내보내기

```sh
target/debug/rnkit game tiles ../walk
target/debug/rnkit game tiles ../walk --layer "Background" --out ../walk/terrain/hills.rntiles
```

첫 명령의 목록에서 확인한 이름을 쓴다. 중복된 이름은 `--node 4`처럼 실제 ID로 선택한다. 한 레이어만 있는 파일은 선택 인자를 생략할 수 있다. 다른 씬을 더하려면 `--page ../walk/scenes/east.scene`을 추가한다. 이름과 셀 크기, 시트, 팔레트, 전후 배치를 맞추고 16×16 청크가 겹치지 않게 만든다. 내보내는 좌표는 각 레이어의 로컬 칸 좌표다. Studio에서 노드를 옮긴 변환은 내보내지 않는다. 기존 파일 갱신에는 `--replace`를 사용한다.

원본을 별도 편집용 씬에 둔다. 실행 씬에도 원본의 모든 칸을 남겨 두면 두 번 로드된다. 파일에는 그림을 가리키는 ID가 있다. 시트 이미지도 같은 프로젝트의 에셋 목록에 포함한다. 패키지에 넣을 때는 `assets.json`의 기존 `assets` 배열에 아래 항목을 추가한다.

```json
{"id":"map.hills","kind":"data","source":"terrain/hills.rntiles","compress":false}
```

빌드 도구는 `.rntiles` 전체를 검사하고 그 안의 이미지 의존성을 연결한다. 개별 블록 압축은 유지하고 바깥 데이터 레코드는 위치를 바로 찾을 수 있게 보관한다. 패키지 원본이 `include_bytes!`이면 압축 파일 자체가 프로그램에 포함된다. 로더는 그 안에서 필요한 청크만 푼다. 일반 파일로 열면 필요한 범위의 파일 읽기만 요청한다.

### 게임에서 배경 사용

아래 함수를 게임 초기화에서 한 번 호출한다. `doc`에는 실행 씬을 전달한다. 반환한 ID와 스트림은 해당 `ScenePlayer`와 함께 보관한다. `TileStream::new`의 기본 한도는 동시에 채워진 청크 256개다.

```rust
use rnkit_game::{assets::Bundle, prelude::*};

fn add_hills(
    doc: &mut SceneDocument,
    package: Option<&'static [u8]>,
) -> Result<(NodeId, TileStream), Box<dyn std::error::Error>> {
    let stream = if let Some(bytes) = package {
        let pack = Bundle::from_bytes(bytes)?;
        TileStream::new(TileArchive::from_bundle(pack, "map.hills")?)?
    } else {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/terrain/hills.rntiles");
        TileStream::new(TileArchive::open(path)?)?
    };
    let id = doc.edit(|edit| edit.add_tilemap("Hills", stream.layout().clone()))?;
    Ok((id, stream))
}

fn update_hills(
    player: &mut ScenePlayer,
    layer: NodeId,
    stream: &mut TileStream,
    camera: SceneCamera,
    size: Vec2,
) -> rnkit_game::scene::SceneResult<Option<TileLoadStats>> {
    let Some(lens) = player.follow_camera(camera).lens(size) else {
        return Ok(None);
    };
    player.stream_visible_tiles(layer, stream, lens, 16)
}
```

- 생성 프로젝트에서 개발용 파일을 쓸 때는 `None`을 넘긴다. 배포용은 프로젝트의 `ProjectScene::load`에서 `include_bytes!`로 연 번들 바이트를 `Some(bytes)`로 넘긴다. 이 함수를 호출한 다음 변경된 문서로 `ScenePlayer`를 만든다.
- `GameScene::viewport_changed`에서 받은 논리 화면 크기를 보관한다. `prepare_frame`에서 보간한 다음 `update_hills`를 부른다. `present`에서는 원래의 `lens.draw_scene`으로 함께 그린다. 위 예시의 16은 화면 가장자리 바깥쪽으로 미리 읽는 칸 수다.
- `Ok(None)`은 아직 새 창이 없다는 뜻이다. 준비되는 동안 기존 화면을 유지한다. 첫 결과까지 기다려야 한다면 로딩 화면을 보여 준다. `Ok(Some(stats))`로 전달되는 `loaded`, `reused`, `bytes`, `batches`를 기록하면 범위를 조절하기 쉽다.
- 읽기에 실패하면 한 번만 오류를 받는다. 일시적인 오류를 해결한 뒤 `stream.retry()`를 호출한다. 원본을 다시 내보냈다면 파일과 스트림을 새로 연다. `TileStream::with_wake`를 쓰면 결과가 생길 때만 그리는 뷰에 다음 프레임을 요청할 수 있다. 스트림을 버릴 때 진행 중인 읽기가 끝날 때까지 기다리므로, 읽기에 시간 제한이 없는 외부 서비스는 직접 연결하지 않는다.
- 카메라 기반 교체는 **시각 전용 레이어**에서만 허용한다. 바닥은 별도 레이어에 둔다. 스트리밍한 영역에 직접 칠한 변경은 다음 교체 때 사라진다. 영구적인 변화는 게임 상태나 별도 편집 레이어에 보관한다.

[저장 계약과 제한](content.ko.md#큰-타일맵을-파일에서-읽는-계약) · [측정 기록](quality.ko.md#큰-타일맵-측정)
