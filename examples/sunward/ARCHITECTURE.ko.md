# RNKit 2D·3D 게임 엔진 기술 선정안

2026-12-30 · macOS Apple Silicon · 현행 RNKit 0.4.3 소스 기준 · 설계 검토용

> 이 문서는 초기 기술 검토 시점의 후보와 실험을 기록한 자료다. 이후 구현은 Rust 1.97.1을 고정하고 별도 게임 워크스페이스에서 검증했다. 실행 결과와 남은 제약은 [검증 기록](VALIDATION.ko.md)을 참고한다.

## 2026-12-30에 구현한 범위

실제 구성은 [Cargo.toml](Cargo.toml)과 [Cargo.lock](Cargo.lock)에 고정했다. 아래 1~6절은 처음 비교한 후보와 실험을 보존한다. 도입한 모듈과 이후 후보를 구분할 때는 이 표를 먼저 본다.

| 영역 | 직접 사용하는 코드 | RNKit에서 관리하는 코드와 이유 |
|---|---|---|
| 실행 | Bevy 0.20.1의 앱, ECS, 스케줄, 작업 풀 | [Session](src/lib.rs)이 입력을 모으고 초당 60틱으로 진행한다. 긴 정지 뒤 한 프레임에 최대 6틱만 처리해 UI 정지를 줄인다. 100ms를 초과한 경과 시간은 포기하므로 장시간 과부하 시 게임 시간이 느려질 수 있다. |
| 그래픽 | Bevy 렌더러와 그 안의 wgpu 30.0.2, 독립 창에는 winit 0.30.13 | [2D](src/sprites.rs) 정적 사각형과 [3D](src/model.rs) 블록을 각각 하나의 메시로 묶을 수 있게 했다. 변하는 물체는 별도로 갱신한다. 3D 캐릭터는 glTF 장면과 애니메이션을 사용한다. |
| 셰이더 수명 | bevy_shader와 bevy_sprite_render 0.20.1에 [로컬 수정 두 건](vendor/README.md) 적용 | 두 게임뷰가 서로 다른 앱으로 실행된다. 셰이더 라이브러리는 해당 월드가 소유하며, 닫은 뷰가 해제되고 옆 뷰가 유지되는지 [별도 검사](src/shader_lifetime.rs)한다. |
| 네이티브 뷰 | RNKit 0.4.3의 레이아웃과 상태 관리 | [Apple](apple/src/lib.rs)은 UI 스레드에서 뷰별로 프레임을 보낸다. [Android](android/src/surface.rs)는 TextureView와 게임별 렌더 스레드를 연결한다. 창 핸들, 터치, 화면 변경과 자원 해제 순서는 플랫폼에 맞춰 작성했다. Windows는 독립 실행 창까지 구현했다. |
| 크기와 입력 | RNKit에서 `.fill()`, `.grow(1)`, `.dimensions(w, h)`로 바깥 크기를 정한다. | [GameViewport](src/viewport.rs)가 카메라와 터치 좌표를 맞추고 [샘플 레이아웃](gallery/src/layout.rs)이 그리기와 클릭에 같은 영역을 사용한다. 이 경로에는 Taffy와 bevy_ui가 필요 없다. 게임 안에 독립적인 Flexbox 또는 Grid 위젯 트리를 만들 때 다시 검토한다. |
| 물리와 소리 | 선택 기능으로 bevy_rapier2d·3d 0.37.0, bevy_seedling 0.9.0 | 두 샘플의 점프, 대시와 타격은 [게임 규칙](rules/src/lib.rs)에서 계산한다. 실제 물리 플러그인의 별도 검사는 [통합 테스트](tests/physics.rs)에 있다. 데스크톱 효과음은 `--sfx`로 켠다. |
| 제작 | PNG 0.18.1, Bevy 자산 로더 | [맵 문서](level/src/lib.rs), [편집](gallery/src/editor.rs), [스프라이트 교체](gallery/src/strip.rs), [프로젝트 생성](../tools/rnkit/src/game.rs)을 직접 관리한다. 맵과 플레이어 PNG를 빌드에 넣고 실행 중 저장본은 프로젝트별로 분리한다. |
| 대전 | Rust 표준 라이브러리 UDP | 두 플레이어가 같은 PC에서 서버의 게임 상태를 받는 [로컬 대전](gallery/src/online.rs)까지 검증했다. 실서비스의 인증, 매칭, 네트워크 지연 보정은 범위에 들어 있지 않다. |

