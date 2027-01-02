# 게임뷰 표시 주기와 시뮬레이션

[SDK](../../crates/rnkit-game/README.md) · [런타임 계약](runtime.ko.md) · [검증 상태](progress.ko.md)

## 개발자가 선택하는 두 주기

`GameScene::TICK_RATE`는 규칙·물리·ECS를 계산하는 주기다. `GameView::render_mode`는 RNKit 화면을 갱신하는 정책이다. 기본값은 60틱과 `RenderMode::Display`다. 기기와 장르에 따라 두 값을 독립적으로 선택한다.

| 용도 | 규칙과 물리 | 표시 정책 | 120Hz 기기 기준 |
|---|---|---|---|
| 일반 플레이 | 60틱 | Display | 이전 상태와 현재 상태를 보간해 중간 화면 생성 가능 |
| 빠른 입력과 물리 | 120틱 | Continuous 120 | 표시당 보통 한 틱. 60Hz 기기에서는 보통 두 틱 |
| 절전 | 60틱 | Continuous 30 | 표시당 두 틱 |
| 정적인 편집 뷰 | 직접 한 틱 | OnDemand | 키, 터치, 크기 변경, 명령, 명시적 요청이 있을 때만 갱신 |
| 정지 화면 | 정지 | Paused | 제출 중단. 다음 재개까지 입력은 폐기하고 큐에 들어온 명령은 보존 |

```rust
use rnkit_game::prelude::*;

#[derive(Default)]
struct Arena { distance: f32 }

impl GameScene for Arena {
    type Command = ();
    type Event = ();
    const TICK_RATE: TickRate = TickRate::HZ_120;

    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.distance += 6.0 * ctx.delta();
    }
}

// RNKit 화면 안에서 사용
// let view = game_view(Arena::default).render_mode(RenderMode::Continuous { fps: 120 });
```

- `TickRate::new(90)`처럼 정수 주기도 지원한다. `try_new`는 0 또는 주기가 1ns 미만인 값을 거부한다. 시계는 월드를 만들 때 정한다. 플레이 중 표시 주기만 바꾸려면 `handle.set_render_mode(...)`를 쓴다.
- 이동량은 초당 속력과 `ctx.delta()`로 계산한다. 기존의 `HZ`, `DT`, `MAX_STEPS` 및 틱 수로 지정한 쿨다운은 60Hz 규칙에 맞춘 값이다. 틱 수가 고정된 기존 게임에 120Hz만 지정하면 동작 속도가 바뀔 수 있다. 저장·리플레이·네트워크에는 기준 틱 주기도 기록한다.
- 기본 따라잡기 상한은 100ms 분량을 정수 틱으로 올림한 수다. `TickRate::HZ_120.with_max_steps(6)`는 한 번에 최대 50ms만 반영한다. 초과분은 `session.discarded_time()`으로 확인한다.
- 보간은 게임이 `present`에서 `FrameTime::between`을 사용할 때 적용한다. 정지나 순간이동 시에는 이전 포즈를 현재 값으로 맞춘다. 보간과 화질 설정이 만드는 지연 및 추가 렌더링 비용은 장치별로 확인한다.

## 유휴 상태와 재개

`OnDemand`는 초기 파이프라인 준비와 대기 중인 요청을 처리한 뒤 네이티브 프레임 콜백을 쉬도록 한다. `Paused`는 대기 중인 명령이 있어도 그리지 않는다. 정책 변경, 입력, 크기 변경 및 명령은 유휴 상태일 때만 UI 스레드에 재개를 요청한다. 대기 등록과 요청 확인을 같은 잠금 안에서 처리하고 UI 호출은 잠금을 풀고 실행한다. 등록을 지원하지 않는 호스트는 이전처럼 표시 신호에서 시계를 확인한다.

## 플랫폼 계약

