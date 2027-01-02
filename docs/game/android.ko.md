# RNKit 게임을 Android에서 실행하기

[설계 기준](design.ko.md) · [표면 수명 계약](runtime.ko.md#android에서-뷰를-닫을-때) · [가상 장치 측정값](results/android-lifetime.json)

## 기존 RNKit 앱에 게임 뷰 추가하기

앱의 화면과 내비게이션을 유지할 때는 일반 Android Activity가 창을 소유한다. `rnkit game add`가 [rnkit-game](../../crates/rnkit-game) 의존성과 필요한 로컬 패치를 연결한다. `--dimension both`를 쓰면 2D·3D를 함께 쓸 수 있다. 앱에서는 [game_view](../../crates/rnkit-game/src/view.rs)에 장면을 만드는 함수를 전달한다.

```sh
rnkit game add --project ./my-app --host native --dimension 2d
rnkit build android --debug --manifest-path ./my-app/Cargo.toml
```

이 경로에서는 사용자가 Android 진입점을 추가하거나 Activity를 교체할 필요가 없다. 화면에서 `game_view`를 제거하면 이전 마운트의 명령 통로가 닫힌다. 저장·네트워크 응답에는 `view.handle().pinned()`를 사용하면 다시 열린 다른 장면에 명령이 전달되지 않는다. Android에서 표면 해제 완료 시점까지 기다려야 하는 고급 연동은 [game_view_with_handle](../../platforms/android/rnkit-game-android/src/surface.rs)과 `GameViewHandle::close`를 사용한다. 종료 콜백이 올 때까지 뷰를 유지한다.

## 게임 전용 앱 만들기

```sh
rnkit game init ./workshop --dimension 2d --hz 120
rnkit game build --project ./workshop --target android
```

이 경로에서는 게임이 창을 소유한다. [생성한 프로젝트](../../tools/rnkit/src/game/common.rs.in)의 `android_main`이 Bevy에 앱을 등록한 후 실행한다. [패키저](../../tools/rnkit-game-build/src/package/android.rs)는 `android.app.NativeActivity`를 지정하고, 심볼을 정리한 ARM64 라이브러리에서 진입점 공개 여부, 미해결 `android_main` 참조와 각 로드 구간의 16KB 정렬을 검사한다. `--hz 120`은 초당 시뮬레이션 틱 수다. 화면에 실제 표시된 프레임은 별도로 기록한다.

### 로딩 단계에서 발견한 문제

일반 RNKit 앱에 뷰만 추가한 경우에도 Bevy가 사용하는 [android-activity](https://docs.rs/android-activity/0.6.2/android_activity/)가 `ANativeActivity_onCreate`를 내보낸다. 이 함수가 참조하는 `android_main`을 찾지 못해 기존 앱은 화면을 만들기 전 `UnsatisfiedLinkError`로 종료됐다. Cargo 검사와 APK 생성은 성공했고, 기존 갤러리는 자체 진입점을 가지고 있어 이 경로를 검출하지 못했다.

[Android 뷰 어댑터](../../platforms/android/rnkit-game-android/src/activity.rs)가 [약한 심볼](../../platforms/android/rnkit-game-android/src/activity.S)을 제공한다. 독립 게임이 직접 정의한 함수가 우선한다. 인자와 반환 주소를 유지한 채 같은 Rust ABI의 함수에 제어를 넘겨 `AndroidApp`이 정상적으로 해제되도록 했다. NDK의 별도 오브젝트를 사용해 Rust의 전체 링크 시간 최적화가 두 함수를 같은 오브젝트로 합치지 않도록 했다. `cc`는 해당 뷰의 빌드 단계에서만 쓴다.

2026-12-31 KST. NDK 27.1로 ARM64·ARMv7·x86_64·x86에서 어셈블리와 약한 심볼을 확인했다. ARM64의 작은 연결 검사에서 LTO off·thin·fat을 내장 및 독립 두 경로에 적용했다. 내장 시 라이브러리 내부에서 참조가 해결되고 독립 시 프로젝트의 강한 진입점이 선택됐다. 실제 앱 실행 대상은 ARM64다.

## 반복 진입과 종료

[전용 검사 화면](../../tools/rnkit-game-profiler/checks/android/lib.rs)은 일반 RNKit 화면에 높이 192의 게임 뷰를 설치한다. 매번 6틱과 두 번 이상의 그리기 호출을 기다린다. 명시적 종료에서는 두 요청을 연속으로 보내고, 두 요청이 모두 완료된 후 한 번 더 요청한다. 콜백마다 장면과 월드에 둔 표식의 파괴 횟수를 비교한다. 기본 `game_view`의 화면 전환 검사에서는 이벤트를 받자마자 명령을 보낸 뒤 뷰를 제거하고, 이전 핸들의 명령 거부와 수신기 해제를 확인한다.

[작업 스레드](../../platforms/android/rnkit-game-android/src/worker.rs) 두 개까지 유휴 상태로 유지하며 GPU 장치의 보존 기한은 5초다. [수집기](../../tools/rnkit-game-profiler/checks/android/collect.py)는 같은 프로세스에서 7초 이상 지난 유휴 시점에 Rust 할당 계수, 프로세스 상태와 Android `dumpsys meminfo`를 대조한다. Java 회수 요청은 비교용 검사 앱에서만 사용한다. 일반 SDK는 강제 회수를 요청하지 않는다.

2026-12-31의 측정 환경은 Android 36 ARM64 에뮬레이터, 1080×2424, 420dpi, 호스트 Apple M1 Pro, Rust 1.97.1 및 디버그 앱이다. 에뮬레이터가 Vulkan 장치로 Apple M1 Pro를 선택했다. 이 값으로 실기기 성능·발열·배터리 소모를 추정할 수 없다.

### 관찰한 결과

- 일반 종료 500회에서 장면 500개, 월드 표식 500개, 콜백 1,500건을 확인했다. 장치 캐시가 만료되는 지점마다 가상 장치 로그에서 생성과 소멸을 대조했다. Vulkan 장치와 인스턴스는 각각 10개씩 생성되고 해제됐다.
- 공개 `game_view`를 이벤트 처리 중 제거하는 경로는 100회 모두 이전 명령을 거부했고 다음 유휴 시점까지 이벤트 수신기가 해제됐다. 일반 종료와 달리 GPU 정리 완료 콜백을 사용하지 않는다.
- Java 프록시가 화면 통로를 계속 소유하던 코드를 수정했다. 100회씩 진입한 직후 같은 조건의 200·300·400·500회 지점에서 회수 요청 전 Rust 할당량은 717,478바이트에서 655,078바이트로 62,400바이트 줄었다. 두 빌드 모두 회수 요청 뒤에는 592,830바이트였다. 이 차이는 먼저 해제된 Rust 할당량이며 프로세스 전체 절감량은 확인되지 않았다.

마지막 500회는 앱이 Java 회수를 요청하지 않았다. 매 시점의 값은 [전체 기록](results/android-lifetime.json)의 `final_explicit_natural`에서 가져왔다.

| 종료 횟수 | Rust 생존 바이트 | Android 네이티브 힙 할당량(KiB) | Android View 수 |
|---:|---:|---:|---:|
| 200 | 654,478 | 51,569 | 108 |
| 300 | 654,478 | 52,542 | 108 |
| 400 | 592,078 | 48,532 | 8 |
| 500 | 654,478 | 51,258 | 108 |

수치는 중간에 내려갔다가 다시 올랐다. Android의 View 수에는 게임 밖의 컨트롤도 포함된다. 메모리 관찰 자체가 회수에 영향을 줄 수 있다. Rust 할당, 네이티브 힙, RSS와 PSS는 범위가 겹친다. 이 값을 합산하거나 이 검사로 드라이버·Java·장시간 실행에서의 누수 부재를 보장할 수 없다.

### 같은 검사를 재현하기

저장소 루트에서 빌드한 `rnkit`, Android SDK·NDK, `adb`, Python 3과 **전용 ARM64 에뮬레이터**를 사용한다. 아래 앱 ID와 프로젝트 폴더는 이 검사 전용이다. 다른 앱이 설치된 장치에 덮어쓰지 않는다. 생성한 프로젝트의 `[package.metadata.rnkit.android]`에는 `abis = ["arm64-v8a"]`, `min_sdk = 28`을 지정한다. 검사 앱의 이름은 수집기가 실행하는 Activity의 패키지명에 사용된다.

```sh
app=target/rnkit-lifetime-check
tool=tools/rnkit-game-profiler/checks/android
serial=emulator-5584
rnkit init "$app" --name rnkit-lifetime --id dev.rnkit.gameviewcheck --targets android --kit-path "$PWD" --no-ai
rnkit game add --project "$app" --host native --dimension 2d --kit-path "$PWD"
cp "$tool/lib.rs" "$tool/heap.rs" "$app/src/"
```

위의 ABI와 최소 SDK 설정을 확인한 뒤 실행한다. `--output`은 매번 새 디렉터리를 지정한다.

```sh
RNKIT_CYCLES=500 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 rnkit build android --debug --manifest-path "$app/Cargo.toml"
adb -s "$serial" install "$app/target/rnkit/android/debug/App.apk"
python3 -B "$tool/collect.py" --serial "$serial" --cycles 500 --output "$app/target/lifetime-500"
```

회수 요청을 비교할 때는 빌드에 `RNKIT_COMPARE_GC=1`, 수집기에 `--compare-gc`를 함께 전달한다. 기본 뷰 제거 경로는 빌드에 `RNKIT_IMPLICIT=1`, 수집기에 `--implicit`를 함께 쓴다. 수집기는 장면·월드·콜백·그리기 횟수와 유휴 시간을 확인한다. Vulkan 객체 수는 별도로 같은 구간의 전용 에뮬레이터 호스트 로그를 확인한다.

## 표시 주기 읽기

독립 프로젝트는 `game.json`의 시뮬레이션 주기를 유지한다. `--target-hz`는 시간 예산이다. 출력 디렉터리는 매번 새 경로를 지정한다.

```sh
rnkit game profile --project ./workshop --target android --device emulator-5584 \
  --rounds 2 --frames 330 --target-hz 60 --render-stats --out ./captures/android-01
```

결과의 `summary.json`을 열어 다음 값을 따로 본다.

| 필드 | 의미 |
|---|---|
| `rounds[].summary.tick_hz` | 초당 실행한 고정 시뮬레이션 틱 수 |
| `rounds[].summary.hz` | 초당 메인 업데이트 수. 위 예에서는 90회 준비 후 240회 계측 |
| `rounds[].summary.display` | 개별 프레임에 대응하는 표시 기록. 근거가 없으면 표시 예산 검증 실패 |
| `rounds[].android_surface` | 계측 직후 해당 QA 창의 SurfaceFlinger 최근 표본. 지원되지 않으면 생략 |

[수집 코드](../../tools/rnkit-game-build/src/package/capture/surface.rs)는 `.qa` 창의 정확한 NativeActivity 레이어 하나를 찾고 [Android FrameTracker](https://android.googlesource.com/platform/frameworks/native/+/refs/heads/main/services/surfaceflinger/FrameTracker.cpp#170)가 보고한 두 번째 열의 실제 표시 시각을 사용한다. 첫 줄은 디스플레이 주기다. `offsets_ns`는 첫 유효 시각을 0으로 두며 `unresolved_tail`은 아직 확정되지 않은 끝 표본 수다. 중간에 비거나 역전된 값, 레이어 중복은 제외한다. 표본 시간이 메인 루프 계측과 다르므로 이 값으로 표시 예산을 판정하지 않는다.

## 독립 창의 실제 2D·3D 갱신과 표시

2026-12-31 KST, Rust 1.97.1과 NDK 27.1.12297006, `play` 최적화 빌드. Apple M1 Pro, Android API 36 ARM64 Ranchu 가상 장치, Vulkan과 MoltenVK 1.4.0, 2,424×1,080, 60Hz 환경이다. 시뮬레이션은 120Hz, 계측 예산은 60Hz다. 매 회차 앱을 다시 시작해 90회를 준비한 뒤 표에 적힌 횟수만큼 측정했다. 두 수치는 각 회차의 값이다. [실험과 폐기 결과를 포함한 56회 기록](results/android-profiles.json)에서 설정, 긴 프레임 수, 버린 시뮬레이션 시간, 원본 기록의 식별값을 볼 수 있다.

| 장면과 조건 | 회차당 표본 | 초당 갱신 | 초당 시뮬레이션 틱 | 갱신 간격 p95 (ms) | 계측 직후 레이어 표시/초 |
|---|---:|---:|---:|---:|---:|
| 2D 변경 전 | 240 | 57.55 / 59.28 | 119.90 / 120.03 | 23.04 / 20.45 | 59.52 / 60.04 |
| 2D 적용 후 | 390 | 60.00 / 59.08 | 119.99 / 119.98 | 18.58 / 19.49 | 59.99 / 60.01 |
| 3D 변경 전 | 240 | 29.73 / 29.34 | 119.92 / 120.06 | 39.85 / 38.81 | 29.18 / 29.86 |
| 3D 순차 실행만 | 240 | 43.13 / 43.99 | 120.06 / 120.05 | 28.89 / 28.29 | 39.78 / 43.49 |
| 3D 두 변경 적용 후 | 390 | 57.44 / 58.82 | 119.01 / 120.04 | 22.12 / 22.07 | 59.53 / 58.59 |
| 3D 257개 노드 적용 후 | 390 | 56.53 / 57.78 | 119.57 / 119.86 | 22.66 / 22.88 | 59.09 / 58.15 |

표의 마지막 열은 계측을 끝낸 뒤 읽은 레이어 표본이다. 갱신과 일대일로 연결할 수 없다. 3D 기본 장면의 첫 회차에서는 시뮬레이션 시간 57.306ms를 버렸다. 60Hz 한 주기 16.67ms가 넘는 갱신이 여전히 많다. 휴대폰에서의 성능, 120fps 표시나 모든 게임의 안정적인 60fps는 이 결과로 보장할 수 없다.

### 바꾼 실행 경로

1. [독립 창 호스트](../../crates/rnkit-game-host/src/lib.rs)가 Android의 `ro.kernel.qemu=1`과 `ro.hardware.vulkan=ranchu`를 함께 확인한 경우에 표준 스케줄 안의 시스템을 순서대로 실행한다. 렌더 스레드와 비동기 작업은 유지한다. 2D 메인 CPU p95가 6.57·6.58ms에서 0.73·0.91ms로 줄었다.
2. 같은 조건에서 [SDK 씬 카메라](../../crates/rnkit-game/src/scene_render.rs)를 만들 때 `NoIndirectDrawing`을 붙인다. 매 프레임 카메라의 모드를 바꾸지 않는다. 해상도·재질·조명·그림자·고정 틱은 유지한다. 직접 생성한 카메라와 내장 GameView는 자동 변경 대상에서 제외한다. 다른 장치에서는 기본 GPU 경로를 유지한다. 개발자가 비교하려면 시작 전 `GameScene::install`에서 `app.insert_resource(rnkit_game::scene::DirectSceneDrawing)` 또는 `app.world_mut().remove_resource::<rnkit_game::scene::DirectSceneDrawing>()`을 사용한다.

### 같은 그림인지 확인한 방법

회전하는 3D 기본 상자와 257개 노드의 부하 장면을 분리했다. 부하 장면은 바닥 한 개, 한 변에 16개씩 간격 0.37로 배치한 256개 도형, 일곱 높이와 세 가지 재질을 썼다. 정지 상태에서 기존 경로, 직접 그리기 실험, 최종 SDK로 각각 두 장씩 별도 캡처했다. 여섯 장의 2,424×1,080 전체 RGBA가 바이트 단위로 일치했다. 이후 바닥 외의 각 도형을 Y축으로 초당 0.72라디안 회전시켰다.

| 화면 변화 검사를 켠 조건 | 회차당 표본 | 초당 갱신 | 갱신 간격 p95 (ms) |
|---|---:|---:|---:|
| 2D 최종 | 390 | 60.02 / 60.00 | 18.57 / 18.64 |
| 3D 순차 실행, 간접 그리기 | 390 | 42.98 / 43.08 | 29.70 / 29.25 |
| 3D 순차 실행, SDK 직접 그리기 | 390 | 58.76 / 52.13 | 22.19 / 31.40 |
| 3D 257개, 간접 그리기 | 195 | 22.15 / 22.40 | 55.65 / 55.39 |
| 3D 257개, SDK 직접 그리기 | 195 | 57.85 / 56.21 | 23.44 / 24.49 |

기본 상자의 두 번째 직접 그리기 회차는 p99가 105.028ms였고 시뮬레이션 시간 44.435ms를 버렸다. 빈 화면이 되는 CPU 메시 실험은 약 60회/초였어도 결과에서 제외하고 변경을 되돌렸다. [화면 변화 검사](timing.ko.md#화면-변화-검사)는 도형을 뺀 장면을 `uniform`으로, 정지한 257개 장면을 세 번 읽은 뒤 변화 0으로 분류했다. 두 조건 모두 의도대로 검증 명령이 실패하고 자료가 보존됐다. 이 검사에서 화면을 읽는 동안 추가 프레임이 제출되므로 레이어 수집은 별도의 실행에서 진행한다.

## 생성 프로젝트의 HUD와 3D 측정

2026-12-31 KST. [네 환경에서 비교한 새 프로젝트](quality.ko.md#생성-프로젝트를-네-환경에서-실행한-결과)는 화면 버튼과 무음 효과 파일을 포함한다. 앞의 독립 창 검사와 콘텐츠·기능 조합이 다르다. API 36 ARM64 에뮬레이터, M1 Pro, Vulkan/MoltenVK에서 `play` 빌드가 90회 준비 후 240회 갱신되는 동안 집계했다. 호스트의 다른 빌드와 겹친 회차가 있다.

- [2D 같은 APK 8회](results/android-dx-compare-2d.json)와 [3D 같은 APK 8회](results/android-dx-compare-3d.json)에서 해상도와 밀도를 함께 바꾸고 렌더 계측을 켰다 끈 뒤 반대 순서로 반복했다. 픽셀 읽기 검사는 끈 상태였다. 2D 갱신은 2424×1080, 420dpi에서 초당 58.78~60.02회, 1616×720, 280dpi에서 56.27~60.00회다. 3D는 각각 42.57~48.16회와 43.62~47.97회로 범위가 겹친다. 낮은 해상도에서도 한 회차는 따라잡기 한도 초과로 110.637ms를 버렸다. 이 결과를 근거로 기본 해상도를 내리지는 않는다.
- [같은 앱의 SurfaceFlinger 기록](results/project-dx-android-display.json)은 회차가 끝난 직후 레이어 하나의 최근 127개 표시 시각을 읽은 것이다. 60Hz 환경에서 2D는 네 번에 걸쳐 초당 59.96~60.00회, 3D는 원래 해상도 두 번에 각각 49.54회와 46.61회였다. 3D의 간격 p95는 33.61ms와 34.97ms다. 126개 간격 중 25ms를 초과한 횟수는 26회와 33회다. 루프 주기와 별개로 화면에서도 빠진 프레임이 보인다.
- [별도 GPU 구간 측정](results/project-dx-android-gpu.json)에서 3D는 초당 갱신 48.37회, 고정 틱 120.11회였다. 메인 작업 p95는 1.854ms, 렌더 스레드 CPU 전체 구간은 25.488ms, 이 중 제출 구간의 p95는 8.564ms였다. GPU에서 관찰한 9개 구간은 각각 139개 표본이며 가장 큰 p95는 0.441ms였다. 비동기 결과의 일부가 빠지고 중첩 구간도 있어 합계나 전체 GPU 점유 시간으로 해석할 수 없다. 병목을 분리하려면 호스트 부하를 낮추고 같은 콘텐츠에서 HUD 합성, 오디오, 렌더 제출을 한 번에 하나씩 바꿔야 한다.

두 가상 장치 결과는 실제 휴대폰의 프레임 유지, 발열, 표시 지연에 대한 판정을 대신하지 않는다.