현재 유지하는 외부 수정은 Bevy의 셰이더 수명 관련 두 곳과 [wgpu-hal의 Android Vulkan 경로](vendor/README.md) 두 곳이다. Android 에뮬레이터의 드라이버 동작을 별도 앱으로 재현한 뒤 wgpu-hal에서 명령 풀을 파괴하기 직전에 버퍼를 일괄 반환했다. 추가로, 장시간 그릴 때 디스크립터 풀이 커지던 ranchu 에뮬레이터에서는 누적 할당이 1,024회에 이른 풀을 완전히 비운 뒤 다음 사용 시 교체한다. 그 외에는 Bevy와 wgpu의 공개 API로 연결하고 RNKit과 운영체제가 만나는 부분을 직접 작성했다. 다른 그래픽 패스에서 문제가 생기면 프로파일과 최소 재현 장면을 먼저 확보하고 해당 부분만 별도로 교체할 수 있는지 확인한다.

### 작은 게임과 내장 게임뷰의 비용

- [Apple 내장 뷰](apple/src/lib.rs)는 iOS의 `layerClass`와 macOS의 `makeBackingLayer`로 게임뷰 자체에 `CAMetalLayer`를 지정한다. wgpu가 이 레이어를 그대로 사용하므로 추가 레이어와 크기·배율 관찰자가 필요 없다. 일반 뷰에 Metal 하위 레이어를 자동으로 붙이던 경로에서는 뷰가 사라진 뒤에도 작은 네이티브 할당이 반복해서 늘었다. 게임을 제외한 최소 예제와 [실행 기록](VALIDATION.ko.md)에서 두 방식을 비교했다. 레이아웃은 RNKit이, 실제 그리기 해상도와 입력 좌표의 배율은 `FrameDriver`가 관리한다.
- [Apple 자동 재생](apple/src/display.rs)은 iOS와 macOS 14 이상에서 `CADisplayLink`를 사용한다. 이전 macOS에서는 뷰마다 타이머를 두고 게임뷰가 닫히면 정지한다. 종료 시에는 먼저 게임 콜백의 참조를 떼고 갱신 소스를 무효화한다. 프레임을 관찰하던 중 닫으면 해당 프레임이 끝난 뒤 이전 게임의 소유권이 사라진다. 새로 연 게임은 별도 상태를 사용한다. 직접 갱신하는 `FrameDriver::view`에서는 자동 재생을 만들지 않는다.
- [프레임 스케줄](src/host.rs)을 설정하는 함수는 앱이 선택해서 쓴다. Android 샘플은 기본 업데이트와 렌더링 단계 안의 작은 시스템을 순차 실행한다. 별도의 렌더 스레드, 자산 로딩 작업 풀, 사용자가 추가한 스케줄은 유지한다. Android 에뮬레이터에서 같은 3D 장면으로 실행 순서를 앞뒤로 바꿔 측정했을 때 기본 실행은 평균 42.94·42.71 FPS, 순차 실행은 60.01·59.98 FPS였다. 물리나 AI 계산량이 큰 게임과 실기기에서는 두 설정을 직접 비교한다.
- [3D 카메라](gallery/src/view.rs)는 같은 출력 대상에 마지막으로 그리는 2D HUD 카메라에 최종 화면 복사를 맡긴다. 카메라 하나만 쓰거나 서로 다른 대상에 그리는 경우에는 각 출력의 마지막 복사를 유지해야 한다.
- Android에서 `ro.kernel.qemu=1`과 `ro.hardware.vulkan=ranchu`가 함께 확인되면 렌더 패스 사이에 준비된 명령을 제출한다. GPU 완료를 기다리지 않는다. 첫 게임을 켜 둔 채 두 번째 뷰를 열고 닫은 뒤의 네이티브 힙 증가량은 같은 크기의 뷰로 비교한 실험에서 약 34.5 MiB에서 16.2 MiB로 줄었다. 이 정책은 에뮬레이터의 명령 버퍼 재사용 특성에 맞췄다. 물리 장치에서는 기본 제출 순서를 쓴다.
- 네이티브 객체의 원래 스레드에서만 실행해야 하는 정리는 [ThreadBound](../crates/rnkit-thread-bound/src/lib.rs)가 담당한다. 반환한 슬롯 안에 다음 빈 슬롯 번호를 넣어, 뷰가 닫힐 때 반환 목록용 배열이 따로 자라지 않게 했다. 마지막 객체를 놓은 스레드와 실제 값이 정리되는 스레드는 다를 수 있다. [수명 검사](diagnostics/README.ko.md)는 닫는 순간과 유휴 상태를 따로 측정한다.

### 현재 기능 조합별 의존성

macOS ARM64에서 게임용 잠금 파일로 확인했다. `game/`에서 `cargo tree --locked --offline -p rnkit-game --no-default-features --edges normal --prefix none`을 실행하고 조합별로 `--features`를 추가했다. 루트 패키지를 빼고 같은 이름과 버전을 한 번만 셌다. 개발용·빌드용 의존성과 다른 운영체제 전용 패키지는 제외했다.