- Apple 내장 뷰는 표시 링크가 있는 환경에서 `preferredFrameRateRange`로 선호값을 요청한다. iOS 앱의 고주사율 허용 키는 일반 RNKit 빌드 설정과 독립 게임 빌드 양쪽에 반영한다. 저전력 상태, 지원 디스플레이와 시스템 선택에 따라 결과가 달라진다. [Apple ProMotion 가이드](https://developer.apple.com/documentation/quartzcore/optimizing-iphone-and-ipad-apps-to-support-promotion-displays)
- macOS 14 이전의 내장 뷰는 60Hz 타이머를 쓴다. 독립 게임 창은 플랫폼 창과 스왑체인의 표시 정책을 따른다.
- Android는 가능한 경우 NDK의 `ANativeWindow_setFrameRate`를 사용한다. 구형 기기에서는 해당 요청을 건너뛴다. API 35 이상 내장 뷰는 `View.setRequestedFrameRate`도 사용한다. 시스템에서 최종 표시 주기를 선택한다. [Android 주사율 가이드](https://developer.android.com/media/optimize/performance/frame-rate)

## 검증 방법

1. `cargo test -p rnkit-game --no-default-features --features physics2d,physics3d --test simulation --test physics`로 60·120틱, 여러 표시 패턴, 두 Rapier 백엔드 및 일시정지를 검사한다.
2. `cargo test -p rnkit-gpu`로 표시 시간 오차와 입력 폭주 때 갱신 제한을 검사한다.
3. macOS에서는 `cargo run -p rnkit-game-profiler --features native-test --bin rnkit-view-profiler`로 실제 RNKit 창을 연다. 가벼운 화면으로 표시 정책을 측정한다. `GameHandle::frame_stats`는 마운트, 표면 재연결과 정책 전환 시 구간을 초기화한다. `poll_hz`는 네이티브 드라이버에서 시계를 확인한 주기, `update_hz`는 허용된 갱신 주기다. Android가 밀린 표시 요청을 합치면 시계 확인도 줄어든다.
4. 장면 성능은 실제 게임으로 별도 측정한다. `Capture::target_hz`는 지연 판정 예산이고 `requested_display_hz`는 호스트가 기록한 시스템 요청이다. `simulation_hz`는 시뮬레이션 설정이다. CPU 프레임 통계만으로 실제 화면 표시 횟수나 터치부터 발광까지의 지연을 입증할 수 없다.

## 내장 뷰 실측

2026-12-30. [원본과 실행 조건](results/native-cadence-m1.json). M1 Pro, 120Hz 내장 화면, RNKit 660×300pt 창, 192pt 높이의 Metal 게임뷰, `play` 빌드. 다른 Cargo 빌드가 함께 진행됐다. 각 정책 전환 후 0.5초를 제외하고 약 2.5초를 관찰했다. 첫 구간은 준비 2초를 제외했다.

| 정책 | 표시 신호 처리 | 허용한 갱신 | 고정 틱 | 갱신/초 |
|---|---:|---:|---:|---:|
| Display | 301 | 301 | 302 | 119.67 |
| Continuous 120 | 301 | 301 | 301 | 120.00 |
| Continuous 60 | 150 | 150 | 300 | 59.91 |
| Continuous 30 | 76 | 76 | 304 | 30.24 |
| OnDemand, 명령 한 번 | 1 | 1 | 1 | 해당 없음 |
| Paused | 0 | 0 | 0 | 0 |
| Display 복귀 | 301 | 301 | 301 | 120.00 |

이전 최적화판에서 OnDemand와 Paused는 각 300회 폴링했다. 정지 중에는 콜백을 쉬고 입력이나 표시 정책 변경이 있을 때 RNKit의 UI 디스패처가 표시 링크를 다시 켠다. 이 검사는 한 뷰의 스케줄링, 복귀 및 입력 전달을 대상으로 한다. GPU 시간, 실제 화면 표시, 전력과 일반 게임의 성능은 별도로 기록한다. 같은 경량 진단도 디버그 빌드에서는 120 요청에 약 73.93회/초였다.

## Android 샘플 수와 실행 속도

2026-12-30 M1 Pro, Android API 36 ARM64 에뮬레이터, Vulkan 번역, 2,424×1,080, 최적화 play 빌드. 같은 프로세스가 계속 실행되지 않게 매번 재시작했고 측정 중 다른 Cargo 빌드를 중지했다. 같은 APK를 사용했다. [APK 식별값과 측정값](results/android-canvas-m1.json)에 실행 순서대로 90회 준비 이후 각 1,010회의 통계가 있다.

| 2D 샘플 | 메인 갱신/초 | 실제 틱/초 | 갱신 간격 p99 | 메인 평균 | 메인 외 평균 |
|---|---:|---:|---:|---:|---:|
| 4 | 39.82 | 60.01 | 59.93ms | 7.63ms | 17.48ms |
| 1 | 42.23 | 60.00 | 52.36ms | 8.35ms | 15.32ms |
| 1 | 45.05 | 59.99 | 35.93ms | 7.97ms | 14.23ms |
| 4 | 44.16 | 59.99 | 35.83ms | 8.61ms | 14.04ms |

4번째 실행 중 시뮬레이션이 누적 17.223ms를 버렸다. 표시 정책이 120Hz를 요청했고 이 장면의 목표는 60Hz다. 네 번 모두 목표에 미달했으며 샘플 수를 줄인 것만으로 일관된 개선을 확인하기 어렵다. 일반 2D 캔버스 기본값을 4로 유지한다. 실기기 성능과는 구분한다.

`rnkit-game-profiler`의 `between_updates`는 이번 First와 직전 First 사이에서 직전 First~Last에 걸린 시간을 뺀다. 렌더 서브앱, OS 스케줄링, 제출·표시 대기 등 여러 원인이 포함된다. `tick_hz`는 같은 유효 간격의 총 고정 틱 수를 총 경과 초로 나눈 값이다. `over_budget`은 정수 마이크로초로 올림한 한 주기를 넘은 횟수다. 이 지표들은 화면에 실제 표시된 프레임 수나 GPU 소요 시간과 별개다.

## 렌더링 구간을 따로 측정하기

`Capture`가 켜진 데스크톱에서 `--render-timing`을 주면 렌더 스레드의 CPU 구간을 기록한다. `--clear-canvas`는 시뮬레이션을 유지하고 기본 2D 캔버스의 내용을 단색으로 바꿔 그리기 부담을 비교한다. 별도 3D 카메라는 유지된다. 모바일도 `Capture::mobile`을 호출한 검증 빌드에서만 같은 옵션을 읽는다. 앱 전용 저장소의 `rnkit-render-timing.txt`에 `full` 또는 `clear-2d`를 넣는다. 파일이 없으면 두 옵션 모두 꺼진다.

- 렌더 스레드의 CPU 시간은 별도 순번으로 기록한다. 윈도우 표면 준비, 렌더 그래프 제출 전, 제출, 그래프 후처리와 표시를 나눠 본다. 전체 길이는 렌더 스케줄 시작부터 `render_system` 종료까지이고 나머지 준비·에셋·정렬 구간도 포함한다. 각 구간에는 작업자의 스케줄링과 대기가 포함될 수 있다.
- 메인 업데이트와 렌더 스레드는 동시에 실행될 수 있다. 각각의 평균이나 백분위를 합산하면 프레임 시간이 되지 않는다. GPU 자체의 타임스탬프는 지원되는 장치에서 `--gpu-passes`로 따로 수집한다. 표시 장치의 실제 프레젠테이션 시각은 이 방식으로 측정하지 않는다.

동일 APK·시뮬레이션, 4샘플, 표시 모드 Fifo, 가상 화면 60Hz 단일 모드. Android의 `gfxstream`과 MoltenVK 1.4.0이 M1 Pro GPU를 사용했다. [실행 순서와 측정값](results/android-render-m1.json). 표의 렌더 열은 CPU 스레드의 평균이다.

| 실행 순서 | 메인 갱신/초 | 실제 틱/초 | 렌더 스케줄 | 창 준비 | 그래프 제출 | 후처리·표시 |
|---|---:|---:|---:|---:|---:|---:|
| 전체 | 31.92 | 59.95 | 29.50ms | 1.78ms | 4.82ms | 2.26ms |
| 단색 | 54.44 | 59.99 | 16.22ms | 2.37ms | 3.43ms | 1.60ms |
| 단색 | 56.37 | 60.00 | 15.77ms | 2.45ms | 3.43ms | 1.56ms |
| 전체 | 43.60 | 60.01 | 21.22ms | 1.41ms | 2.86ms | 1.03ms |

비교한 장면에서 그릴 내용을 줄이면 갱신 속도가 나아진다. 전체 장면의 실행 간 편차가 크고 창 준비와 마지막 제출 하나만으로 차이를 설명할 수 없다. 이 값만으로 GPU 포화나 특정 드라이버 비용을 확정할 수 없다. 실제 모바일 장치의 60·120Hz 통과 여부는 미확인이다.

## 프로젝트의 느린 프레임 찾기

`rnkit game profile --project`는 모든 회차를 수집하면 `summary.json`과 `trace-001.json` 등의 원본 옆에 `frames.html`을 만든다. 지정한 성능 기준에 미달한 경우에도 원본과 리포트를 보존하며 CLI 종료 코드는 실패로 유지한다. 이 파일 하나를 브라우저에서 열면 네트워크 연결 없이 탐색할 수 있다. 파일에는 프로젝트·GPU 이름과 측정값이 포함된다.

```sh
rnkit game profile --project ../workshop --rounds 2 --frames 330 --render-stats --target-hz 60 --out ../results/first
rnkit game report ../results/first
```

두 번째 명령은 저장된 기록으로 파일을 다시 만들 때만 사용한다. [작성기](../../tools/rnkit-game-build/src/package/capture/report.rs)는 기록 ID, 측정 수와 순서, 프로필, 통계와 예산 판정을 원본에 대조한다. 갤러리의 기존 `report.json`과 `frames.csv`도 같은 CLI에서 계속 지원한다.

1. [분석 화면](../../tools/rnkit-game-build/src/package/capture/project.html)에서 회차를 바꿔 p95, p99와 가장 긴 갱신 간격을 확인한다. 시간 예산을 아주 조금 넘은 횟수와 1.5배·2배를 넘은 횟수는 구별한다.
2. 긴 간격 목록이나 그래프를 선택한다. 방향키는 표본 한 칸, Shift와 방향키는 열 칸을 이동한다. Home과 End는 양 끝으로, +와 −는 시간축 확대·축소, 0은 전체 보기다. 리포트에는 총 24만 개까지 점을 그린다. 그 이상이면 회차별로 구간을 나눠 가장 긴 간격의 업데이트를 남기고 구간 크기를 표시한다. 통계는 항상 전체 측정 표본에서 계산한다.
3. N번 갱신 간격은 N−1번의 시작부터 N번의 시작까지다. **직전** 메인 CPU를 빼고 남은 시간에는 렌더링, 표면 준비, 동기화와 OS 대기가 포함될 수 있다. N번 CPU는 다음 간격에 영향을 준다. 렌더 CPU와 GPU 패스에는 서로 다른 순번과 중첩 구간이 있어 같은 인덱스로 대응시키지 않는다.
4. 화면 표시 탭에서 OS 시각 기록을 확인한다. [Android 레이어 표본](android.ko.md#표시-주기-읽기)은 별도 구간으로 표시한다. 갱신 횟수, 틱 횟수와 표시 횟수를 서로 대체하지 않는다.

## 새 프로젝트의 화면 표시 검증

```sh
target/debug/rnkit game profile --project ../workshop --rounds 2 --frames 1100 --render-stats --target-hz 120 --out ../results/apple-run-01
target/debug/rnkit game profile --project ../workshop --target ios --device DEVICE_ID --require-device --min-present-fps 58 --max-present-p95-ms 18
target/debug/rnkit-game-profiler ../results/apple-run-01/trace-001.json --min-present-fps 58 --max-present-p95-us 18000
target/debug/rnkit-game-profiler ../results/apple-run-01/trace-002.json --compare ../results/apple-run-01/trace-001.json --json
```

`--target-hz`는 예산을 선택한다. 앱에 설정한 틱 수와 운영체제의 주사율은 각자 유지된다. 측정은 준비가 끝난 다음 시작한다. 준비 중 렌더 스레드가 실행되어도 측정 한도를 소모하지 않는다. 첫 90회는 준비 표본이고, 로딩 시간과 첫 제출 시각은 본 게임의 통계에서 제외한다.

| 측정 | 의미 | 성공 기준을 지정하는 옵션 |
|---|---|---|
| 메인 루프 | 업데이트가 시작된 횟수와 연속 시작 시각 사이의 간격 | `--min-fps`, `--max-p95-ms` |
| 시뮬레이션 | 같은 구간에서 처리한 틱의 합을 경과 초로 나눈 값 | `simulation_hz` 설정과 실측 `tick_hz` 비교 |
| 화면 표시 | 기본 창의 이미지가 표시된 OS 시각의 간격. 표시를 건너뛰면 다음 표시까지의 긴 간격에 반영 | `--min-present-fps`, `--max-present-p95-ms` |
| 렌더 CPU | 렌더 스레드의 처리 구간. GPU 작업과 겹칠 수 있다 | `--render-stats` |
| GPU 패스 | 타임스탬프 쿼리가 가능한 장치의 패스별 실행 시간 | `--gpu-passes` |

`--gpu-passes`는 CPU·표시 시각 측정과 독립인 선택 옵션이다. GPU 계측 자체가 부하를 추가하므로 예산 검사용 실행과 상세 분석용 실행을 분리한다. `profile.gpu_requested`와 `profile.gpu_timestamp_queries`는 각각 요청 여부와 장치의 기능 활성화 여부다. 결과의 `gpu`가 비어 있으면 미측정이다. 중첩된 패스의 시간을 합치거나 메인 업데이트 번호에 임의로 대응시키지 않는다.

## 화면 변화 검사

회전이나 이동이 계속돼야 하는 씬에는 `--verify-motion`을 선택한다. 게임이 CPU 업데이트를 계속해도 그리기가 누락되거나 화면이 멈춘 경우를 찾는다. 정지한 타이틀이나 메뉴는 이 옵션을 빼고 측정한다.

```sh
rnkit game profile --project ./workshop --rounds 2 --frames 480 --render-stats --verify-motion --out ./captures/move
rnkit-game-profiler ./captures/move/trace-002.json --compare ./captures/move/trace-001.json --verify-motion --json
```

[게임 창 검사](../../crates/rnkit-game/src/measure/motion.rs)는 시간 측정과 표시 시각 수집, 종료 시점의 전원 상태 기록 뒤에 실행한다. 게임의 기본 창만 비동기로 읽고 전체 화면과 다른 창은 수집하지 않는다. 창 표본의 RGBA8과 BGRA8을 RGB로 맞춰 한 변에 최대 512점을 균등 간격으로 읽는다. 알파는 제외한다. 두 표본 간격은 최소 170ms다. 차이가 부족하면 310ms 이상 뒤에 한 번 더 읽어 첫 표본과 비교한다. 첫 픽셀과 구분할 수 있는 색이 양쪽에 있고 채널 하나 이상이 16 이상 변한 점이 8개 이상인 경우를 통과로 기록한다.

원본 픽셀은 저장하지 않는다. [판정 형식](../../crates/rnkit-game-inspect/src/motion.rs)은 `compared`에서 읽은 프레임 수, 비교한 점 수, 변한 점 수를 기록한다. 단색, 창 크기 변경, 지원하지 않는 형식이나 크기, 5초 제한 초과는 구별해 보고한다. 창 한 변 8,192픽셀 또는 면적 4,096²픽셀을 넘기면 읽기를 시작하지 않는다. 검사를 요청하고 기록이 없거나 통과하지 못한 경우 명령은 실패한다. 정상 수집된 자료와 `frames.html`은 남는다. 이 방법은 움직이는 HUD만 있어도 통과할 수 있고 아주 작거나 느린 동작을 놓칠 수 있다. 특정 물체·그림자·색 일치 여부는 별도의 화면 대조가 필요하다.

기록을 다시 읽을 때도 `--verify-motion`으로 검사를 요구할 수 있다. `--compare`는 화면 검사 여부가 서로 다르거나, 움직임 검사 실패, 시작 시간 초과, 기기·해상도·유효 표본 수 등 측정 조건이 다르면 거부한다. `--json`을 함께 쓰면 `comparison.change`에 현재 값에서 기준값을 뺀 차이가 기록된다. 간격은 마이크로초, 갱신·틱·표시는 초당 횟수다. OS 표시 기록이 없으면 `display`는 `null`이다. 프로젝트 이름이 같아도 소스와 씬이 같다는 보장은 없다. 실험 전후의 입력, 씬, 화질은 직접 고정한다.

[Android 실행 기록](android.ko.md#독립-창의-실제-2d3d-갱신과-표시)에서는 화면 변화와 레이어 표본을 별도 실행으로 수집했다. 표시 주기 판정에 Android의 사후 표본을 넣지 않는다.

## OS별 표시 시각 수집

Apple에서는 `--render-stats` 또는 표시 기준 옵션을 지정하면 [Metal 표시 콜백](https://developer.apple.com/documentation/metal/mtldrawable/addpresentedhandler(_:))과 [표시 시각](https://developer.apple.com/documentation/metal/mtldrawable/presentedtime)을 수집한다. 화면의 물리 주사율과 OS가 해당 앱의 이미지를 표시한 속도는 다를 수 있다. 첫 표본으로부터의 상대 시각만 저장한다. `--render-stats`가 없는 일반 플레이에는 이 콜백을 설치하지 않는다.

Android에서는 렌더 장치가 `VK_GOOGLE_display_timing`을 활성화한 경우에만 [실제 표시 기록](https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPastPresentationTimingGOOGLE.html)을 조회한다. [제출 ID](https://docs.vulkan.org/refpages/latest/refpages/source/VkPresentTimeGOOGLE.html)로 원래 업데이트를 찾아 [실제 시각](https://docs.vulkan.org/refpages/latest/refpages/source/VkPastPresentationTimingGOOGLE.html)을 기록한다. 출력 희망 시각은 지정하지 않는다. 외부 스케줄러가 별도로 시각을 요청한 스왑체인에서는 RNKit 계측을 중지한다. 이 경로에서 결과가 없으면 누락 또는 대기로 남긴다. 하드웨어 구분은 위의 측정 명령에서 별개로 적용한다.

마지막 업데이트 이후 계측 결과 수집은 최대 250ms까지 이어진다. 추가 프레임은 통계에서 제외한다. 완료될 때까지 렌더러를 차단하지 않는다.

## 표시 결과를 읽는 방법

- 측정 순서는 해당 이미지가 만들어진 메인 업데이트의 번호를 따른다. 완료 순서가 바뀌어도 다른 업데이트로 기록하지 않는다. `skipped`는 OS가 표시하지 않았음을 보고한 경우, `pending`은 콜백 대기, `unavailable`은 추적할 대상이 없는 경우다. 마지막에 진행 중이던 최대 네 장만 미완료로 허용한다. 이 한도는 RNKit 검사의 선택이다.
- 유효한 표시 FPS는 (표시 횟수 − 1) ÷ (마지막 시각 − 첫 시각)으로 계산한다. 표시가 두 번 미만인 경우, 중간 기록 누락, 중복·역행한 시각은 표시 기준을 통과할 수 없다. 처음이나 끝에서 이미지를 건너뛰면 양쪽 표시 시각으로 간격을 계산할 수 없어 `skipped_boundary`로 판정하고 결과를 검증에서 제외한다. 트레이스에 원자료를 유지한다. `summary.json`의 각 회차에서 `summary.display`와 `issues`를 함께 확인한다.
- Metal은 OS 버전뿐 아니라 실제 drawable에서 표시 핸들러와 표시 시각을 모두 사용할 수 있는지 검사한다. 사용할 수 없으면 CPU 렌더 통계와 화면 변화 검사는 유지하고 해당 프레임의 표시 시각은 미측정으로 둔다. 전부 미측정이면 `display` 자료가 없다.
- 계측을 지원하지 않거나 패치가 없는 환경에서 화면 표시 시각은 미측정이다. 이때 메인 루프가 아무리 빨라도 표시 기준을 충족한 것으로 간주하지 않는다. iOS 시뮬레이터는 Mac에서의 표시 경로다. 실제 iPhone 테스트와 구분한다.
- `cadence.late`와 `cadence.stalls`는 표시 간격이 각각 목표 주기의 1.5배, 2배를 초과한 횟수다. 두 번째 수는 첫 번째 수에 포함된다. `longest_late_run`은 1.5배를 초과한 표시 간격이 연속해서 나타난 최대 개수다. 표시 검증을 통과할 수 없는 기록에는 이 수치를 출력하지 않는다. 화면에 쓰는 마이크로초 단위 반올림 이전의 시각으로 비교한다.
- `longest_gap`의 두 값은 준비 구간을 포함한 원본 기록에서 가장 긴 표시 간격의 시작·끝 업데이트 번호다. 0부터 센다. 같은 트레이스의 CSV 행에서 메인 처리 시간과 이전 업데이트로부터의 간격을 대조할 수 있다. 지연 원인은 별도 분석이 필요하다.
- 프로젝트 검사의 `--max-present-p95-ms`는 밀리초, 저장한 트레이스를 읽는 도구의 `--max-present-p95-us`는 마이크로초다. 위 명령의 18,000µs는 18ms다. 이 값과 58fps는 사용 예시다.

## 기기 상태와 장시간 검사

프로파일링을 시작할 때와 마지막 기록 직전에 `profile.power_at_start`, `profile.power_at_end`를 수집한다. [Apple의 열 상태](https://developer.apple.com/documentation/foundation/processinfo/thermalstate-swift.property)는 `nominal`, `fair`, `serious`, `critical` 중 하나다. 지원하면 저전력 모드도 함께 기록한다. [Android 열 관리 API](https://developer.android.com/ndk/reference/group/thermal)는 API 30 이상에서 지원하는 경우에만 조회한다. `none`은 OS가 열 제한이 없다고 보고한 값이다. 조회할 수 없는 값은 비워 둔다.

기록에는 두 시점의 OS 상태가 들어간다. 중간에 잠시 발생한 상태 변화는 빠질 수 있다. 온도, 발열로 인한 속도 저하나 기기 간 우열은 이 값만으로 알 수 없다. 해상도와 시나리오를 맞춘 연속 실행에서 초반·후반의 표시 간격 분포와 상태를 함께 비교한다. 실제 기기는 `--require-device`로 지정한다.

## 시작과 절전

독립 창의 `warm_up`은 준비 상태가 연속 두 번 안정될 때까지 시뮬레이션을 보류한다. 프로젝트 템플릿은 15초를 한도로 둔다. 로딩 화면을 사용한 숨긴 창은 첫 렌더 시도가 끝나면 표시를 요청한다. macOS에서 숨겨진 창의 표면 취득이 생략될 수 있기 때문이다. 커버를 한 번 제출한 뒤에야 로딩 단계의 완료를 허용한다. `loading_submitted`는 CPU 제출 시각이다. 시간을 초과하면 게임은 시작하고 검증은 실패로 남긴다.

내장 뷰에서 `OnDemand`는 첫 프레임 뒤에도 렌더 파이프라인이 대기 중이면 갱신을 계속 요청한다. 대기가 해소되면 추가 두 프레임을 요청하고, 해소되지 않으면 최대 15초 뒤에 멈춘다. `Paused`는 이 재시도보다 우선한다.

## macOS 표시 시각 검증

2026-12-30. MacBook Pro M1 Pro, macOS 27.2.1, Metal, 2304×1440에서 같은 최적화 SDK에 연결한 새 프로젝트의 단일 도형을 사용했다. 독립 창, 120틱, 초기 별도 실행 뒤 90회 제외, 회당 1,200장의 표시 시각과 1,199개 간격을 대조했다. [실행별 통계와 트레이스 식별값](results/metal-display-m1.json)

| 순서 | 차원 | 메인 갱신/초 | 틱/초 | 표시 FPS | 표시 간격 p99 | 최대 |
|---|---|---:|---:|---:|---:|---:|
| 1 | 2D | 120.00 | 120.00 | 120.00 | 8.334ms | 8.374ms |
| 2 | 3D | 119.51 | 120.01 | 119.50 | 8.333ms | 16.667ms |
| 3 | 3D | 120.01 | 120.01 | 120.00 | 8.333ms | 8.360ms |
| 4 | 2D | 119.89 | 119.99 | 120.00 | 8.334ms | 8.334ms |

네 차례에 OS가 보고한 건너뛴 이미지와 미확인 콜백은 모두 0이었다. 두 번째 실행의 576 → 577번 사이에서 화면 표시는 16.667ms, 메인 루프의 시작 간격은 8.015ms, 577번 메인 처리 시간은 8.534ms였다. 이 회차의 1,199개 표시 간격 중 5개가 1.5주기를 초과했고, 최장 두 번 연속 발생했다. 2주기를 초과한 간격은 없었다. 다른 세 회차의 1.5주기 초과도 없었다. 개별 앱 프레임을 모두 표시했더라도 일정한 시각에 화면이 갱신됐다고 단정할 수 없다. 단순 장면의 macOS 결과는 무거운 게임, 모바일 실기기와 Windows의 성능을 보증하지 않는다.

### 표시와 화면 변화 동시 검사

2026-12-31 KST. M1 Pro의 Metal 독립 창에서 새 프로젝트의 회전 사각형과 상자를 각각 두 번 검사했다. Rust 1.97.1과 `play` 프로필을 썼다. 창 버퍼는 2304×1440, 시뮬레이션은 120틱, 목표 표시는 120Hz다. 준비 90장을 제외하면 회당 720장과 719개 간격이 남는다. [원본 식별값과 8회 결과](results/standalone-mac.json)에 빌드와 일부 겹쳤던 짧은 2D 측정도 분리해 남겼다.

| 차원 · 회차 | 실제 표시 FPS | p95 | p99 | 최대 간격 | 1.5주기 초과 | 2주기 초과 | 색이 바뀐 표본 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 2D 1 | 118.03 | 8.334ms | 16.666ms | 33.333ms | 9 | 2 | 85 |
| 2D 2 | 119.67 | 8.333ms | 8.334ms | 16.667ms | 2 | 0 | 80 |
| 3D 1 | 120.00 | 8.333ms | 8.333ms | 8.334ms | 0 | 0 | 128 |
| 3D 2 | 120.00 | 8.333ms | 8.333ms | 8.336ms | 0 | 0 | 126 |

네 회차 모두 대기·건너뜀·무효 표시는 0이었다. 독립적으로 첫 표시와 마지막 표시의 나노초 차를 계산하고 구간 수로 나눈 결과, 리포트와 초당 0.005장 이내로 일치했다. `--verify-motion`은 측정 뒤 창에서 읽은 두 이미지의 RGB 표본 132,768개를 대조했다. 이 검사는 보이는 내용에 변화가 있었는지만 확인한다. 2D 첫 회차는 평균 표시율과 p95 조건을 통과해도 33.333ms 간격이 있었다. 120Hz 지원과 모든 장면의 120fps 유지는 따로 평가한다.

같은 검사를 하려면 `rnkit game profile --project <프로젝트> --target desktop --frames 810 --rounds 2 --render-stats --target-hz 120 --verify-motion --min-present-fps 110 --max-present-p95-ms 10 --out <새 폴더>`를 실행한다. 장면과 전원 상태, 창 크기, 기기, 검증 조건을 함께 기록한다.

## 실제 2D · 3D 작업량에서 Mac 표시 간격

2026-12-30, Apple M1 Pro, Metal, 2560×1440, 최적화한 검증 빌드의 자동 입력. 장면마다 시뮬레이션은 60틱, 표시는 120Hz 요청이다. 첫 90회 이후 실제 표시된 프레임과 그 사이 간격을 썼다. [다섯 회의 결과와 추적 파일 식별값](results/metal-workloads-m1.json)에 누락·지연·열 상태도 포함한다.

| 순서 | 장면 | 플레이 시작 | 표시 수 | 표시 fps | p95 | p99 | 최장 |
|---|---|---:|---:|---:|---:|---:|---:|
| 1 | Bloomfall 2D | 10.33초, 준비 시간 초과 | 1,200 | 108.75 | 16.67ms | 25.00ms | 41.67ms |
| 2 | Skyreach 3D | 9.48초, 준비 시간 초과 | 1,200 | 무효 | — | — | — |
| 3 | Skyreach 3D | 0.66초 | 1,800 | 118.55 | 8.33ms | 16.67ms | 33.33ms |
| 4 | Bloomfall 2D | 0.60초 | 1,800 | 119.07 | 8.33ms | 8.33ms | 29.17ms |
| 5 | Skyreach 3D | 1.16초 | 1,800 | 118.42 | 8.33ms | 16.67ms | 33.33ms |

두 번째 실행의 표시 시각 하나가 유효하지 않아 간격과 평균을 계산하지 않았다. 첫 실행과 재실행의 준비 지연이 다르다. OS 캐시 상태를 통제하지 않았으므로 원인을 캐시 하나로 단정하지 않는다. 마지막 세 번에서도 120Hz 기준 8.33ms를 넘긴 프레임이 있었다. 지속 120fps 판정은 보류한다. 이 측정은 Studio 편집 창과 모바일 기기 결과에 적용할 수 없다.

### Studio와 프로젝트의 틱이 다를 때

Studio가 초당 120회 진행하고 프로젝트는 초당 60틱이라면 첫 구간에 누른 점프를 다음 프로젝트 틱에서 한 번 처리한다. 방향은 가장 최근 값으로 갱신하고 주 동작, 보조 동작, 초기화의 짧은 누름을 누적한다. 일시 정지, 입력 취소, 재개 이전에 모은 동작은 버린다. `tools/rnkit-studio/src/viewport/clock.rs`에서 30, 60, 90, 120, 144틱 프로젝트를 확인한다.

로컬 실행에서는 `rnkit game profile --target desktop`을 쓴다. Mac에서는 `--target macos`, Windows에서는 `--target windows`도 같은 로컬 측정 대상이다. `rnkit game build --target desktop`은 현재 데스크톱 패키지를 선택한다. [3D 모델만 있는 앱 측정](quality.ko.md#실제-mac-앱)에서 게임 틱과 OS의 실제 표시를 구분해 볼 수 있다.
