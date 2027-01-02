# RNKit 게임 오디오

[엔진 설계](design.ko.md) · [구현 현황](implementation.ko.md) · [음원 수명과 실패 처리](content.ko.md) · [공개 API](../../crates/rnkit-game-audio/src/lib.rs)

`rnkit-game`의 `audio` 기능을 켠다. 일반 앱에는 게임 오디오가 필요 없다. 네이티브 화면에서는 기존 `game_view`와 같은 방식으로 씬을 만든다.

```toml
[dependencies]
rnkit-game = { path = "../../crates/rnkit-game", features = ["audio"] }
```

## 효과음 한 개로 시작하기

다음 씬은 앱이 준비한 짧은 클립을 등록한다. 터치가 들어온 틱에 효과음을 한 번 요청한다. `Clip::decode(&bytes, 480_000)?`로 짧은 WAV PCM 또는 Ogg Vorbis를 미리 풀 수 있다. 두 번째 인자는 디코딩 후 허용할 스테레오 프레임 수다. 48kHz라면 10초에 해당한다.

```rust
use rnkit_game::{
    audio::{Bus, Clip, Sound, SoundBank},
    prelude::{GameContext, GameScene},
};

struct Stage {
    hit_clip: Option<Clip>,
    hit: Option<Sound>,
}

impl GameScene for Stage {
    type Command = ();
    type Event = ();
    const VOICE_LIMIT: usize = 32;

    fn prepare_audio(&mut self, bank: &mut SoundBank) -> std::io::Result<()> {
        if let Some(clip) = self.hit_clip.take() {
            self.hit = Some(bank.add(clip, 4));
        }
        Ok(())
    }

    fn update(&mut self, ctx: &mut GameContext<Self>) {
        if !ctx.taps.is_empty() && let Some(hit) = self.hit {
            let _ = ctx.play(hit.on(Bus::Effects).gain(0.7).priority(100));
        }
    }
}
```

- `prepare_audio`는 화면에 씬을 올릴 때 한 번 호출된다. 위 코드에서는 같은 효과음이 최대 4개까지 겹친다. 전체 동시 재생 수는 기본 32개이고 1~256 사이로 제한된다.
- 준비 중 오류가 나면 부분 등록을 버리고 게임을 계속 실행한다. 원인은 `ctx.audio_error()`로 확인한다. 음원이 없는 독립 창과 내장 화면, 그래픽 없는 시뮬레이션에서는 오디오 장치를 열지 않는다. 시뮬레이션은 준비 함수도 실행하지 않는다.
- `ctx.play`가 성공하면 명령이 큐에 들어간다. 다음 출력 블록에서 우선순위와 음량을 고려해 재생하거나 거절한다. 효과음을 버려도 되는 경우에만 위처럼 결과를 생략한다. 대사 등 중요한 요청은 반환된 오류와 통계를 처리한다.
- 음원과 재생 핸들은 등록한 씬에 속한다. 닫은 화면의 핸들을 새 화면에서 사용하지 않는다. 새 월드에서 예전 음원을 사용하면 `ForeignSound`로 거절한다.

## 빌드한 에셋에서 음원 가져오기

프로젝트의 에셋 목록에서 음원에 `"kind": "audio"`를 지정하면 변환기가 원본을 검사한다. 그 다음 에셋을 읽는 스레드에서 아래처럼 재생 준비를 한다.

```rust
use rnkit_game::{assets::Bundle, audio::{Clip, Track}};

fn load_sounds(pack: &mut Bundle) -> std::io::Result<(Clip, Track)> {
    let hit = pack.load("fx.hit")?.into_clip(480_000)?;
    let rain = pack.load("ambience.rain")?.into_looping_track(48_000)?;
    Ok((hit, rain))
}
```

`game_view(move || Stage { hit_clip: Some(hit.clone()), hit: None })`처럼 준비한 클립을 재사용할 수 있다. 복제본은 읽기 전용 PCM을 공유한다. 씬마다 서로 다른 재생 위치, 볼륨, 음원 식별자를 유지한다. 파일 유형이 틀리면 디코딩 전에 거절한다. 원본이 손상된 채 다시 빌드하면 이전에 검증한 패키지를 보존한다.

패키지에서 연 트랙은 압축된 음원 한 개를 메모리에 보관한다. 여러 화면이 트랙의 읽기 위치를 공유하지 않도록 화면별로 준비한다. 메모리가 작은 기기에서 큰 음원 전체가 올라오지 않아야 하면 별도 로컬 파일로 배포하고 `Track::looping_file`을 사용한다.

## 씬 음원과 청취자