| 기능 조합 | 패키지 수 | 선택한 경로 |
|---|---:|---|
| 기능 없음 | 98 | 창과 GPU가 필요 없는 시뮬레이션 |
| `window,2d` | 333 | 스프라이트와 2D 렌더링 |
| `window,3d` | 345 | PBR과 glTF |
| `window,2d,3d` | 348 | 두 렌더러를 한 앱에 포함 |
| 위 조합에 `physics2d,physics3d` 추가 | 375 | 두 Rapier 월드 |
| 위 렌더러 두 개에 `audio`만 추가 | 397 | Seedling과 오디오 출력 |

두 렌더러를 결합하면 3D 단독보다 패키지가 3개 더 필요하다. 반대로 서버에서는 렌더러를 제외해 250개를 덜 가져온다. 일반 RNKit CLI의 의존성에는 게임 SDK, Bevy, wgpu가 들어오지 않는다. 패키지 수만으로 바이너리 크기, 첫 빌드 시간 또는 GPU 비용을 예측할 수 없다. 검증 결과는 [실행 기록](VALIDATION.ko.md)을 참고한다.

기본 Sunward 앱은 위와 같은 기준에서 `-p rnkit-gallery`와 각 운영체제의 `--target`으로 다시 확인했다. macOS 350개, Windows x64 348개, iOS와 iOS 시뮬레이터 각각 345개, Android ARM64 352개였다. Android의 네이티브 내장 예제인 `rnkit-host-android`는 394개였다. 이 값은 Cargo가 선택한 일반 의존성 수다. 앱에서 각 패키지의 모든 코드를 실행했다는 뜻은 아니다.

## 1. 제품 결정

**첫 배포판은 Bevy의 ECS·렌더러를 선택적으로 사용하고, RNKit이 실행 환경과 게임 제작 과정을 소유한다.** 개발자는 한 프로젝트에서 네이티브 화면과 실시간 월드를 조립한다. PC 독립 게임, 앱에 들어가는 뷰, 에디터 플레이 모드, 그래픽 없는 서버가 게임 규칙 코드를 공유한다. 일반 앱에는 게임 엔진 의존성을 추가하지 않는다.

성공 기준은 다른 팀이 엔진 저장소를 수정하지 않고 2D와 3D 게임을 각각 출시 후보까지 만들 수 있는가다. 화면 제작, 입력 설정, 씬 수정과 복구, 실기기 측정, 이전 버전 저장 데이터 읽기까지 포함한다. 아래 패키지명 중 rnkit-game 계열은 제안이다.

