# 처음 기획과 현재 RNKit 게임 엔진의 차이

[최초 9단계](design.ko.md) · [진행 기록](progress.ko.md) · [성능 기준](quality.ko.md) · [오디오 사용법](audio.ko.md)

2026-12-31 작업 트리를 기준으로 작성했다. **상용 게임 엔진 수준은 개발 목표다.** 현재는 RNKit 앱에 2D·3D 게임을 내장하고 독립 실행과 시뮬레이션에 같은 규칙을 쓰는 SDK, AppKit과 WinUI 3를 연결한 편집기와 빌드 도구가 있다. 제품의 완성도는 기능별 사용 경로와 실제 장치 검증으로 판정한다.

## 지금 위치

**2026-12-31 기준 9단계의 최적화와 제작 도구를 개발 중이다.** 6단계에서 프로젝트 코드를 Studio에 연결했고 7단계의 HUD, 파티클, [순찰과 경유점](studio.ko.md#씬에서-순찰-경로-만들기)을 편집하고 재생할 수 있다. 8단계에서 [두 명의 로컬 플레이](networking.ko.md#새-프로젝트에서-두-명으로-확인하기)와 [게임 실행 기록 비교](quality.ko.md#studio에서-느린-구간-찾기)를 연결했다. 9단계에서 [2D 시트](studio.ko.md#그림과-시트-애니메이션), [GLB 모델](studio.ko.md#3d-모델과-애니메이션)과 [물리](physics.ko.md)를 씬 편집과 연결했고 [2D 타일 편집](tiles.ko.md)·[저장한 씬의 이동 검사](quality.ko.md#저장한-씬의-이동-검사)를 두 데스크톱에서 확인했다. [CPU 비용 절감과 프로젝트 진단](quality.ko.md#10-9단계-개발자-진단과-패키지)도 검증 중이다. 기기별 수명·품질과 제작 흐름 검증은 각 단계에 남아 있다. 고급 렌더링은 [후속 작업](quality.ko.md#3d-화질-후속-작업)으로 두었다.

처음 목표인 범용 SDK·편집기·모바일과 데스크톱 출시까지의 진행도는 **약 50~55%**로 추정한다(2027-01-01 아침). 작업량을 재거나 출시일을 계산한 수치가 아니다. 서로 다른 기능의 성숙도를 비교하기 위해 9단계를 같은 비중으로 보았다. [품질 판정 기준](quality.ko.md)에 따라 초기 모듈, 재사용 가능한 API, 도구와 앱 통합, 대상 기기 검증, 반복 가능한 출시 순서로 평가한다. 규모와 지원할 장르가 바뀌면 다시 산정한다.

| 단계 | 추정 범위 | 평가 근거 |
|---|---|---|
| 1 | 60~70% | 하나의 앱에서 네이티브 UI와 게임을 함께 구동하고 이벤트를 주고받는다. |
| 2 | 45~55% | 여러 호스트에서 입력·렌더링·재부착을 검증했다. 휴대폰의 실제 프레임과 수명 검증이 남았다. |
| 3 | 65~75% | 하늘, 화면 효과, 재질 이미지, 빛줄기와 자동 해상도를 씬에서 편집한다. 모델 10,000개 장면을 M1 Pro에서 60장으로 그린다. 지형을 붓으로 만들고 물, 풀, 데칼을 놓는다. 기기별 품질 검증이 남았다. |
| 4 | 60~70% | 조인트, 여러 도형, 모델 모양 충돌체, 접촉점과 캐릭터가 두 차원에서 동작한다. 입력 장치별 제어감 검증이 남았다. |
| 5 | 45~55% | 여러 씬, 트윈, 잔향, 애니메이션 상태·혼합·부위별 동작, 손·시선·발의 목표, 소리 구역을 편집한다. 모바일 장치 검증이 남았다. |
| 6 | 40~50% | 위 기능을 모두 Studio에서 편집한다. 창 없는 1,500회 반복 편집을 확인했다. 실제 창의 장시간 사용과 복수 화면 검증이 남았다. |
| 7 | 45~55% | 경사·계단·여러 층 길찾기, 스크롤 목록, 한글과 여러 줄 글자가 추가됐다. 적의 행동을 문장으로 편집한다. 적과 플레이어가 사다리를 쓴다. 기기 검증이 남았다. |
| 8 | 35~45% | 유실 입력 복구, 두 컴퓨터 사이의 암호화 접속, 로그인과 저장을 확인했다. 공인 인터넷, 휴대폰, 부하와 보안 검토가 남았다. |
| 9 | 25~35% | 고급 렌더링의 기본 구성과 이미지 압축, 데스크톱 최적화를 Mac과 Windows에서 검증했다. 실제 폰의 측정과 출시 검증이 없다. |

[프로젝트 게임 실행](studio.ko.md#studio에서-프로젝트-게임-실행하기)은 편집한 씬과 컴포넌트를 실제 프로젝트의 규칙으로 실행하고 중지 후 편집으로 복귀하는 경로다. [단계별 격차](#단계별-격차)에 구현과 남은 과제를 구분했다.

[게임 조작 기록](studio.ko.md#버그가-난-조작을-다시-실행하기)은 **Input → Record → Save input**에서 시작한다. `rnkit game test --input-script`는 창을 열지 않고 한 주기 실행과 선택한 최종 카운터를 검사한다. `game profile`은 같은 파일로 그래픽을 포함한 실행을 측정한다. 실제 조작의 매 틱 처리는 셋 모두 SDK의 `SceneRunner`가 맡는다.

## 지금 어디까지 게임을 만들 수 있나

이 저장소에서 앱이 추가하는 패키지는 [`rnkit-game`](../../crates/rnkit-game/Cargo.toml) 하나다. 0.4.3의 Cargo 메타데이터에서 선택 기능과 플랫폼별 항목까지 세면 직접 의존하는 `rnkit-*` 일반 패키지는 24개다. 이 숫자는 출시 여부나 완성도를 나타내지 않는다. 기본 기능은 `2d`, `3d`, `window`, `native`다. 저장·시뮬레이션처럼 화면이 필요 없는 용도에는 기본 기능을 끌 수 있다.

| 작업 | Rust 앱에서 쓸 수 있는 범위 | Studio에서 할 수 있는 일과 남은 일 |
|---|---|---|
| 실행과 입력 | [`game_view`와 게임 루프](../../crates/rnkit-game/src/scene.rs), 명령·이벤트, 고정 틱과 화면 주기 분리 | 장면을 재생·정지·단계 실행한다. 신뢰하는 프로젝트는 `--with-game`으로 Rust 코드를 연결한다. 코드 변경 후에는 다시 빌드한다. |
| 화면과 콘텐츠 | [2D](../../crates/rnkit-render2d/src/lib.rs), [3D와 glTF](../../crates/rnkit-render3d/src/lib.rs), 재질과 그림자 | [2D 스프라이트와 시트](studio.ko.md#그림과-시트-애니메이션), [GLB와 내장 클립](studio.ko.md#3d-모델과-애니메이션)을 배치하고 [씬 렌더러](../../crates/rnkit-game/src/scene_render.rs)에서 재생한다. 메시 편집, 재질 그래프와 외부 리소스를 참조하는 glTF는 미지원이다. |
| 동작과 사운드 | `physics2d`·`physics3d`로 물리, `audio`로 출력, 애니메이션·AI·경로 탐색 API | 변환·속도·[강체·센서](physics.ko.md)·[플레이어·추적 카메라·터치 조작](studio.ko.md#움직이는-플레이어와-터치-조작)·사운드·[사용자 컴포넌트](studio.ko.md)를 편집한다. 충돌체를 마우스로 그리는 도구와 범용 애니메이션 그래프는 남아 있다. |
| 장면과 배포 | [장면·프리팹](../../crates/rnkit-game-scene/src/lib.rs), 자산 컴파일, 저장·복구·검증, 선택 기능 `net`·`net-lightyear`·`shader` | 프리팹 연결·동기화와 원본을 분리한 미리보기를 지원한다. 상용 프로젝트 배포·네트워크 부하·실기기 발열 및 장시간 메모리 검증은 별도 과제다. |

## Bevy 의존 범위

기술 선정 직후 첫 단계가 Bevy와 네이티브 호스트 통합이었다. [루트 Cargo.toml](../../Cargo.toml)에서 Bevy 기본 기능을 끄고 필요한 기능을 조합한다. 앱의 진입점은 [rnkit-game](../../crates/rnkit-game/src/lib.rs)이다.

| 맡은 일 | 현재 사용하는 코드 | RNKit에서 책임지는 부분 |
|---|---|---|
| ECS와 스케줄 | Bevy 0.20.1 | [고정 틱과 세션](../../crates/rnkit-game-core/src/schedule.rs), [씬 실행](../../crates/rnkit-game/src/scene.rs), [마운트별 명령과 이벤트](../../crates/rnkit-game/src/bridge.rs) |
| 렌더링 | Bevy 렌더 월드·스프라이트·텍스트·glTF·PBR, wgpu 30.0.2, Naga 30.0.2 | [프레임 요청과 휴면](../../crates/rnkit-gpu/src/frame.rs), Apple·Android·Windows 표면과 수명, 카메라·선택, 2D 드로잉, 3D 인스턴스 풀 |
| 물리 | 선택 기능인 bevy_rapier 0.37.0과 Rapier 0.36.1 | [2D 캐릭터와 타일](../../crates/rnkit-physics2d/src), [3D 접지와 질의](../../crates/rnkit-physics3d/src), 물리 시간을 게임 틱에 연결 |
| 오디오 | Symphonia 0.6.1, bevy_seedling 0.9.0, Firewheel 0.15.0, CPAL 0.18.2 | [디코딩·스트리밍·보이스·버스·기기 복구](../../crates/rnkit-game-audio/src), 게임뷰의 일시정지와 종료 |
| 동기화 | Lightyear 0.31.0의 메시지·전송·연결 모듈을 선택적으로 사용 | [프로토콜·입력 정렬·서버·예측·보정](../../crates/rnkit-game-net/src) |
| 제작과 데이터 | RNKit 네이티브 UI, 자체 문서·에셋·빌드 도구 | [씬·프리팹·이력](../../crates/rnkit-game-scene/src), [에셋](../../crates/rnkit-game-assets/src), [Studio](../../tools/rnkit-studio), [명령행](../../tools/rnkit/src/game) |

Bevy에 대한 결합은 ECS보다 넓다. 렌더 월드를 교체하려면 렌더 준비와 파이프라인, 카메라, 재질, GPU 자원 회수와 플랫폼 어댑터를 다시 연결해야 한다. 저수준 확장 API와 일부 공개 수학 타입도 Bevy 계열이다. 렌더링·물리·오디오 선택과 공통 앱의 의존성 분리를 [계약 테스트](../../crates/rnkit-game/tests/dependencies.rs)에서 점검한다. 로컬 패치는 [vendor/game](../../vendor/game)에 있다.

### 실제로 포함되는 의존성

2026-12-30 macOS 작업 트리에서 `cargo tree --locked --offline --edges normal`로 확인했다. 아래 표는 기능 구성을 바꿨을 때의 대조 결과다. 선택 기능이 잠금 파일에만 존재할 수 있어서 실제 앱에 연결된 패키지를 기준으로 삼았다.

| 빌드 대상 | Bevy ECS | Bevy 렌더러와 wgpu | RNKit 오디오 출력 | Rapier·Lightyear |
|---|---|---|---|---|
| 일반 `rust-native-kit` | 없음 | 없음 | 없음 | 없음 |
| `rnkit-game --no-default-features` | 있음 | 없음 | 없음 | 없음 |
| 위 구성에 `--features audio` | 있음 | 없음 | 있음 | 없음 |
| `rnkit-studio --no-default-features` 검사기 | 있음 | 없음 | 없음 | 없음 |
| `rnkit-game` 기본 기능에 `audio,physics2d,physics3d,net-lightyear,shader` | 있음 | 있음 | 있음 | 있음 |

오프라인 믹서인 `rnkit-game-audio`는 기본 설정에서 Bevy 없이 동작한다. 장치 출력을 켜야 Seedling·Firewheel·CPAL이 연결된다. 위 구성에서 `bevy_audio`, Rodio, Kira와 Symphonium은 모두 제외됐다. 앱과 SDK에 Studio가 연결되지 않으며, Studio 검사기는 장치 출력 없이 Symphonia로 원본을 검증한다. 디코딩에는 Symphonia를 쓴다. 이 표는 SDK의 의존 방향을 보여 준다. 파일 크기나 실행 성능 비교는 따로 측정한다.

### 오디오를 별도로 구현하는 이유

짧은 효과음과 긴 트랙은 디코딩과 메모리 사용 방식이 다르다. 게임은 같은 재생 핸들로 우선순위, 동시 재생 수, 장벽에 따른 소리 변화, 일시정지와 종료를 제어해야 한다. [Symphonia를 사용하는 로더](../../crates/rnkit-game-audio/src/media.rs)가 PCM을 준비하고 [RNKit 믹서](../../crates/rnkit-game-audio/src/mixer.rs)가 스테레오 블록을 만든다. [출력 어댑터](../../crates/rnkit-game-audio/src/output.rs)는 Seedling이 관리하는 Firewheel 그래프에 믹서를 노드 하나로 연결한다. [재연결 상태](../../crates/rnkit-game-audio/src/device.rs)와 마운트별 일시정지를 분리한다.

따라서 현재는 이 구성을 유지한다. 여러 출력 계층을 함께 켜면 장치 소유권과 일시정지, 재개 순서가 겹친다. Kira·Rodio와의 동일 조건 성능 비교는 진행하지 않았다. 다른 백엔드를 검토할 기준은 실제 폰에서의 지연과 복귀 실패, 반복 진입 때 남는 메모리, 필요한 공간 음향과 편집 기능을 감당하는 비용이다. [Mac에서 확인한 범위](audio.ko.md#장애물-처리-추가-후-재검사)와 모바일에서 확인할 항목을 구분한다.

## 앱에서 쓰는 패키지와 소스 위치

[처음 정한 목록](design.ko.md#기술-선정-뒤-제안한-패키지-경계)을 `cargo metadata --locked --no-deps --format-version 1`의 워크스페이스 멤버와 대조했다. 루트의 라이브러리 22개와 도구 5개가 모두 있다. 여기에 [Apple](../../platforms/apple/rnkit-game-apple/src)·[Android](../../platforms/android/rnkit-game-android/src)·[Windows](../../platforms/windows/rnkit-game-windows/src)의 네이티브 어댑터가 연결된다. 아래 링크에서 각 기능의 실제 코드를 확인할 수 있다. 기능별 완성도와 미검증 항목은 다음 표에 표시했다.

| 구분 | 구현 위치 | 앱에서 쓰는 이름의 예 |
|---|---|---|
| 앱과 시뮬레이션 | [SDK](../../crates/rnkit-game/src) · [틱과 세션](../../crates/rnkit-game-core/src) · [호스트](../../crates/rnkit-game-host/src) · [씬 문서](../../crates/rnkit-game-scene/src) · [입력](../../crates/rnkit-game-input/src) | `game_view`, `GameScene`, `level`, `input` |
| 그래픽 | [GPU](../../crates/rnkit-gpu/src) · [공통 렌더링](../../crates/rnkit-render/src) · [2D](../../crates/rnkit-render2d/src) · [3D](../../crates/rnkit-render3d/src) · [셰이더](../../crates/rnkit-shader/src) | `gpu`, `render`, `sprites`, `model`, `shader` |
| 움직임과 표현 | [2D 물리](../../crates/rnkit-physics2d/src) · [3D 물리](../../crates/rnkit-physics3d/src) · [애니메이션](../../crates/rnkit-game-animation/src) · [오디오](../../crates/rnkit-game-audio/src) · [UI](../../crates/rnkit-game-ui/src) · [파티클](../../crates/rnkit-particles/src) | `physics2d`, `physics3d`, `animation`, `audio`, `ui`, `particles` |
| 데이터와 게임 규칙 | [에셋](../../crates/rnkit-game-assets/src) · [길 찾기](../../crates/rnkit-game-navigation/src) · [AI](../../crates/rnkit-game-ai/src) · [네트워크](../../crates/rnkit-game-net/src) · [저장](../../crates/rnkit-game-save/src) · [검사](../../crates/rnkit-game-inspect/src) | `assets`, `navigation`, `ai`, `net`, `save`, `inspect` |
| 별도 제작 도구 | [Studio](../../tools/rnkit-studio/src) · [빌드](../../tools/rnkit-game-build/src) · [에셋 변환](../../tools/rnkit-asset-compiler/src) · [프로파일러](../../tools/rnkit-game-profiler/src) · [셰이더 변환](../../tools/rnkit-shader-compiler/src) | [명령행 도구](../../tools/rnkit/src/game)에서 호출 |

앱은 Cargo에서 `rnkit-game` 하나를 추가하고 Rust에서 `rnkit_game`을 가져온다. 예를 들어 이 저장소의 `examples/<앱>`에서 RNKit 내장 2D 뷰와 소리를 함께 쓸 때는 다음과 같이 설정한다.

```toml
[dependencies]
rnkit-game = { path = "../../crates/rnkit-game", default-features = false, features = ["native", "2d", "audio"] }
```

- [기본 구성](../../crates/rnkit-game/Cargo.toml)은 `2d`, `3d`, `window`, `native`다. 소리가 필요하면 `audio`를 켠다. 음원을 등록한 뷰에서만 출력 장치를 연다.
- `physics2d`와 `physics3d`로 각 차원의 Rapier 통합을 켠다. 기본 이동·공간 질의 도구는 별도로 쓸 수 있다. `net`은 동기화 코드를, `net-lightyear`는 여기에 Lightyear 연결 모듈을 추가한다.
- 이 버전은 로컬 경로 의존성으로 사용한다. 별도 워크스페이스에서는 렌더러 [패치](../../vendor/game/README.md)도 최상위 Cargo.toml에 필요하다. [설치 방법](../../crates/rnkit-game/README.md#add-a-game-view-to-an-app)에 따라 `rnkit game add --project <앱> --dimension 2d --audio --dry-run`으로 변경 내용을 확인하고 `--dry-run`을 빼면 적용된다.

**독립 앱 확인** · 2026-12-30. 별도 Cargo 워크스페이스에서 일반 RNKit 앱에 앞의 명령을 두 번 실행했다. 미리보기에서는 파일을 보존했고 두 번째 적용 후 설정도 같았다. `cargo tree`에서 2D와 오디오를 고르면 3D 렌더러와 PBR이 빠졌다. 이후 같은 앱에 `--dimension 3d --physics --net lightyear`를 적용하니 기존 2D와 소리를 유지하면서 3D, Rapier 3D와 Lightyear가 들어왔다. 2D·오디오만 켠 독립 프로젝트에서는 [오디오 문서](audio.ko.md)의 네 예제와 `#[screen]` 내부 `game_view`가 macOS용 `cargo check`를 통과했다.

## 단계별 격차

| 단계 | 실제로 사용할 수 있는 기능 | 남은 대표 과제 |
|---|---|---|
| 1. 호스트 | RNKit 레이아웃, `game_view`, 독립 창, 창 없는 시뮬레이션과 타입 지정 이벤트 | 여러 뷰를 함께 띄운 상태에서 플랫폼별 장시간 실행 및 자원 예산 |
| 2. 루프와 표면 | 틱과 표시 분리, 연속·필요 시·적응형·정지 모드, 네이티브 크기·배율 변경, 입력 취소, [Android 500회 반복 종료와 별도 표시 통계](android.ko.md) | 실기기 60·120Hz, 복귀·발열·입력 지연. 장시간 네이티브 메모리와 GPU 드라이버 잔류량 추적 |
| 3. 2D·3D | 아틀라스·텍스트·도형·카메라, 메시·뼈대·인스턴스·물 재질, 3D 위 2D 오버레이, [씬 조명·그림자·안개](studio.ko.md#조명-배경과-안개), [거리별 표시](studio.ko.md#멀리-있는-물체를-가볍게-그리기), [타일맵 편집과 배경 청크 스트리밍](tiles.ko.md), [2D 빛과 그림자](studio.ko.md#2d-화면에-빛과-그림자-넣기), [하늘과 화면 효과](studio.ko.md#하늘과-화면-효과), [도형 재질](studio.ko.md#도형에-재질-붙이기), [자동 해상도](studio.ko.md#프레임이-떨어질-때-해상도를-자동으로-낮추기), [지형](studio.ko.md#언덕과-골짜기-만들기), [데칼](studio.ko.md#바닥과-벽에-그림-붙이기), [물](studio.ko.md#호수와-바다), [풀밭과 숲](studio.ko.md#풀밭과-숲) | 대규모 3D 및 기기별 품질 검증 |
| 4. 물리·제어 | Rapier 두 차원 선택, [강체·센서·레이어와 충돌 확인](physics.ko.md), [로컬·스크립트 캐릭터](runtime.ko.md#씬-캐릭터와-추적-카메라), 점프·이동 발판, 캡슐·경사면·계단 질의, 추적·궤도 카메라, [여러 도형의 강체](physics.ko.md#여러-도형으로-된-물체-만들기), [여섯 종류의 조인트](physics.ko.md#물체를-서로-연결하기), [모델 모양의 충돌체](physics.ko.md#모델-모양-그대로-부딪히기), [접촉점 조회와 표시](physics.ko.md#닿은-자리와-세기-알아내기) | 실제 입력 장치별 반응 측정 |
| 5. 콘텐츠 | 번들·에셋 캐시·이미지 스트리밍, [GLB 로더와 클립 선택](studio.ko.md#3d-모델과-애니메이션), 애니메이션 전환·이벤트·루트 이동, 스테레오 믹서와 스트리밍, [씬 음원·청취자와 Studio 미리보기](audio.ko.md#씬-음원과-청취자), [장애물에 따른 감쇠와 필터](audio.ko.md#벽과-문-뒤에서-들리는-소리), [잔향 구역](audio.ko.md#방과-동굴의-울림), [씬 전환과 에셋 교체](studio.ko.md#여러-씬을-만들고-넘어가기), [트윈](studio.ko.md#코드-없이-움직이는-물체-만들기), [애니메이션 상태와 혼합, 부위별 동작](studio.ko.md#상황에-맞춰-애니메이션-바꾸기) | 모바일 출력 장치 전환 검증 |
| 6. Studio | 씬 트리·선택·변환·프리팹·이력·저장·복구·별도 재생 월드. [2D 창](screenshots/studio-2d.webp)·[3D 창](screenshots/studio-3d.webp)·[GLB 클립 선택](screenshots/studio-model-3d.webp)·[오디오 속성](screenshots/studio-audio.webp)·[2D 음향 범위](screenshots/studio-audio-2d.webp)·[3D 음향 범위](screenshots/studio-audio-3d.webp) · [프로젝트 속성 편집](screenshots/studio-components.webp) · [Windows 호스트](../../tools/rnkit-studio/hosts/windows) | macOS 창과 단축키, 로그인한 Windows 창과 버튼·컴포넌트 저장을 검증했다. Windows의 물리 입력 지연, 전환 중 종료 원인, 복수 화면·장시간 편집 검증이 남아 있다 |
| 7. 게임 제작 | 그리드·표면 경로 탐색과 흐름장, [2D 타일 벽 우회와 막힌 지점 표시](studio.ko.md#2d-순찰이-벽을-돌아가게-만들기), [3D 고정 바닥의 벽 우회](studio.ko.md#3d에서-벽을-피해-순찰하기), [경사로·계단·여러 층, 사다리와 점프](studio.ko.md#경사로-계단과-여러-층을-오가기), 행동 트리와 [문장으로 쓰는 적의 행동](studio.ko.md#적의-행동을-문장으로-정하기), [씬 파티클과 HUD](gameplay.ko.md), [스크롤 목록](gameplay.ko.md#긴-목록을-스크롤하기), [여러 줄 글자](gameplay.ko.md#여러-줄-글자), 다중 터치·키 포커스, [Studio에서 순찰·추적 설정과 시점별 확인](studio.ko.md#씬에서-순찰-경로-만들기) | 기기별 복합 화면 검증 |
| 8. 네트워크·계측 | 서버 틱·순서 보장·예측·보정, [유실된 입력 되살리기](networking.ko.md#유실된-입력을-되살리고-밀린-입력을-따라잡기), [한 명령으로 두 창 실행](networking.ko.md#로컬-서버와-게임-창을-한-번에-열기), [로컬 클라이언트와 프로젝트 서버](results/local-multiplayer-mac.json), [암호화 접속·로그인·계정별 저장](networking.ko.md#인터넷으로-함께-하기), Studio에서 게임의 구간별 CPU 기록과 비교, [동일한 고정 틱 입력으로 테스트와 패키지 측정](quality.ko.md#같은-입력으로-게임-테스트와-프로파일링) | 공인 인터넷·모바일 전환·운영 규모와 보안 검토. Windows의 화면 표시 시각과 Android 기기의 GPU 시간축 |
| 9. 최적화 | 셰이더 변환, 계측과 [Mac 실제 표시 시각](timing.ko.md), [CPU·GPU·화면의 같은 시간축과 반응 설정](quality.ko.md#입력이-화면에-보이기까지), 캡처·빌드 도구, [씬·HUD CPU 비용과 설정 진단](quality.ko.md#10-9단계-개발자-진단과-패키지) | 실제 폰과 Windows 하드웨어에서 프레임 예산 및 반복 해제 검증 |

실행 창에서 내장 도형을 편집하고 미리보는 범위와, 사용자의 임의 Rust 컴포넌트·셰이더·네트워크 코드까지 Studio에서 그대로 실행하는 범위는 다르다. 프로젝트의 미등록 컴포넌트는 문서에 남기고 미리보기 생략 수를 표시한다. `--with-game`으로 프로젝트를 연결하면 문서를 저장하기 전에도 해당 게임의 로더와 규칙을 실행한다. Rust 소스 변경은 다시 컴파일해야 한다.

## 2026-12-31 두 데스크톱에서 확인한 엔진 동작

[Windows 실행 기록](results/windows-runtime.json)과 [합성 픽셀](results/panel-composition.json)에 네이티브 빌드·테스트·장치 조건을 남겼다. 로그인한 WinUI 창의 편집·저장과 DXGI 행렬도 확인했다. DXGI가 보고한 표시 이력을 표본으로 기록했다. 모니터 빛의 변화와 물리 입력부터의 지연은 측정하지 않았다. [재현 방법과 해석](windows.ko.md)을 참고한다.

## 2026-12-30 런타임을 연결하면서 확인한 문제

- Studio의 `--check`와 새 템플릿의 `rnkit game build`에서 [같은 짧은 클립 기준](../../tools/rnkit-asset-compiler/src/lib.rs)을 검사한다. [2D·3D CLI 기록](results/scene-audio-checks-m1.json)에서 정상 256프레임은 2,048바이트로 계산했고 480,001프레임은 자원 ID를 표시하며 차단했다. 이전 파일의 바이트와 수정 시각은 유지됐다. 게임이 직접 스트리밍하는 자원은 `rnkit.audio_source`에 연결하지 않는 한 이 한도에서 제외된다.
- [Studio의 오디오 편집](studio.ko.md#씬에-소리-연결하기)과 SDK가 같은 씬 컴포넌트를 읽는다. 2D·3D 프로젝트 템플릿은 각각 원본과 번들에서 음원을 준비할 수 있다. 기존 프로젝트는 [씬 재생 API](../../crates/rnkit-game/src/scene_sound/runtime.rs)를 직접 연결한다.
- 재생 한도를 넘긴 씬에서 움직이는 청취자가 가까워진 반복 음원을 들을 수 없었다. [씬의 음원 선택](../../crates/rnkit-game/src/scene_sound/runtime/selection.rs)으로 전체·클립별 한도를 반영해 다시 선택한다. 음원 2,048개 중 32개를 재생한 [오프라인 계측](results/scene-sources-m1.json)에서 이동하는 청취자의 동기화에 걸린 시간은 p95 중앙값 72.29µs였다. 실제 음향 장치에 내보내는 시간과 렌더링은 포함하지 않았다.
- [내장 뷰 설정](../../crates/rnkit-game/src/view.rs)에서 오디오 준비가 빠져 있었다. `GameScene::prepare_audio`에서 음원을 등록하면 내장 뷰에 믹서와 출력 그래프가 설치된다. [공개 SDK 테스트](../../crates/rnkit-game/tests/audio.rs)로 준비 실패와 서버의 무음 실행을 구별한다.
- 기본 Seedling 음원 로더의 영구 할당이 월드당 5개, 총 5,288바이트였다. 해당 선택 기능을 끈 뒤 500회 반복했다. Mac에서 100·250·500회 해제 직후의 Rust 할당은 848,480바이트로 같았다. 종료와 뱅크 반환을 분리한 [이후 검사](results/scene-audio-m1.json)에서는 10·50·100·250·500회가 모두 860,769바이트였다. 두 실행은 서로 다른 시점의 바이너리다. [원인과 측정 범위](audio.ko.md#중복-로더와-반복-진입-누수)를 함께 확인한다.
- 포커스를 받기 전에 열린 Mac 창에서 이미 표시된 게임이 계속 일시정지되는 현상을 재현했다. [첫 표시 처리](../../platforms/apple/rnkit-game-apple/src/view.rs)를 보완하고 내장 창 생성·해제 100회와 별도 프로세스 재시작을 확인했다.
- [PCM 믹서](../../crates/rnkit-game-audio/src/mixer.rs)에서 속도와 음량이 일정한 구간의 반복 계산을 줄였다. M1 Pro, 48kHz, 256프레임, 원속도로 재생한 동일 클립 128개를 섞을 때 여섯 차례 p95의 중앙값이 136.60µs에서 8.25µs로 줄었다. [전체 결과](results/audio-blocks-m1.json)는 오프라인 합성 시간이다. 장치 지연과 게임 프레임 성능은 별도로 측정해야 한다.

## 재확인

```sh
cargo tree --locked -p rnkit-game --features audio,physics2d,physics3d,net-lightyear,shader --edges normal
cargo test --locked -p rnkit-game --no-default-features --test dependencies
cargo test --locked -p rnkit-game-audio --lib
cargo test --locked -p rnkit-game-audio --features output --lib
cargo test --locked -p rnkit-game --features audio --lib --test audio
cargo test --locked --profile play -p rnkit-game --features audio --lib profile_authored_scene_audio -- --ignored --nocapture
```

첫 명령은 기능을 모두 켠 소비자 구성을 보여 준다. 보통의 게임에서 어떤 모듈이 포함되는지는 해당 앱의 Cargo 기능 선택으로 결정된다. 의존성 검사와 실제 기기에서의 동작은 각각 따로 기록한다.