[Studio의 Audio 속성](studio.ko.md#씬에-소리-연결하기)과 [SDK](../../crates/rnkit-game/src/scene_sound.rs)는 같은 `SoundSource`와 `SoundListener`를 읽는다. 소리 설정은 그래픽과 출력 장치를 켜지 않아도 읽고 검증할 수 있다. 씬에서 실행하는 쪽만 `rnkit-game/audio` 기능이 필요하다.

```rust
use rnkit_game::scene::{
    AssetId, NodeId, SceneDocument, SoundBus, SoundListener, SoundSource,
};

fn attach_bell(
    doc: &mut SceneDocument,
    door: NodeId,
    camera: NodeId,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut bell = SoundSource::new(AssetId::new("door.bell")?);
    bell.settings.bus = SoundBus::Effects;
    bell.settings.spatial = true;
    bell.settings.near = 1.0;
    bell.settings.far = 10.0;
    doc.edit(|e| {
        e.node(door)?.set(SoundSource::KEY, bell)?;
        e.node(camera)?.set(SoundListener::KEY, SoundListener {})
    })?;
    Ok(())
}
```

- **준비**. 게임 씬에 `SceneSounds::default()`를 보관한다. `prepare_audio`에서 `SceneSounds::from_bundle(&self.player, bank, &mut pack, Default::default())?`로 교체한다. 개발 중에는 `SceneSounds::from_project(&self.player, bank, root, "assets.json", Default::default())?`도 쓸 수 있다. 두 함수는 동기식이다. 초기 지연을 줄이려면 로딩 스레드에서 준비한 클립을 `SceneSounds::prepare`에 전달하거나 등록된 음원의 ID 맵으로 `SceneSounds::bind`를 호출한다.
- **실행**. `update`에서 `self.player.step(ctx.input)` 후 `ctx.audio()`가 있으면 `self.sounds.sync(&self.player, audio)`를 호출한다. 각 음원은 처음 보일 때 시작한다. 청취자는 한 씬에 최대 한 개다. 표시된 청취자가 없으면 원점에서 +X를 오른쪽으로 본다. 2D와 3D 모두 상위 노드의 이동·회전이 반영된 위치를 사용한다.
- **거리와 수명**. 0 이상인 Near까지 지정한 음량을 유지하고 Far에서 0이 된다. 숨기거나 범위를 벗어나면 반복 음원은 중단되고 재진입 때 처음부터 다시 시작한다. 일회성 음원은 `sounds.replay(node)`로 명시적으로 다시 재생한다. 큐가 가득 찬 경우 다음 `sync`가 해당 노드부터 이어간다. `reset`과 해제는 이 씬이 소유하는 요청만 취소한다.
- **동시 재생**. `audio.voice_limit()`은 전체 수, `audio.sound_limit(sound)?`는 같은 클립의 동시 재생 한도다. 씬 안에서 먼저 우선순위가 높은 음원을 고르고, 같으면 거리 감쇠 후 더 큰 소리, 이미 재생 중인 소리, 씬 순서로 결정한다. 두 노드가 같은 클립을 공유해도 재생 위치는 독립적이다. 다른 ID를 같은 `Sound`에 연결하면 두 ID가 한도를 공유한다.
- **다시 들리는 시점**. 같은 씬 안에서 반복음이 밀리면 기다렸다가 선택될 때 처음부터 시작한다. 청취자가 가까워지거나 중요한 대사가 끝나면 다음 동기화에서 다시 선택할 수 있다. 일회성 효과음은 자리가 생겨도 뒤늦게 울리지 않는다. 직접 정지하거나 다른 씬과의 경쟁에서 최종 거절된 요청은 `replay`로 다시 켠다. 정지시켜 둔 곡의 재생 시간을 보존하려면 해당 버스를 `pause`한다.
- **상태 조회**. `sounds.voice(node)` 또는 `audio.is_live(voice)`는 대기·재생·일시정지 중인 요청을 추적한다. 장치가 소리를 냈다는 뜻은 아니다. `audio.stop(voice)`는 큐 순서를 따른다. `audio.cancel(voice)`는 포화 시에도 대기 중인 시작 명령을 무효화한다. 이미 재생 중이면 다음 출력 블록에서 짧게 감쇠한다. 제어 핸들 세대가 달라지면 예전 핸들이 새 소리를 중지할 수 없다.
- **메모리**. [ClipBudget](../../crates/rnkit-game-assets/src/sounds.rs)은 기본 256개, PCM 합계 32MiB, 한 파일 16MiB, 한 클립 480,000프레임이다. 디코더와 압축 해제에 쓰이는 임시 버퍼는 별도다. 같은 ID는 한 번 디코딩한다. 준비 실패 시 전달한 음원 묶음을 수정하지 않는다. 긴 파일은 스트리밍 API를 사용한다.

`rnkit game studio --project 경로 --check`와 템플릿의 `rnkit game build`가 같은 형식과 기본 예산을 검사한다. [씬에서 읽는 값](../../crates/rnkit-game-scene/src/sounds.rs)과 [음량·거리 기준](../../crates/rnkit-game-assets/src/sounds/settings.rs)을 런타임과 공유한다. 원본의 채널 수와 관계없이 한 스테레오 프레임당 8바이트를 계산한다. `--check --import-assets`와 `build`에서 짧은 클립 검증에 실패하면 이전 번들을 보존한다. 직접 호출하는 범용 `rnkit_asset_compiler::build`는 사용자 정의 스트리밍 정책을 유지한다.

[생성 프로젝트의 실제 연결 코드](../../tools/rnkit/src/game/common.rs.in) · [씬 음향 테스트](../../crates/rnkit-game/src/scene_sound/tests.rs)

## 재생과 믹싱

| 작업 | 사용법 |
|---|---|
| 버스 | `Bus::Music`, `Effects`, `Voice`, `Ambience`, `Ui`를 구분한다. `ctx.audio()`가 반환한 제어기로 `audio.gain(Bus::Music, 0.35)?`처럼 설정한다. |
| 거리와 방향 | `hit.on(Bus::Effects).spatial(listener, [x, y, z], 1.0, 12.0)`. 청취자 오른쪽 축으로 좌우를 나누고, 가까운 거리에서 먼 거리까지 부드럽게 감쇠시킨다. 2D에서는 z에 0을 넣는다. |
| 이동하는 음원 | `audio.spatial(voice, listener, position, 1.0, 12.0, 0.7)?`로 같은 소리의 방향과 음량만 바꾼다. 매번 원래 음량을 전달해 감쇠가 누적되지 않도록 한다. |
| 반복과 중지 | `ctx.play(sound.on(Bus::Ambience).looping())?`의 반환값인 `Voice`로 `audio.stop(voice)?`를 호출한다. 버스 전체는 `audio.stop_bus(Bus::Ambience)?`로 중지한다. |
| 긴 반복 파일 | 에셋 로더에서 `Track::looping_file(path, 48_000)?`를 준비하고 `bank.stream(track)`으로 등록한다. 압축 바이트를 이미 소유했다면 `Track::looping(bytes, 48_000)?`를 쓴다. 한 트랙당 하나의 읽기 위치를 사용한다. |
| 음소거와 일시정지 | `mute`는 진행 중인 재생 시간을 유지한다. `pause`는 해당 버스의 위치를 동결한다. `suspend`는 모든 버스에 적용한다. 화면이 다시 보이더라도 별도로 설정한 일시정지는 남는다. |

`OnDemand`가 표시를 쉬는 동안 이전에 시작한 음원은 계속 재생한다. `RenderMode::Paused`는 소리도 멈춘다. 화면과 게임, 버스가 모두 재생을 허용할 때 해당 소리가 진행된다. 모드 전환이 장치 자체를 닫는 것은 아니다.

## 방과 동굴의 울림

**Components → Reverb zone**을 붙인 개체 주변에서 효과음, 목소리, 환경음이 울린다. 음악과 UI 소리는 그대로다. 소리마다 설정할 필요가 없고 게임 코드가 직접 낸 소리도 울린다.

- **Radius** 안에서 전부 들리고 **Fade** 거리에 걸쳐 사라진다. Radius 0은 씬 전체다. 기준은 소리가 아니라 **Audio listener**의 위치다. 구역이 겹치면 가까운 쪽 성격으로 섞이고 크기는 가장 큰 구역을 넘지 않는다.
- **Decay**는 울림이 60dB 작아지는 시간이다. 작은 방 0.6초, 홀 2초, 동굴 4초 정도다. **Soft walls**를 올리면 높은 소리가 먼저 사라진다.
- 코드에서는 `SceneReverb`의 `zone`을 바꾸거나 `audio.set_reverb(Reverb::CAVE)`를 부른다. 값은 약 0.1초에 걸쳐 바뀌어 딱 소리가 나지 않는다.

게임당 잔향은 하나다. 지연선 여덟 개를 섞는 방식이며 처음 쓸 때 제어 쪽에서 메모리를 할당하고 장치 콜백에서는 할당하지 않는다. 소리가 멎고 울림이 −120dB 아래로 내려가면 계산을 멈춘다. 잔향을 쓰지 않는 게임의 출력은 이전과 같은 값이다. 2026-12-31 M1 Pro, 48kHz, 256프레임, 음원 24개에서 블록 시간 p50은 2.17µs에서 6.08µs로 늘었다. 이 블록의 길이는 5,333µs다. [감쇠 시간·고음·정지 검사](../../crates/rnkit-game-audio/src/tests/reverb.rs)는 44.1·48·96·192kHz에서 요청한 시간과 비교한다.

## 물속, 무전기, 대사 중 음악 줄이기

**Components → Sound zone**을 붙인 개체 주변에서 소리의 성격이 바뀐다. 범위는 잔향과 같이 **Radius**, **Fade**로 정하고 기준은 **Audio listener**의 위치다. **Sounds**에서 바꿀 소리를 고른다. `world`는 효과음·목소리·환경음, `game`은 UI를 뺀 전부다.

| 만들 것 | 값 |
|---|---|
| 물속 | High cut 500 |
| 무전기, 전화 | Sounds `voice`, Low cut 400, High cut 3000, Even out 0.8 |
| 협곡의 메아리 | Echo 0.4, Echo time 0.6, Echo repeat 0.5 |
| 대사가 나올 때 음악 줄이기 | Radius 0, Sounds `music`, High cut 0, Quieter by 0.6, While playing `voice` |

- **High cut**은 그보다 높은 소리를, **Low cut**은 낮은 소리를 없앤다. 0이면 쓰지 않는다. 옥타브마다 12dB씩 줄어든다.
- **Even out**은 큰 소리와 작은 소리의 차이를 줄인다. 1이면 24dB 차이가 9dB 아래로 좁아진다. 전체가 조금 커진다.
- **Quieter by**는 단어 사이의 짧은 침묵에는 음악을 되돌리지 않는다. 대사가 끝나면 약 1초에 걸쳐 돌아온다.
- 구역이 겹치면 효과마다 더 강한 쪽을 따른다.
- 코드에서는 `audio.set_effects(Bus::Music, BusEffects::UNDER_VOICE)?`처럼 부르거나 `SceneSoundZone`의 `zone`을 바꾼다. 씬의 구역이 닿은 버스는 구역이 값을 정한다. 닿지 않은 버스에는 코드가 정한 값이 남는다.

순서는 줄이기 → 저음 자르기 → 고음 자르기 → 메아리 → 크기 고르기로 고정이다. 바꾸는 순간에도 딱 소리가 나지 않는다. 메모리는 처음 쓸 때 제어 쪽에서 할당한다. 메아리를 쓰는 버스마다 1MB를 쓴다. 131kHz보다 빠른 장치에서는 긴 메아리가 짧아진다. 효과를 쓰지 않는 게임은 이전과 같은 길로 계산한다. 2026-12-31 M1 Pro, 48kHz, 256프레임, 음원 24개에서 다섯 버스에 모두 켜면 블록 시간 p50이 2.2µs에서 40.7µs가 된다. 블록의 길이는 5,333µs다. [신호로 잰 검사](../../crates/rnkit-game-audio/src/tests/effects.rs)

## 벽과 문 뒤에서 들리는 소리

`Spatial`을 켠 음원에만 적용한다. 기본 `sounds.sync(&player, audio)`는 거리와 패닝을 계산한다. 장애물이 있는 게임에서는 그 호출을 `sync_with_occlusion`으로 교체한다. 그래픽 메시의 불투명도를 음향 재질로 가정하지 않는다. 충돌·문 상태는 게임이 관리하고, 전달받은 결과만 믹서에서 처리한다.

```rust
use rnkit_game::{audio::{Audio, AudioError}, prelude::*};

fn update_door(
    sounds: &mut SceneSounds,
    player: &ScenePlayer,
    audio: &Audio,
    door: Rect,
    closed: bool,
) -> Result<usize, AudioError> {
    sounds.sync_with_occlusion(player, audio, 32, |ray| {
        if closed && ray.crosses_rect(door) {
            Occlusion::WALL
        } else {
            Occlusion::OPEN
        }
    })
}
```

- **2D와 3D** · `ray.listener`와 `ray.source`는 양 끝의 월드 좌표다. `crosses_rect`는 XY 단면, `crosses_box(min, max)`는 축에 정렬된 3D 상자를 검사한다. 모서리에 닿기만 하거나 음원 뒤에 있는 벽은 건너뛴다. 두 함수 모두 별도 물리 엔진 없이 쓸 수 있다. `physics3d` 기능과 Rapier를 쓰면 `world.ray(ray.listener, ray.delta())`를 실행하고 충돌 ID로 재질을 결정할 수 있다. 청취자와 음원 자신의 콜라이더는 차폐 검사에서 제외한다. [실제 벽 테스트](../../crates/rnkit-game/src/scene_sound/tests/live/occlusion.rs).
- **재질** · `Occlusion::WALL`은 진폭 35%, 저역 통과 필터의 차단 주파수 1,200Hz로 설정한 시작값이다. `Occlusion::new(0.65, Some(4_000))`은 진폭 65%, 차단 주파수 4kHz로 설정한다. 진폭 투과율은 0부터 1까지다. `None`을 주면 주파수 필터를 끈다. 0Hz와 잘못된 투과율은 생성자가 거부한다. 차단 주파수가 출력 샘플레이트의 절반 이상이면 필터를 우회한다. 장치가 바뀔 때 다시 계산한다.
- **실행 비용과 지연** · 세 번째 인자는 한 번에 검사할 선분 수다. 콜백 안에서 호출하는 물리 질의 횟수는 게임이 정한다. 보이는 공간 음원 중 거리상 들릴 수 있는 후보를 순환한다. 가려져서 재생되지 않은 반복 음원도 다시 확인한다. 후보가 계속 2,048개라면 32개씩 64틱에 한 바퀴다. 120틱에서 약 0.53초, 60틱에서 약 1.07초다. 빨리 움직이는 문, 짧은 일회성 음원처럼 첫 틱부터 정확한 결과가 중요하면 예산을 높인다. `usize::MAX`는 모든 후보를 확인한다. 큰 레벨에서는 물리 엔진의 공간 검색과 함께 사용한다.
- **재검사** · 아직 조사하지 않은 소리는 처음에 열린 경로로 취급한다. 0개를 요청하면 기존 판정을 유지한다. 일반 `sync`로 돌아가면 이전의 차폐를 해제한다. 숨김·범위 이탈·재시작·청취자와 같은 위치에서는 이전 벽을 잊는다. 재생 중인 보이스는 음량과 필터가 바뀌어도 재생 위치를 유지한다. 투과율이 0이거나 한도에서 밀려 취소된 반복음은 다시 선택될 때 처음부터 시작한다.
- **직접 재생** · `audio.play_occluded(request, path)?`와 `audio.position_occluded(voice, gain, pan, path)?`를 사용한다. 전달하는 gain에는 거리 감쇠까지 적용한다. 투과율은 엔진에서 한 번 곱한다. `audio.position`은 열린 경로로 복귀한다. [필터 검사](../../crates/rnkit-game-audio/src/tests/occlusion.rs)에서 작동 중인 단일 음원의 출력 주파수를 48→96→24→48kHz로 바꾸며 임펄스 응답을 비교한다. 차단 주파수에서 진폭은 저주파 진폭의 약 0.707배다.

## 부하와 오류 확인

Symphonia가 압축 데이터를 풀고 RNKit 믹서가 두 채널로 합성한다. Seedling이 관리하는 Firewheel 노드가 CPAL 출력 장치에 연결된다. Bevy는 월드와 시스템 실행 순서를 관리한다. 실제 경로는 [출력 노드](../../crates/rnkit-game-audio/src/output.rs)와 [장치 관리](../../crates/rnkit-game-audio/src/device.rs)에서 확인할 수 있다.

- 트랙은 전용 스레드에서 1,024~384,000 프레임의 버퍼를 채운다. 48,000프레임의 스테레오 f32 샘플은 약 375KiB이며 디코더 자체의 메모리는 별도다. 재생 콜백에서 파일을 열지 않는다.
- `audio.stats()`에서 활성 수, 최고 동시 수, 우선순위 회수·거절, 256개 명령 큐 포화, 스트림 데이터 부족, 디코더 오류를 확인한다. `audio.online()`은 일회성 요청을 받을 수 있는지 보여 준다. 물리 장치의 실제 구동 상태와 오류는 `DeviceStatus`의 `running`, `starts`, `failures`, `xruns`에서 확인한다.
- 장치 초기화에 실패하면 게임은 계속되고 기본 재시도 간격은 4초다. 장치를 감시하는 월드가 갱신될 때 재시도한다. 재생 중 장치가 없어지면 일회성 효과음은 거절하고 반복 요청은 큐 용량 안에서 대기시킬 수 있다.
- 화면의 월드를 닫은 뒤에는 남아 있는 핸들로 반복 재생을 요청해도 `AudioError::Offline`이 돌아온다. `online() == false`만으로는 일시적인 장치 중단과 화면 종료를 구분할 수 없다. `bank_released()`는 종료 후 그래프와 통계를 읽는 코드가 뱅크의 마지막 참조를 놓았을 때만 참이다. 앱이 별도로 복제해 보관한 클립과 운영체제의 출력 버퍼는 이 값에 포함되지 않는다.
- 고급 프로젝트는 `GameScene::install` 또는 `game_view().configure`에서 `audio::install`로 직접 구성할 수 있다. 같은 월드에 두 믹서를 등록할 수 없다.
- 현재 공간 음향은 스테레오 패닝과 거리 감쇠에 게임이 선택한 직접음 차폐와 고역 감쇠를 적용할 수 있다. HRTF, 반사와 공간별 잔향, 월드 전체의 자동 음향 베이크, 믹서 그래프 편집은 아직 지원하지 않는다.

## 재현

```sh
cargo test --locked -p rnkit-asset-compiler --lib
cargo test --locked -p rnkit-game-audio --features output --lib
cargo test --locked -p rnkit-game --features audio --test audio
cargo test --profile play --locked -p rnkit-game-audio --features output --lib -- --ignored --test-threads=1 --nocapture
cargo run --profile play --locked -p rnkit-game --features audio --example rnkit-game-view-audio
```

세 번째 명령은 실제 출력 장치가 필요하다. 마지막 명령은 macOS에서 [RNKit 내장 창](../../crates/rnkit-game/examples/view_audio.rs)을 열고 무음 PCM으로 상태를 확인한다. 다른 창에 입력을 보내지 않는다.

### 2026-12-30 Mac 측정

M1 Pro에서 장치를 연 월드 3회와 정책에 의한 출력 중지·재연결 3회를 확인했다. 48kHz 재연결 3회에서 장치가 보고한 실패와 xrun은 각각 0건이었다. 물리 케이블 탈착, 모바일 통화 중단, 들리는 소리의 음질, 입력부터 스피커까지의 지연은 이 검사로 판정할 수 없다.

같은 날 `play` 프로필로 256프레임씩 3,000블록을 합성했다. 아래 값은 CPU 믹서 한 번의 소요 시간이다. 48kHz에서 256프레임의 시간 예산은 5.33ms다. 디코딩·게임·장치 지연은 포함하지 않는다.

| 동시 재생 수 | 중앙값 | p95 | p99 | 최대 |
|---:|---:|---:|---:|---:|
| 1 | 1.33µs | 1.42µs | 1.50µs | 22.17µs |
| 8 | 8.29µs | 8.46µs | 10.88µs | 58.00µs |
| 24 | 23.42µs | 24.54µs | 39.71µs | 116.67µs |
| 64 | 61.92µs | 66.42µs | 86.50µs | 139.04µs |
| 128 | 126.13µs | 134.21µs | 166.75µs | 430.75µs |

## 중복 로더와 반복 진입 누수

### 원인과 수정

Seedling 0.9.0의 기본 `wav`와 `ogg` 기능은 Symphonium을 이용하는 별도 에셋 로더를 활성화한다. 해당 버전의 `src/sample/assets.rs`에서 `SampleLoader::new`가 설정을 `Box::leak`으로 보관한다. 새로운 Bevy 앱을 반복 생성하는 내장 화면에서 설정 객체가 앱 수명보다 오래 남았다. 그래픽을 제거하고 물리 장치까지 비활성화한 최소 구성에서도 매회 64·288·544·2,048·2,344바이트가 하나씩 남았다. 합계는 5,288바이트다.

[오디오 기능 선택](../../crates/rnkit-game-audio/Cargo.toml)에서 Seedling의 기본 기능을 끄고 `cpal`, `rand`, `reflect`만 사용한다. WAV와 Ogg Vorbis는 RNKit의 Symphonia 디코더로 처리한다. [의존성 검사](../../crates/rnkit-game/tests/dependencies.rs)가 내장·독립 호스트에서 `symphonium`, `firewheel-symphonium`의 유입을 검사한다. 애플리케이션에서 Seedling 기본 기능을 직접 추가하면 Cargo 기능 통합으로 다시 활성화될 수 있다. 최종 프로젝트에서 게임과 같은 기능을 선택한 `cargo tree --edges normal --prefix none` 결과에 `symphonium`과 `firewheel-symphonium`이 없는지 확인한다. 잠금 파일에는 선택 의존성이 남을 수 있다.

### 측정 결과

임시 진단 빌드에서 Rust 시스템 할당자에 전달한 요청의 크기와 해제량을 계측했다. 아래 표는 닫은 후 남은 Rust 할당의 합계다. 앱에 원래 존재하는 UI, 전역 캐시, 검사 코드의 상주분도 포함한다. [회차별 기록](results/embedded-audio-m1.json)에 조건과 운영체제 관측값을 함께 남겼다.

| 구성 | 10회 | 100회 | 250회 | 500회 |
|---|---:|---:|---:|---:|
| 수정 전, 장치를 끈 오디오 월드 | 718,571 B | 1,194,491 B | 미측정 | 미측정 |
| 수정 후, 장치를 끈 오디오 월드 | 665,027 B | 665,027 B | 미측정 | 미측정 |
| 수정 후, 실제 출력 장치만 연결 | 665,026 B | 665,026 B | 미측정 | 미측정 |
| 수정 전, 실제 내장 뷰와 출력 장치 | 900,336 B | 1,377,280 B | 미측정 | 미측정 |
| 수정 후, 실제 내장 뷰와 출력 장치 | 847,456 B | 848,480 B | 848,480 B | 848,480 B |

수정 후 내장 창은 10·50·100·250·500회에 모두 4,761개 할당을 유지했다. 10→100회 사이에는 1,024바이트 증가가 있었다. 500회 모두 씬의 약한 참조 만료, 출력 종료와 오래된 핸들의 재생 거부를 확인했다. 처음 세 번은 별도 일시정지·최소화·복원·유휴 동작을 시험하고, 이어진 회차는 출력이 진행된 후 종료했다.

수정 이전의 첫 `leaks` 실행은 시간 초과였다. 수정 뒤 500회에서 보고된 누수는 0건이지만 macOS가 디버깅과 메모리 열람 제한을 알렸다. OS 힙 관측은 비동기여서 250회에는 다음 창을 여는 구간과 겹쳤다. Rust 계측 범위 밖인 GPU·드라이버, iOS·Android·Windows에서 같은 결과를 가정할 수 없다.

PCM 경로 최적화 뒤 별도 반복 실행에서 포커스를 받지 않은 macOS 창의 첫 표시가 누락되어 재생이 일시정지된 사례를 재현했다. 초기 화면의 실제 표시 상태를 대조하도록 수정했다. 이후 내장 뷰 100회와 별도 프로세스 3회, 씬 음원 상태 추적을 추가한 빌드의 100회에서 재생과 해제 조건을 확인했다. 위 500회 표는 앞선 로더 수정 시점의 계측값이다. 이후 추가한 상태 추적 표는 믹서당 4~8KiB를 한 번 확보한다. 이 비용을 포함한 현재 바이너리의 총 상주 메모리로 이전 표를 사용하지 않는다.

### 종료와 참조 반환을 구분한 재검사

씬 음원 상태 추적과 종료 처리를 적용한 뒤 같은 M1 Pro에서 다시 500회 실행했다. 이때는 닫힌 화면이 요청을 거절하고 `bank_released()`가 참이 될 때까지 검사했다. 처음 세 개의 만료된 제어 핸들을 일부러 계속 보관했다. 장치가 잠시 사라져도 보관할 수 있는 재생 데이터와, 화면을 닫을 때 반드시 해제할 음원 뱅크를 구별하기 위해서다. 이 검사는 씬 안에서의 우선순위 선택을 추가하기 전의 무음 출력 경로를 측정했다.

| 확인 시점 | Rust 요청 크기 합계 | 살아 있는 할당 수 | 프로세스 상주 메모리 |
|---|---:|---:|---:|
| 10회 | 860,769 B | 4,764 | 223,536 KiB |
| 50회 | 860,769 B | 4,764 | 213,728 KiB |
| 100회 | 860,769 B | 4,764 | 177,808 KiB |
| 250회 | 860,769 B | 4,764 | 169,120 KiB |
| 500회 | 860,769 B | 4,764 | 172,560 KiB |

[검사 방법과 관찰값](results/scene-audio-m1.json). 500회 모두 종료 조건을 충족했다. 10회 이후 표의 시점마다 할당 크기별 개수도 일치했다. Rust 수치는 창을 내린 뒤 대기 중에 읽었고, RSS는 해제 신호 직후 별도 프로세스에서 관측했다. 동시 빌드와 운영체제의 메모리 압력, 네이티브 캐시도 RSS에 영향을 준다. GPU 자원과 네이티브 힙 각각의 소유 관계는 이 두 열만으로 판단할 수 없다.

다음 명령은 공개 예제에서 생명주기를 재검사한다. 임시 할당 계측기는 게임 패키지에 포함하지 않았다.

```sh
cargo run --locked --profile play -p rnkit-game --features audio --example rnkit-game-view-audio -- --cycles 500
```

### 장애물 처리 추가 후 재검사

[2026-12-30 M1 Pro 결과](results/audio-runtime-m1.json). 출력 장치 검사는 무음 PCM으로 재생 진행과 자원 반환을 확인한다. 청감과 스피커까지 걸리는 시간은 측정하지 않았다.

- **내장 뷰** · 위 공개 예제를 최신 `play` 빌드에서 실행했다. 500번 모두 씬 소멸, 오프라인 상태, 음원 뱅크 반환, 닫힌 핸들의 재생 거절을 확인했다. 처음 세 번은 화면 갱신을 멈춘 상태에서도 재생이 계속되는지, 일시정지·최소화에서 멈추는지, 복원하면 이어지는지 검사했다. 해제 신호 직후의 상주 메모리는 100·250·500회에 각각 233,152·234,176·231,200KiB였다. 이 실행에는 위 Rust 할당 계측기를 사용하지 않았다.
- **출력과 Studio** · 48kHz 기본 출력 재시작 검사 3회에서 각각 시작 2회, 실패와 장치 버퍼 오류 0회, 같은 음원 시작 1회였다. Studio의 재생·일시정지·숨김·복귀·정지를 5번 반복했다. 종료된 제어 핸들을 보관해도 뱅크가 해제됐다. 기본 크기와 작은 창에서 파일 선택 취소, 테스트 음원 등록, 속성 편집과 재생도 확인했다.
- **블록 합성** · 별도 계측 프로그램에서 Rust의 `System` 할당기를 감싸고 한 스레드에서 재생 명령을 보내기 직전부터 `Mixer::mix`가 끝날 때까지만 호출을 셌다. 1·32·128·256개 보이스 한도마다 첫 블록부터 256프레임씩 2,048블록을 처리했다. PCM 반복, Ogg 파일 스트리밍, 우선순위 교체, 차폐와 패닝, 속도·출력 주파수 변경, 중단과 재개를 포함했다. 8,192블록에서 할당·재할당·해제 호출은 모두 0회였다. 같은 계측기가 대조용 할당과 해제는 감지했다. 준비·종료, 별도 디코더 스레드, Firewheel과 장치 내부의 메모리는 포함하지 않는다.

## PCM 믹서 최적화 전후

위의 수명 검사를 마친 뒤 출력 샘플레이트와 원본 진행률이 일치하고 음량이 안정된 블록에 연속 합산을 적용했다. 서로 다른 속도에서도 음량이 유지되면 블록마다 한 번만 경로를 고른다. 속도를 바꾸거나 장치를 재연결해 소수점 재생 위치가 남으면 보간을 유지한다. 음량이 바뀔 때와 스트리밍에는 기존 처리 경로를 사용한다.

M1 Pro, Rust 1.97.1, `play` 프로필에서 동일 입력을 사용하고 두 실행 파일의 순서를 교차해 6쌍을 측정했다. 매번 처음 100블록을 제외하고 3,000블록을 재생했다. 표에는 **각 회차 p95의 중앙값**을 마이크로초로 표시한다. 최종 값은 [전체 비교 데이터](results/audio-blocks-m1.json)에서 구할 수 있다.

| 동시 수 | 원속도 이전 | 원속도 이후 | 속도 변경 이전 | 속도 변경 이후 |
|---:|---:|---:|---:|---:|
| 1 | 1.42 | 0.46 | 1.38 | 0.79 |
| 8 | 8.23 | 0.96 | 8.25 | 3.52 |
| 24 | 24.33 | 1.90 | 24.27 | 9.75 |
| 64 | 66.98 | 4.35 | 65.21 | 25.73 |
| 128 | 136.60 | 8.25 | 135.25 | 52.31 |

오프라인에서 같은 PCM을 여러 보이스가 참조하는 조건이다. 효과음 128개가 각기 다른 파일을 참조하거나 매 틱 새로 시작되는 경우, 에셋 읽기, 기기 출력, 게임 전체의 프레임 시간은 따로 측정해야 한다. 128개 변속 조건의 수정 후 최댓값은 527.42µs였다.

씬의 음원 상태를 추적하고 뱅크 종료를 구분한 뒤 [6쌍을 재측정](results/audio-blocks-scene-m1.json)했다. 같은 절차에서 동시 128개 원속도 블록의 p95 중앙값은 이전 130.35µs, 이후 8.33µs였다. 변속 조건은 128.58µs와 52.27µs였다. 이 측정도 이미 시작한 클립의 합성 시간만 포함한다.

## 다수의 위치 기반 음원과 이동하는 청취자

초기 구현에서는 하나의 슬롯을 두고 경쟁하던 두 반복 음원 중 처음 밀린 음원이 가까워져도 계속 들리지 않았다. 이제 [씬의 재생 후보 선택](../../crates/rnkit-game/src/scene_sound/runtime/selection.rs)은 같은 클립의 한도를 먼저 적용한 뒤 전체 한도를 적용한다. 과부하일 때 필요한 개수만큼 후보를 분할한다. 거리에 따라 좌우만 달라지면 재생 후보를 다시 계산하지 않는다. 취소와 시작이 같은 출력 블록에서 겹쳐도 이미 취소한 소리가 새 요청을 막지 않도록 했다.

[부하 검사](../../crates/rnkit-game/src/scene_sound/tests/load.rs)는 서로 다른 PCM 버퍼 64개를 여러 노드가 공유한다. 노드는 모두 감쇠 범위 안에 있고 최대 32개가 동시 재생된다. 한 번에 씬 동기화 1회와 48kHz 스테레오 256프레임 합성 1회를 실행한다. 각각 100회 준비 후 2,000회 측정했다. 표는 M1 Pro에서 빌드 순서를 교차한 [6쌍의 각 p95 중앙값](results/scene-sources-m1.json)이며 단위는 µs다.

| 음원 수 | 청취자 | 동기화 이전 | 동기화 이후 | 이후 합성 |
|---:|---|---:|---:|---:|
| 64 | 고정 | 0.79 | 0.38 | 2.46 |
| 64 | 이동 | 2.69 | 2.42 | 34.10 |
| 512 | 고정 | 7.88 | 2.56 | 2.62 |
| 512 | 이동 | 23.33 | 15.94 | 34.67 |
| 2,048 | 고정 | 82.79 | 10.62 | 2.75 |
| 2,048 | 이동 | 115.15 | 72.29 | 37.23 |

두 버전에 같은 음원 선택 규칙을 적용했다. 후속 빌드에서는 노드 ID를 매번 트리에서 찾던 부분을 인덱스와 ID 대조로 바꾸고 큐 순회 중 매번 반복하는 나머지 연산을 제거했다. 동기화 후 매번 바뀌는 위치가 믹서의 음량 보간 비용에 미치는 영향도 볼 수 있다. 모든 실행에서 동시 32개를 유지했고 큐 포화, 믹서 단계의 거절과 회수는 각각 0회였다. 씬의 후보 선택에서 대기한 음원은 이 수치에 포함되지 않는다. 변환 전파와 렌더링, 디코딩, 실제 출력은 측정에서 제외했다.

```sh
cargo test --locked --profile play -p rnkit-game --features audio --lib profile_authored_scene_audio -- --ignored --test-threads=1 --nocapture
```

## 장애물 판정과 음원 선택 비용

2026-12-30, Apple M1 Pro, Rust 1.97.1, `play` 프로필에서 [변경 전후 6쌍](results/audio-occlusion-m1.json)을 번갈아 실행했다. 표는 각 실행의 p95 중앙값을 µs로 표시한다. 비교 기준은 이동하는 청취자의 재선택을 지원하던 버전이다. 변경 후에는 음원별 투과율을 한 번만 계산하고 우선순위·전달 음량·기존 재생 여부·씬 순서를 정수 키 하나로 만든다. 키 배열은 씬을 바인딩할 때 준비한다.

음원 후보 2,048개, PCM 버퍼 64개, 재생 가능한 보이스 32개, 움직이는 청취자다. 한 번에 월드 변환을 읽는 동기화와 48kHz 스테레오 256프레임의 합성을 따로 쟀다. 각 실행은 100회 준비 후 2,000회 측정했다. 차폐 사용 시 청취자 앞 상자 하나와 각 선분의 교차를 검사했다.

| 설정 | 음원 동기화 | 믹서 한 블록 |
|---|---:|---:|
| 변경 전 | 68.54 | 37.04 |
| 변경 후, 일반 `sync` | 63.31 | 38.48 |
| 한 번에 32개 판정 | 63.46 | 38.27 |
| 한 번에 2,048개 판정 | 91.94 | 38.33 |

일반 경로의 동기화는 빨라졌고 같은 장면의 블록 합성은 약 1.44µs 늘었다. 원본과 같은 속도로 128개 보이스를 재생하는 별도 검사에서는 8.33→8.42µs, 속도를 다르게 한 조건에서는 52.79→53.08µs였다. 두 검사는 100회 준비 후 3,000블록씩 쟀다. 측정치에는 변환 계산, 파일 로딩, GPU 그리기, 운영체제 오디오 지연이 포함되지 않는다. Rapier의 벽 판정은 별도 기능 검사다. 상자 한 개 비용을 복잡한 물리 월드의 예산으로 사용하지 않는다. 이 비용을 잰 다음 믹서의 비어 있는 슬롯 선택에 쓰던 `unwrap()`을 패턴 매칭으로 바꿨다. [장치와 메모리 검사](#장애물-처리-추가-후-재검사)는 그 변경을 포함한다.

```sh
cargo test --profile play --locked -p rnkit-game --features audio --lib profile_occluded_scene_audio -- --ignored --nocapture --test-threads=1
cargo test --profile play --locked -p rnkit-game --no-default-features --features 2d,3d,window,audio,physics3d --lib rapier_obstacles
```

## Windows 기본 출력의 시작과 재연결

2026-12-31. [Windows 실행 기록](results/windows-runtime.json)의 `audio`에 Rust 1.97.1 MSVC의 출력 결과를 남겼다. 출력 장치를 직접 쓰는 두 검사와 측정을 포함한 세 검사를 별도로 실행했다. 각 실행에서 월드를 세 번 만들고 닫았다. 세 번의 재연결에서도 각각 출력 시작이 2회, 재생 요청에 따른 보이스 시작은 1회였다. 48,000Hz에서 최대 블록 크기는 480프레임이었고 장치 시작 실패, xrun, 믹서 언더런은 각각 0회였다.

SSH 세션 0에서 실제 Windows 기본 출력 장치에 무음 샘플을 보냈다. 480프레임은 10ms 분량의 샘플이다. 입력부터 스피커까지의 지연, 출력 품질과 실제 이어폰 교체는 따로 확인해야 한다. [검사 재현 방법](windows.ko.md#재현-방법)을 참고한다.