| 선택지 | 바로 얻는 것 | 우리가 장기적으로 부담하는 것 | 판단 |
|---|---|---|---|
| [Bevy](https://docs.rs/crate/bevy/0.20.1) 선별 구성 | 공통 World, 스케줄, 반사 정보, 렌더링, 애니메이션, 플러그인 | 호스트 통합, 버전 이행, 콘텐츠 제작과 출시 도구 | 첫 기준 구현 |
| [Fyrox](https://fyrox.rs/) 중심 | 씬·도구·애니메이션이 함께 설계된 완성형 워크플로 | 기존 [그래픽 서비스](https://docs.rs/fyrox-impl/latest/fyrox_impl/graphics/index.html)와 RNKit 뷰 결합, 두 편집 모델 통합 | 기존 에디터를 주력으로 채택할 때 다시 검토. [애니메이션 편집기](https://fyrox-book.github.io/animation/absm_editor.html)는 기능 비교 기준 |
| [hecs](https://docs.rs/crate/hecs/0.11.4) 또는 bevy_ecs + [wgpu](https://github.com/gfx-rs/wgpu) 직접 조립 | 렌더링 구조와 기기별 예산을 완전히 제어 | 셰이더 변형, 렌더 패스, 그림자, 스키닝, 가시성, 추출, 디버깅과 플러그인 호환 | 특정 기기에서 측정된 한계를 기존 렌더러 확장으로 해결할 수 없을 때 해당 부분만 교체 |
| [Macroquad](https://docs.rs/crate/macroquad/0.4.16) / [rend3](https://docs.rs/crate/rend3/0.3.0) | 간단한 게임 루프 / 3D 렌더러 | 통합 편집기와 ECS 연결. 조사한 rend3 배포판은 wgpu 0.12 계열 | 핵심 런타임에서 제외 |

## 2. 소스 소유권과 패키지 결정

**직결**은 Cargo 의존성을 유지한다. **연결**은 원본은 그대로 두고 변환·정책·검증을 RNKit에서 맡는다. **이식**은 특정 코드를 RNKit 구조로 옮기거나 유지 패치를 보유한다. **자체**는 파일 형식과 제품 동작까지 직접 관리한다. 첫 단계 상시 외부 포크는 0개를 권한다. 이식 시 원본 버전과 경로, 변경 이유, 테스트, upstream 반영 또는 패치 제거 조건과 라이선스 고지를 함께 추적한다.

| 영역 | 크레이트와 선택 | 직접 만들거나 이식할 부분 |
|---|---|---|
| 실행 | [bevy_app](https://docs.rs/bevy_app/0.20.1/bevy_app/), bevy_ecs, bevy_time, bevy_tasks, bevy_reflect 0.20.1 직결 | 스케줄 순서, 일시정지, 입력 기록, 플러그인 호환 정책. 별도 ECS와 스레드 풀을 하나 더 운영하지 않는다 |
| 수학 | bevy_math의 재노출 타입 사용 | 외부 타입을 저장 파일에 노출하지 않는다. 혼합 구성에서 glam 세 버전이 해석됐다. 실제 변환 경계에서만 명시적으로 복사 |
| GPU | [bevy_render 0.20.1](https://docs.rs/crate/bevy_render/0.20.1) → wgpu 30.0.2, Naga 직결. wgpu-hal의 Android Vulkan 경로만 수정 | 호스트별 뷰 수명과 프레임 요청. 필요하면 같은 버전의 wgpu API로 커스텀 패스 추가 |
| 플랫폼 | 독립 창은 bevy_winit. 임베드는 [외부 구동 예제](https://docs.rs/crate/bevy/0.20.1/source/examples/app/externally_driven_headless_renderer.rs)와 [이벤트 처리](https://docs.rs/crate/bevy_winit/0.20.1/source/src/state.rs)의 역할을 이식 | 기존 rnkit-gl에서 화면 틱·분리·복구 정책을 가져온다. EGL·EAGL 컨텍스트 구현은 전용 경로에 남긴다 |
| 2D | bevy_sprite_render, [bevy_ecs_tilemap 0.20](https://docs.rs/crate/bevy_ecs_tilemap/0.20.0), [LDtk 0.16](https://docs.rs/crate/bevy_ecs_ldtk/0.16.0), [Tiled 0.16.2](https://docs.rs/crate/bevy_ecs_tiled/0.16.2) 연결 | 픽셀 스냅, 가상 해상도, Y 정렬, 레이어 마스크, 아틀라스 여백, 충돌 병합. 정적 맵은 청크 메시와 상호작용 엔티티로 분리하는 방식도 비교 |
| 프레임 애니메이션 | [asefile 0.3.8](https://docs.rs/crate/asefile/0.3.8) 빌드 도구에 직결 | 태그·프레임 시간·기준점·히트박스를 RNKit 클립으로 변환. [bevy_aseprite_ultra 0.9](https://docs.rs/crate/bevy_aseprite_ultra/0.9.0)는 Bevy 0.19 의존 |
| 3D | [bevy_pbr](https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/), bevy_gltf, bevy_animation 연결 | 재질 프리셋, 그림자·텍스처 예산, LOD, 인스턴싱 기준, 환경 조명, 스트리밍. 모바일과 PC는 같은 재질 원본에 서로 다른 품질 프로필 |
| 3D 애니메이션 | [AnimationGraph](https://docs.rs/crate/bevy_animation/0.20.1/source/src/graph.rs)와 전환 기능 직결 | 상태 그래프, 루트 모션 추출, 발 접지 IK, 조준 레이어, 이벤트 구간, 리타게팅 검증. [bevy_animation_graph 0.11](https://docs.rs/crate/bevy_animation_graph/0.11.0)은 0.19 계열 |
| 물리 | [bevy_rapier2d](https://docs.rs/crate/bevy_rapier2d/0.37.0)와 [3d](https://docs.rs/crate/bevy_rapier3d/0.37.0) 0.37, Rapier 0.36.1 우선 | 미터·픽셀 변환, 캐릭터 모터, 접지·경사·단차·이동 발판, 트리거와 충돌 필터. [Avian 0.8](https://docs.rs/crate/avian3d/0.8.0)은 ECS에서 제약을 직접 편집하거나 예측 복구를 우선할 때 대조군 |
| 입력 | [bevy_enhanced_input 0.27.2](https://docs.rs/crate/bevy_enhanced_input/0.27.2) 연결. [Leafwing 0.22](https://docs.rs/crate/leafwing-input-manager/0.22.0) 대안 | 키보드·패드·멀티터치 → 액션. 메뉴/조작/텍스트 입력의 우선순위, 재바인딩, 데드존, 진동과 접근성 |
| 오디오 | [Seedling 0.9](https://docs.rs/crate/bevy_seedling/0.9.0) + [Firewheel 0.15](https://docs.rs/crate/firewheel/0.15.0) 연결. [Kira](https://docs.rs/crate/kira/0.12.6) 대안 | 믹서 버스, 음성 수 제한, 공간음, 스트리밍, 장치 교체, 전화 수신과 복귀. 기본 Bevy 오디오와 중복 초기화 금지 |
| 내비게이션 | [bevy_rerecast 0.6.1](https://docs.rs/crate/bevy_rerecast/0.6.1) 베이크와 [bevy_landmass 0.13](https://docs.rs/crate/bevy_landmass/0.13.0) 런타임을 각각 평가 | 해석된 rerecast는 0.5.1. 메시 좌표·인접성·경사·구역 링크 변환을 따로 검증. 평면 격자는 A*, 점프 게임은 방향성 링크. 이동 지시와 물리 실행을 분리 |
| VFX | [Hanabi 0.20](https://docs.rs/crate/bevy_hanabi/0.20.0) 선택 기능 | 컴퓨트 지원 경로에서 사용. 저사양은 CPU 파티클이나 시트 애니메이션. x11 의존성은 upstream에서 분리 제안 후 필요 시 manifest만 패치 |
| 멀티플레이 | [Lightyear 0.31](https://docs.rs/crate/lightyear/0.31.0) 선택. [Replicon](https://docs.rs/crate/bevy_replicon/0.45.11) 단독 또는 [Renet](https://docs.rs/crate/bevy_renet/6.0.0)은 단순 복제·전송에 비교 | 권한과 예측 대상, 입력 번호, 보정, 재접속. 이번 Lightyear 해석에는 Replicon이 이미 포함됐다. Rapier 물리 상태 전체가 자동 롤백된다고 전제하지 않는다 |
| 제작 도구 | [bevy_skein 0.7](https://docs.rs/crate/bevy_skein/0.7.0), [bevy-inspector-egui 0.38](https://docs.rs/crate/bevy-inspector-egui/0.38.0), [bevy_egui 0.43.2](https://docs.rs/crate/bevy_egui/0.43.2) 개발 전용 | Blender 메타데이터와 디버그 표현을 연결. 에디터 명령, undo/redo, 프리팹 차이, 참조 추적은 직접 작성 |
| 빌드 | [meshopt](https://docs.rs/crate/meshopt/0.7.0), [basis-universal](https://docs.rs/crate/basis-universal/0.3.1), [ktx2](https://docs.rs/crate/ktx2/0.5.0), [zstd](https://docs.rs/crate/zstd/0.14.6) 검토 | meshopt와 Basis 압축 FFI는 우선 호스트 빌드 도구에 격리. KTX2는 컨테이너다. 실제 기기 지원에 맞게 텍스처를 변환하고 디코딩 비용을 측정 |

## 3. 엔진 경계와 실행 계약

| 실행 형태 | 루프 소유자 | 게임 코드가 알아야 하는 것 |
|---|---|---|
| 독립 실행 | 데스크톱 기본 창은 Bevy/Winit, 네이티브 화면 혼합 시 RNKit 호스트 | 게임 플러그인, 입력 액션, 에셋 ID |
| 앱의 GameView | RNKit 메인 루프와 디스플레이 콜백 | 동일. 뷰가 잠깐 사라져도 게임 세션을 보존할지 선택 |
| Studio 편집/실행 | 에디터가 편집 문서와 플레이 인스턴스를 분리 | 플레이 전용 복사본. 명시적으로 선택한 변경만 편집 문서로 반영 |
| 전용 서버·테스트 | 단조 시계 또는 기록된 틱 | 그래픽, 오디오, 네이티브 UI를 의존하지 않는 규칙 플러그인 |

### 프레임 흐름

1. 네이티브 UI 스레드에서 포커스, 좌표 변환, 입력 취소와 시각을 기록한다. 이동 샘플은 허용된 경우에만 합치며 눌림과 해제는 순서를 보존한다.
2. 틱 시작에 입력을 소비한다. 한 화면 프레임에서 고정 틱이 두 번 돌아도 버튼 누름을 두 번 적용하지 않는다. 네트워크 입력에는 틱 번호를 부여한다.
3. 고정 시간에서 AI → 의도 → 캐릭터 모터 → 물리 → 충돌·피해 → 사망·스폰 → 게임 이벤트 순서를 명시한다. 접지에 물리가 필요하면 직전 결과와 현재 캐스트를 구분한다. 같은 Transform에 물리와 애니메이션이 동시에 최종 값을 쓰지 않는다.
4. 표시 시간에는 이전과 현재 포즈 보간, 카메라, VFX, HUD를 갱신한다. UI에는 변경된 읽기 모델과 일회성 이벤트를 별도 채널로 전달한다. 점수는 최신값으로 합쳐도 보상 지급은 중복과 누락을 검출해야 한다.
5. Render World 추출 → 뷰별 가시성·정렬 → GPU 제출 → 표시. 에디터와 미니맵은 카메라와 타깃을 추가한다. 별도 게임 월드가 필요하다면 세션을 별도로 둔다. 한 월드에 뷰 두 개가 있다고 시뮬레이션을 두 번 업데이트하지 않는다.
6. 복귀 시 긴 정지 시간을 물리 틱으로 한꺼번에 갚지 않는다. 싱글플레이는 가상 시계를 재설정하고 온라인은 서버 스냅샷으로 다시 맞춘다. 정적 화면은 입력, 네트워크, 에셋 완료, 타이머가 깨우도록 한다.

[Rapier 플러그인](https://docs.rs/crate/bevy_rapier3d/0.37.0/source/src/plugin/plugin.rs)의 in_fixed_schedule()과 [시간 설정](https://docs.rs/crate/bevy_rapier3d/0.37.0/source/src/plugin/configuration.rs)의 TimestepMode::Fixed를 함께 지정한다. 기본 설정은 Variable이다. Bevy Time<Fixed>도 같은 주기로 설정한다. 2D 가상 픽셀과 디스플레이의 실제 픽셀은 별개다.

### 플랫폼 이식 범위

현행 crates/rnkit-gl/src/lib.rs는 엔진 하나가 여러 서피스를 공유하고 Scene을 복제·비교하며, 움직일 때 tick을 요청한다. Scene 전체를 NativeProp으로 보내면 대형 월드에 부적합하다. crates/rust-native-kit/src/native_view.rs의 session은 같은 창과 키에서 개발용 교체를 이어가는 데 쓰고, 독립적인 저장·복구 수명은 GameSession에 둔다. rnkit_vm_guest에서는 화면 값과 명령만 넘긴다.

- 경로 A — [Bevy 창 추출 코드](https://docs.rs/crate/bevy_render/0.20.1/source/src/view/window/mod.rs)가 요구하는 Window와 RawHandleWrapper를 해당 플랫폼에서 유효하게 공급한다. 성공하면 Bevy가 해당 표면의 획득과 표시를 맡는다.
- 경로 B — Bevy는 GPU 텍스처에 그리고 호스트가 합성한다. GPU 리소스 공유 가능 여부, 색공간·알파, 제출 순서와 동기화 비용을 검증한다. 테스트용 CPU 픽셀 읽기는 정상 표시 경로에서 제거한다. [RenderCreation](https://docs.rs/crate/bevy_render/0.20.1/source/src/settings.rs)의 수동 장치 공급만으로 화면 연결이 끝나지 않는다.
- Apple은 메인 스레드의 뷰·레이어 수명, Android는 Surface 재생성과 포인터 취소, Windows는 자식 창과 네이티브 오버레이 순서, 웹은 브라우저 이벤트 루프·비동기 초기화·기기 기능 검사를 각각 검증한다. RNKit의 unsafe_code 금지 규칙을 광범위하게 풀지 않는다. 기존 플랫폼 바인딩으로 안전한 수명 계약을 만들 수 있는지부터 확인한다.
- 분리 시 새 제출을 중단하고 렌더 측의 해당 세대 참조가 사라진 뒤 OS 객체를 해제한다. 크기 0, 오래된 비동기 완료, 표면 유실, 장치 유실을 구분한다. [GPU 리소스 복구](https://docs.rs/bevy/latest/bevy/render/trait.GpuResourceAppExt.html)가 가능한 등록법을 적용하고 CPU 쪽 재생성 정보와 월드는 유지한다.

## 4. 사람들이 실제로 제작하는 과정

**원본 → 빌드용 중간 데이터 → 배포 데이터**를 구분한다. 기존 rnkit-asset의 이미지 경로 검증은 유지한다. 해당 크레이트의 IMAGE_LIMIT는 16 MiB다. 대형 게임 파일을 일반 UI 이미지 경로로 통과시키지 않는다.

- 원본은 glTF/GLB, Aseprite, LDtk/Tiled 등으로 시작한다. 파일 이동 후에도 유지되는 ID와 하위 오브젝트 ID를 관리한다. Blender 재내보내기로 노드 순서가 바뀌어도 프리팹의 재질 덮어쓰기가 엉뚱한 대상에 붙지 않게 한다.
- 편집 문서는 안정된 객체 ID, 컴포넌트 스키마 버전, 프리팹 원본과 속성 차이, 삭제 표식을 가진다. 실행 중 Entity, OS 포인터, GPU 핸들은 저장하지 않는다. 저장 파일·네트워크·편집 문서의 버전은 각각 관리한다.
- 변환 캐시 키는 원본, 의존 에셋, 임포터 버전, 설정, 대상 기기 프로필로 만든다. 누락된 참조는 원본과 참조 경로를 표시한다. 성공한 결과물만 교체하며 실패하면 마지막 정상 장면을 유지한다.
- 배포는 시작에 필요한 최소 묶음과 지역별 묶음을 구분한다. 백그라운드 IO·디코딩과 프레임당 업로드 양을 분리한다. 순간 메모리 최고치, 퇴거 후 재요청, 셰이더 첫 사용 지연을 계측한다.
- Studio 초기판은 씬 트리, 선택·기즈모, 속성 변경, undo/redo, 에셋 재임포트, 플레이/정지, 프레임 분석을 완결한다. RNKit의 rnkit-editor는 텍스트 입력을 다루는 패키지라 별도 게임 편집기를 설계한다. 이후 클립 전환, 타일 페인트, 오디오 믹서, 재질 파라미터, 플랫폼 빌드 화면을 추가한다.
- 네이티브 UI는 텍스트 입력·결제·설정·접근성을 담당한다. 게임 HUD는 GPU에 그리고 월드 좌표 투영과 컨트롤러 탐색을 지원한다. 스타일 토큰과 번역 키만 공유해도 시작할 수 있다. Rust 로직을 즉시 교체할 수 있다는 약속은 별도 검증까지 보류한다.
- [Bevy 0.20](https://bevy.org/news/bevy-0-20/)의 스프라이트 재질 확장부터 시험하고, 2D 조명·노멀맵·그림자·마스크는 별도 패스로 예산을 잡는다. 3D 대규모 월드에서는 지역 스트리밍·LOD·가시성·조명 베이크를 먼저 해결한다. 메시 셰이더나 실시간 GI 지원을 전 기기 기본 조건으로 두지 않는다.

## 5. 직접 검증한 결과와 해석 한계

기본 rustc 1.94.0에서 Cargo 잠금 파일 생성은 됐으나 Bevy 0.20.1과 Lightyear 0.31.0 등의 최소 Rust가 1.97.1이었다. 설치된 rustc 1.103.0-nightly (2026-12-18)로 별도 임시 프로젝트에서 확인했다. 안정판 1.97.1 자체에서 전체 그래프가 통과한 것은 아니다. 일반 앱 툴체인의 변경은 피하고 게임용 CI에서 안정판 하한을 검증한다.

| 실험 | 결과 | 아직 확인하지 않은 부분 |
|---|---|---|
| alternatives | RNKit + Bevy + Avian 2D/3D + Rapier 2D/3D + Hanabi + Seedling + Landmass + Lightyear 조합 cargo check 통과 | 후보들을 함께 활성화한 실행, 성능 비교 |
| 루트 프로젝트 | Avian과 Hanabi를 빼고 타일맵·LDtk·Tiled·Enhanced Input·Rerecast·Skein·asefile 포함. 두 Rapier 플러그인과 입력·맵·Landmass·Seedling 등록 코드, NativeProp 키 접근 컴파일 통과 | 전체 앱 실행, 파일을 통한 실제 임포트, 오디오 출력, 네트워크 동기화 |
| smoke | Bevy FixedUpdate에서 독립적인 두 Rapier 월드를 240틱 실행. 반지름 0.5, 바닥 높이 0.1, 두 공의 중심 높이 0.59993 | 캐릭터 조작, 대규모 성능, 플랫폼 간 결정성 |
| plugins | 렌더러 없는 한 Bevy App에 공식 2D·3D 물리 플러그인을 모두 등록하고 별도 엔티티로 240틱 실행. 2D는 100 px/m를 적용해 59.993004 px, 3D는 0.59993 m | 두 차원 간 직접 충돌은 설계에 포함하지 않음. 같은 엔티티에 두 물리를 동시에 등록하지 않음 |
| gpu | Apple M1 Pro Metal. 창 없이 외부 update로 128×128 타깃 두 개에 2D 빨간 스프라이트와 3D 녹색 unlit 큐브를 렌더. 빨간 픽셀 4,096개, 녹색 우세 픽셀 3,793개. 중앙 RGBA는 각각 [255,0,0,255], [62,193,45,255] | 실시간 FPS, 물리 기반 조명 품질, RNKit 직접 합성, 멀티윈도, 모바일 검증. 동기식 컴파일과 GPU 대기는 테스트 전용 |

GPU 테스트는 샌드박스에서 장치를 찾지 못해 해당 임시 바이너리만 Metal 접근 환경에서 실행했다. 디버그 링크 시 compact unwind 크기 경고가 있었다. 각 실험은 독립적이다. 하나의 실제 RNKit 게임이 전 기능을 구동했다는 결과로 확대 해석하지 않는다.

### 기능 선택이 실제로 만든 차이

macOS 호스트의 cargo +nightly tree --offline -e normal --prefix none 출력에서 루트 제외, 이름과 버전으로 중복을 제거했다. 빌드·개발 전용 간선 제외. 숫자는 네이티브 라이브러리 크기, 바이너리 바이트, 초기 실행 시간, 프레임 속도를 나타내지 않는다. 각 비교군은 포함 기능이 다르다.

| 구성 | 고유 의존 패키지 수 | 관찰 |
|---|---:|---|
| RNKit | 73 | 게임 경로 없음 |
| RNKit + bevy_app + bevy_ecs | 123 | wgpu 없음 |
| 2D + 물리 + 타일맵 + 입력 | 377 | bevy_pbr, bevy_gltf 없음 |
| 3D + 물리 + 내비게이션 + 입력 | 423 | bevy_sprite_render 없음 |
| 혼합 검토 구성 | 571 | bevy_remote, bevy_dev_tools 포함 |
| 혼합 + Hanabi | 592 | [Hanabi manifest](https://docs.rs/crate/bevy_hanabi/0.20.0/source/Cargo.toml)의 x11 → bevy_winit 추가. 실행 시 창 생성과 구분 |
| 혼합 런타임 후보 | 513 | 변환기·맵 원본 플러그인·베이크·Skein 제외, Rapier의 dim2/dim3만 선택. bevy_remote, bevy_dev_tools, bevy_winit 없음 |

개발 도구가 들어온 경로는 [bevy_rerecast](https://docs.rs/crate/bevy_rerecast/0.6.1/source/Cargo.toml)의 editor_integration과 [bevy_skein](https://docs.rs/crate/bevy_skein/0.7.0/source/Cargo.toml)의 brp다. 릴리스와 개발 도구를 별도 빌드하고 선택 기능의 전이 경로를 CI에서 감시한다. 일반 앱, 2D, 3D, 전용 서버, 에디터를 각각 따로 확인한다.

## 6. 구현 순서와 품질 기준

1. **가장 먼저 호스트 연결을 검증한다.** 같은 게임 플러그인을 독립 창과 RNKit 화면에 띄운다. 한 세션으로 전체 화면과 작은 뷰를 전환한다. 모바일에서 100회 분리·재진입, 회전, 백그라운드 복귀, 두 뷰 동시 렌더, 터치 취소를 반복한다. 수명 오류나 CPU 읽기 없는 합성이 해결되지 않으면 이 단계에서 출력 경로를 바꾼다.
2. **2D와 3D 기준 게임을 같이 만든다.** 2D는 타일 충돌·이동 발판·대시·피격·재시작이 있는 액션 스테이지. 3D는 캐릭터·경사·계단·카메라 가림·근접 공격·추적 AI가 있는 작은 전투장. 같은 입력 재설정, 저장, HUD, 오디오 믹서, 에셋 재임포트, 릴리스 빌드를 사용한다.
3. **제작 흐름을 외부 개발자에게 검증받는다.** 깨끗한 체크아웃에서 첫 화면까지 걸린 시간, 원본 수정부터 게임 반영까지 지연, 참조가 깨진 뒤 복구 시간, 첫 실기기 빌드 성공 여부를 기록한다. 엔진 소스를 고쳐야 끝나는 일반 작업은 API 결함으로 기록한다.
4. **출시 성능을 기기별로 확인한다.** 장면, 해상도, 렌더 배율, 빌드 플래그와 기기를 고정한다. 60 Hz 예산은 16.67 ms, 30 Hz는 33.33 ms다. CPU와 GPU 구간을 따로 기록하고 화면 표시 간격 p50/p95/p99, 긴 프레임 수, 입력 지연, 최초 실행과 워밍업 이후, 20분 발열, 메모리 최고치와 반복 진입 후 증가 추세를 비교한다. 모바일 120 Hz는 개별 기기 통과 후 표시한다.
5. **온라인 게임이 목표라면 2단계부터 두 클라이언트와 전용 서버를 붙인다.** 지연·손실·재접속·중복 입력·서버 보정 시 위치 오차와 이펙트 중복을 측정한다. 물리 재시뮬레이션 비용이 큰 객체는 서버 권위와 표시 보간을 우선한다.
6. **외부 포크는 재현 사례로 결정한다.** 공개 확장점으로 해결 → 작은 upstream 변경 → 한정된 패치 → 독립 모듈 순으로 비용을 늘린다. Bevy 버전 이행은 대표 게임·저장 파일·에셋 변환·모바일 테스트를 모두 지난 조합만 배포한다.

가장 중요한 첫 판단은 RNKit 뷰에서 동일한 게임이 저지연으로 표시되고 재진입해도 안전한가다. 그 결과가 좋다면 Bevy 렌더러를 유지하고 제작 도구에 집중한다. 문제가 특정 패스에 국한되면 해당 패스만 교체한다. 호스트와 렌더러 사이에서 광범위한 유지 포크가 필요해질 때에 한해 bevy_ecs + 직접 wgpu 경로의 비용을 다시 산정한다.
