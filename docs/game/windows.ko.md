# Windows에서 확인한 RNKit 게임 엔진

[최초 기획과 구현 현황](implementation.ko.md) · [실행 기록](results/windows-runtime.json) · [두 GPU의 표본](results/panel-composition.json) · [Windows 접속 확인](quality.ko.md#7-windows-실행-환경-확인)

## 어떤 환경에서 무엇을 실행했나

2026-12-31 KST에 Windows 11 Pro x64에서 Rust 1.97.1 MSVC로 직접 빌드하고 실행했다. 빌드·CPU·오프스크린 검사는 SSH 세션 0에서, 실제 WinUI 창과 DXGI 합성은 같은 사용자로 로그인한 데스크톱에서 실행했다. 디스플레이 설정은 165Hz였다. 이 숫자로 엔진의 프레임 속도를 추정하지 않는다.

| 대상 | 실행 결과 | 범위 |
|---|---|---|
| SDK·GPU·Windows 호스트 | 76개 통과, 7개 기본 제외 | 기본 기능과 오디오·양쪽 물리·Lightyear·셰이더를 함께 빌드했다. 제외한 검사는 오프스크린 GPU 2개, 실제 DXGI 합성 1개, CPU 비용 측정 4개다. |
| Android 관련 공통 코드 | 작업 스레드 검사 6개, 게임 패키저 16개 통과 | Windows에서 실행 가능한 종료·재사용, ELF 진입점·정렬과 합성기 표본 해석 등 CPU 검사를 포함한다. 별도 APK 빌드와 Android 실행은 [가상 장치 기록](android.ko.md)에 둔다. |
| Studio | 창 없는 구성 22개, 데스크톱 구성 30개 통과 | 두 구성은 일부 검사를 공유한다. 데스크톱의 별도 GPU 검사와 무음 재생 검사도 통과했다. WinUI 실행 폴더는 디버그와 최적화 구성에서 생성했다. |
| 2D·3D 합성 | NVIDIA GeForce GTX 1660 SUPER, DX12 | 실제 GPU의 오프스크린 텍스처에서 두 카메라의 크기와 5개 위치를 14개 조건으로 확인했다. |
| 렌더러 수명 | 별도 GPU 검사 통과 | 뷰가 닫힌 뒤 공용 셰이더와 2D 바인딩의 강한 핸들이 해제됐다. 전체 프로세스의 누수 여부는 별도 항목이다. |
| 오디오 | 오프라인 믹서 24개, 출력 기능 27개, 별도 검사 3개 통과 | 세 구성이 일부 검사를 공유한다. 기본 출력의 48kHz 무음 처리, 재연결, 월드 종료를 확인했다. |
| 실제 데스크톱 합성 | 로그인한 창과 DXGI 합성 행렬 5개 조건 통과 | 세션 0에서는 D3D12 장치와 큐를 만들고 `CreateSwapChainForComposition`에서 `0x887A0022`를 받았다. 같은 PC의 대화형 데스크톱에서 다시 검사했다. |

### 프로젝트 생성부터 Windows 실행 파일까지

같은 PC에서 `rnkit game init`과 `rnkit game build`를 실행했다. 각각 별도의 작업 디렉터리에서 120Hz 시뮬레이션을 선택했다. 패키지 이름·앱 ID·검증용 패키지 여부를 영수증과 대조하고 실행 파일의 MZ 서명, PE 헤더와 x64 머신 값을 확인했다.

| 대상 | 첫 play 빌드 시간 | 최초 실행 파일 | 화면 검사 추가 후 재빌드 |
|---|---:|---:|---:|
| 2D | 5분 54초 | 51,978,752바이트 | 52,030,464바이트 |
| 3D | 8분 57초 | 67,858,432바이트 | 67,932,672바이트 |

두 빌드는 Cargo 캐시를 공유했다. 빌드 시간에는 최초 의존성 확보와 캐시 상태가 영향을 준다. 실행 파일의 검증만으로 데스크톱 표시 성능을 판단할 수 없다.

처음에는 디버그 구성에서 `rnkit --version`부터 `0xC00000FD`로 종료됐다. MSVC 실행 파일의 기본 스택 예약은 1,048,576바이트였다. 같은 `-Cdebuginfo=0 -Ccodegen-units=1` 조건의 어셈블리에서 clap 명령을 만드는 세 중첩 함수의 예약 요청이 634,568 + 276,216 + 125,224바이트였다. 다른 호출과 정렬에 쓸 공간이 거의 남지 않았다. [최상위 명령의 인자 생성](../../tools/rnkit/src/main.rs)을 분리해 첫 함수가 요청하는 크기를 368,968바이트로 낮췄다. 이 값은 함수별 스택 프레임 예약량이다. 실제 프로세스 전체의 최대 사용량은 따로 계측하지 않았다.

[실행 파일 자체를 호출하는 회귀 검사](../../tools/rnkit/tests/short_commands.rs)로 버전과 주요 게임 명령의 도움말을 확인한다. CLI 단위 검사 43개, 실행 파일 검사 4개가 통과했다. 기본 2D·3D 프로젝트와 Studio는 `examples/sunward` 없이도 생성·편집할 수 있다. 구형 데모 복사 옵션 `--with-studio`만 해당 템플릿이 필요하다. 파일이 누락된 경우 이제 오류가 필요한 파일을 알려주고 프로젝트 폴더를 남기지 않는다.

### 배율 변경을 놓친 이유와 수정

물리 크기를 256×192픽셀로 유지하고 배율만 1에서 2로 변경했을 때 [회귀 검사](../../crates/rnkit-game/tests/composite_gpu.rs)에서 카메라가 256×192포인트를 계속 보고했다. Bevy 0.20.1이 이미지의 픽셀 크기가 그대로인 경우 이전 카메라 계산을 재사용했다. [패널 연결](../../crates/rnkit-gpu/src/image_target.rs)에서 배율이나 패널 크기가 변경될 때만 투영 갱신을 알리고 [3D 내부 해상도](../../crates/rnkit-game/src/resolution.rs) 변경 시에도 같은 규칙을 적용했다.

| 패널 픽셀 | 배율 | 3D 내부 비율 | 3D 픽셀 | 2D 픽셀 | 논리 크기 |
|---|---|---|---|---|---|
| 256×192 | 1 | 1 | 256×192 | 256×192 | 256×192 |
| 256×192 | 2 | 1 | 256×192 | 256×192 | 128×96 |
| 256×192 | 2 | 0.5 | 128×96 | 256×192 | 128×96 |
| 256×192 | 1 | 0.5 | 128×96 | 256×192 | 256×192 |
| 192×320 | 2 | 0.5 | 96×160 | 192×320 | 96×160 |
| 192×320 | 2 | 1 | 192×320 | 192×320 | 96×160 |
| 320×192 | 1 | 1 | 320×192 | 320×192 | 320×192 |
| 256×192 | 1 | 1 | 256×192 | 256×192 | 256×192 |
| 300×240 | 1.25 | 0.8 | 240×192 | 300×240 | 240×192 |
| 300×240 | 1.5 | 0.8 | 240×192 | 300×240 | 200×160 |
| 300×240 | 1.5 | 0.65 | 195×156 | 300×240 | 200×160 |
| 301×241 | 1.5 | 0.65 | 196×157 | 301×241 | 약 200.67×160.67 |
| 301×241 | 1.25 | 1 | 301×241 | 301×241 | 240.8×192.8 |
| 256×192 | 1 | 1 | 256×192 | 256×192 | 256×192 |

표의 논리 크기는 UI와 포인터가 사용하는 패널의 크기다. 축소한 3D 이미지는 가로와 세로 픽셀 수를 정수로 반올림하고 카메라의 논리 높이를 패널과 일치시킨다. 이 표의 3D 논리 폭과 패널 폭 차이는 모두 1포인트 미만이었다.

Apple M1 Pro의 Metal과 NVIDIA의 DX12에서 각 조건을 두 번 연속 만족해야 통과한다. 마지막 캡처의 중앙 UI, 노출된 메시, 바탕, 12포인트 위치의 UI, 다른 배율에서 UI가 있던 위치를 대조했다. 선택한 픽셀의 8비트 채널 차이는 최대 1이었다. 두 화면 전체의 일치, 전환 직후 첫 프레임의 정확성, 스왑체인 표시 주기는 이 검사에서 측정하지 않는다.

### 축소 이미지의 수명

3D 비율을 0.5 → 0.8 → 1.0 순서로 64회 바꿨다. 0.8에서는 0.5에 쓰던 이미지 핸들을 재사용하고 1.0에서는 패널로 복귀한다. 6회 더 갱신한 뒤 사용이 끝난 64개 모두 강한 참조가 사라졌으며 `Assets<Image>`와 `RenderAssets<GpuImage>`에서도 빠졌다. 패널의 이미지는 양쪽에 남았다. 이 검사는 엔진에서 자원을 붙잡는 문제를 다룬다. GPU 드라이버의 예약 메모리, 운영체제의 메모리 압력, 실제 창을 닫고 다시 열 때의 메모리는 별도 관찰 대상이다.

## 최적화 구성에서 측정한 CPU 시간

같은 PC에서 `play` 빌드로 [장면 측정](../../crates/rnkit-game/tests/playback/cost.rs)을 실행했다. 4,096개 노드에 대해 각각 16회 작업의 평균을 한 표본으로 삼아 예열 후 128개를 모았다. [원자료](results/windows-runtime.json)의 `optimized_profile`에는 동일 구성의 씬 오디오 동기화 및 믹싱 시간도 있다. 이번 표는 한 번 실행한 결과다. 장치 간 우열이나 전체 프레임 시간은 이 자료로 판단할 수 없다.

| 작업 | p50 (µs) | p95 (µs) | p99 (µs) |
|---|---:|---:|---:|
| 끝 노드 한 개 수정 | 0.112 | 0.112 | 0.443 |
| 하위 63개를 포함한 그룹 수정 | 2.068 | 2.093 | 2.293 |
| 정지 장면 한 틱과 보간 | 94.912 | 100.556 | 105.981 |
| 64개 이동, 한 틱과 보간 | 104.768 | 109.462 | 112.581 |
| 전체 이동, 한 틱과 보간 | 460.212 | 470.237 | 474.687 |
| 정지 장면의 3D 표시 준비 | 113.750 | 120.287 | 126.068 |
| 노드 드래그와 3D 표시 준비 | 116.956 | 124.043 | 127.231 |

## 재현 방법

저장소 루트의 PowerShell에서 실행한다. 의존성 경계 검사는 Cargo를 오프라인 모드로 호출하므로 새 작업 폴더에서는 먼저 잠금 파일의 Windows용 패키지를 확보한다. GPU 검사는 별도 프로세스에서 한 번에 하나씩 실행한다.

```powershell
cargo fetch --locked --target x86_64-pc-windows-msvc
$env:WGPU_BACKEND = 'dx12'
$features = 'rnkit-game/audio,rnkit-game/physics2d,rnkit-game/physics3d,rnkit-game/net-lightyear,rnkit-game/shader'
cargo test --locked --offline -p rnkit-game -p rnkit-gpu -p rnkit-game-windows --features $features --lib --tests --no-fail-fast
cargo test --locked --offline -p rnkit-game --features $features --test composite_gpu -- --ignored --nocapture --test-threads=1
cargo test --locked --offline -p rnkit-game --features $features --test shader_gpu -- --ignored --nocapture --test-threads=1
cargo test --locked --offline -p rnkit-game-audio --features output --lib -- --ignored --nocapture --test-threads=1
cargo test --locked --offline --profile play -p rnkit-game --features audio --test playback -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline --profile play -p rnkit-game --features audio --lib -- --ignored --nocapture --test-threads=1
```

## Studio 빌드와 창 검사

Windows x64 MSVC 도구, Rust 1.97.1과 .NET 8 SDK가 필요하다. 이번 PC에서는 .NET SDK 8.0.428을 별도 작업 폴더에 두었다. [런처](../../tools/rnkit-studio/src/windows_launch.rs)는 [RNKit 호스트](../../tools/rnkit-studio/hosts/windows)와 기존 WinUI 3 앱 템플릿을 조합한다. Rust 라이브러리와 .NET·Windows App SDK 런타임을 포함한 실행 폴더를 만들며 일반 게임은 이 호스트에 의존하지 않는다.

```powershell
cargo run --locked --profile play -p rnkit-studio -- --build-host
cargo run --locked --profile play -p rnkit-studio -- --project ..\workshop
```

첫 명령은 표시할 창이 없어도 실행할 수 있다. 생성된 `rnkit-studio-winui\output\RNKit.Studio.exe`는 같은 폴더의 DLL과 리소스가 필요하다. 두 번째 명령은 로그인한 데스크톱에서 실행한다. 일반 사용 시 [프로젝트 CLI](studio.ko.md)를 통해 같은 경로로 진입한다.

### 창을 열지 않고 검사하기

```powershell
cargo run --locked -p rnkit-studio --no-default-features -- --project ..\workshop --check
$env:WGPU_BACKEND = 'dx12'
cargo test --locked -p rnkit-studio --lib editor_commands_reach_the_gpu -- --ignored --nocapture --test-threads=1
```

첫 명령은 사용자의 씬을 읽고 내장 규칙을 실행한다. 두 번째 명령은 임시 프로젝트에 [실제 편집기 뷰포트](../../tools/rnkit-studio/src/viewport.rs)를 마운트하고 `GameHandle`로 명령을 보낸다. 도형 추가, Undo·Redo, 한글 이름과 색 변경 후 즉시 저장, Play·Pause·Step·Stop을 실행한다. 400×300픽셀, 1.5배율에서 2D → 3D → 2D로 바꿀 때 화면 중앙의 도형과 바깥 경계를 세 위치에서 두 번 연속 확인했다. Mac Metal과 Windows DX12 모두 2D의 중앙색은 `[226, 45, 21]`, 3D의 중앙색은 `[232, 87, 68]`이었다. 저장 파일에는 객체 1개, 다시 연결한 편집기에는 저장하지 않은 복제본까지 2개가 있었다. 이전 뷰의 저장 요청은 거절됐다. [검사 코드](../../tools/rnkit-studio/src/viewport/gpu_test.rs)에서 전체 순서를 확인할 수 있다.

### 네이티브 창까지 검사하기

로그인한 데스크톱에서 아래 명령을 실행한다. 별도 임시 프로젝트로 [WinUI 버튼과 패널](../../tools/rnkit-studio/hosts/windows/WindowCheck.cs)을 확인하고 창을 닫는다. 일반 Studio 실행 파일에는 이 버튼 호출 코드가 포함되지 않는다.

```powershell
cargo run --locked --profile play -p rnkit-studio --example rnkit-studio-check
```

빌드 세션과 로그인 세션이 다르면 위 명령 끝에 `-- --build-host`를 붙여 검사 앱을 미리 만든다. 로그인한 계정에서 `$env:CARGO_TARGET_DIR`에 해당하는 폴더 아래 `play\examples\rnkit-studio-check.exe --prebuilt`를 실행한다. 기본 빌드 폴더는 저장소의 `target`이다.

SSH 세션 0에서는 .NET 시작 기록에 `Interactive=False`가 남았다. 처음에는 XAML 앱의 생성자에 도달하기 전 `0xc000027b`로 종료됐다. 현재는 시작 시 대화형 데스크톱을 먼저 확인한다. 이 환경에서 재실행한 결과 XAML 초기화와 프로젝트 접근 전에 종료하고 런처가 `--check`와 `--build-host` 사용법을 안내했다. [Microsoft의 세션 0 관련 설명](https://learn.microsoft.com/en-us/windows/win32/direct3d11/direct3d-11-1-features#use-direct3d-in-session-0-processes)을 참고한다.

로그인한 Windows에서 [합성 배율](runtime.ko.md#Windows의-최종-합성-배율)을 별도로 검증했다. 400×300 버퍼를 유지하면서 1.0·1.25·1.5를 적용한 후 601×421에서 2.0·1.0을 적용했다. DXGI가 반환한 행렬을 각 단계에서 확인했다. 모니터 사이로 실제 창을 옮기는 검사는 남아 있다.

```powershell
cargo test --locked -p rnkit-game-windows --lib composition_matrix_survives -- --ignored --nocapture --test-threads=1
```

### 로그인한 데스크톱에서 확인한 편집 흐름

첫 번째 실행은 3D 뷰를 만들 때 렌더 인스턴스를 찾지 못했다. [Windows 표면](../../platforms/windows/rnkit-game-windows/src/surface.rs)이 Bevy의 렌더 월드에서 인스턴스와 어댑터를 얻도록 고쳤다. 준비되지 않은 경우 마운트 오류를 반환한다. 두 번째 실행 중에는 XAML이 `SwapChainPanel.Background`를 거부했다. [포인터 연결](../../platforms/windows/rnkit-windows/src/pointer.rs)에서 이 컨트롤의 배경을 바꾸지 않도록 했다.

이후 WinUI 3 창의 패널이 902×592, 표시 배율 1.0인 상태에서 기본 17단계와 [프로젝트 컴포넌트](content.ko.md) 포함 32단계를 각각 실행했다. 현재 창의 버튼을 WinUI 자동화 피어로 누르고 상태 표시가 바뀐 뒤에만 다음 단계로 진행한다. 두 노드를 저장하고 창을 닫은 뒤 파일을 다시 열었다. 컴포넌트 편집 결과, 노드·에셋 참조와 노출하지 않은 필드가 유지됐다. 일반 실행 파일에는 검사용 입력을 넣지 않는다.

```powershell
cargo run --locked --profile play -p rnkit-studio --example rnkit-studio-check -- --components
cargo run --locked --profile play -p rnkit-studio --example rnkit-studio-check -- --review-scene .\scenes\main.scene --camera --report .\camera-run.txt
```

두 번째 검사는 외부 의존성이 없는 3D 씬을 임시 프로젝트로 복사한다. 결과 경로는 매번 새로 지정한다. [검사 전용 코드](../../tools/rnkit-studio/src/ui/input/camera_check.rs)에서 카메라 명령을 보내고 버튼으로 2D와 3D를 오간 뒤 저장 파일의 바이트까지 대조한다. 사람이 직접 누르는 포인터 이벤트 경로와 카메라 명령 경로를 구별한다.

### 계층 스크롤과 카메라

[2026-12-31 실측](results/studio-windows.json)은 GTX 1660 SUPER, 165Hz, Windows 11 Pro에서 317노드로 실행했다. 로그인한 데스크톱의 임시 프로젝트를 사용했다.

| 작업 | 일반 창 | 최대화한 창 |
|---|---|---|
| 장면 표시 영역 → 패널 접음 → 복원 | 902×592 → 1420×721 → 902×592 | 1402×737 → 1920×866 → 1402×737 |
| 계층 전체 길이 중 보이는 길이 | 8242 중 425 | 8242 중 570 |
| 스크롤 위치 | 0 → 7817 → 0 | 0 → 7672 → 0 |

폭이 정해지고 높이를 채우는 조건부 패널이 세로 스택으로 만들어지면 목록이 전체 길이만큼 확장됐다. [RNKit 런타임](../../crates/rnkit-runtime/src/lib.rs)이 양축에 길이를 할당한 영역을 뷰포트로 만들고 [WinUI 어댑터](../../platforms/windows/rnkit-windows/src/views.rs)가 바뀐 폭을 기존 컨트롤에 전달한다. Studio의 전용 우회 레이어는 제거했다. 일반 RNKit의 [회귀 테스트](../../crates/rust-native-kit/tests/regions.rs)로도 검증했다.

[WinUI 검사](../../tools/rnkit-studio/hosts/windows/WindowCheck.cs)는 ScrollViewer.ChangeView로 맨 끝과 처음을 확인한다. 버튼 중앙에서 [VisualTreeHelper로 대상을 확인](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.media.visualtreehelper.findelementsinhostcoordinates?view=windows-app-sdk-1.8)하고 자동화 피어로 명령을 실행한다. 317번·1번 항목 선택, 표시·생성·Undo, 재생 중 2번 선택과 정지 후 1번 복원, 패널 전환, 검색, 자식 추가, 복제·삭제를 확인했다. 원본 바이트가 일치했다. 물리 휠·마우스 동작과 장시간 입력 지연은 별도 검증 항목이다.

```powershell
cargo run --locked --profile play -p rnkit-studio --example rnkit-studio-check -- --review-scene .\scenes\main.scene --sidebar --report .\sidebar.txt
cargo run --locked --profile play -p rnkit-studio --example rnkit-studio-check -- --review-scene .\scenes\main.scene --sidebar --maximize --report .\sidebar-max.txt
cargo run --locked --profile play -p rnkit-studio --example rnkit-studio-check -- --review-scene .\scenes\main.scene --camera --probe-mode indirect --report .\camera-indirect.txt
cargo run --locked --profile play -p rnkit-studio --example rnkit-studio-check -- --review-scene .\scenes\main.scene --camera --drag-switch --maximize --report .\camera-drag.txt
```

왼쪽 패널 검사는 여러 화면에 걸치는 독립적인 장면에서 첫 항목이 선택 가능하고 참조 파일이 필요하지 않은 경우에 사용한다. 카메라 검사의 `--switch-pairs 50`은 100회 전환한다. 16번 검사에서 전환 12회와 100회 시점의 전용 메모리는 965,677,056과 965,033,984바이트였고 핸들은 1,389와 1,390개였다. 이 구간에서 지속 증가를 보지 못했다. 창 재개방과 장치 교체는 별도의 수명 검사다.

Windows Studio의 제한된 장면에 직접 그리기와 단일 스레드 스케줄을 적용했다. 일반 게임의 기본값은 유지했다. Metal과 DX12에서 65·317개 노드에 대해 회전·확대·모드 전환을 포함한 400×300 출력 다섯 장씩을 비교했을 때 직접·간접 방식이 같은 픽셀을 냈다. 같은 902×592에서 [표시 이력 수집](runtime.ko.md#Windows의-표시-통계)을 켠 22번·21번 실행의 카메라 움직임은 초당 47.20회와 102.68회, 새 표시 번호 관측은 47.17회와 95.01회였다. 후자에서는 19개 번호를 관측하지 못했다. 모니터의 실제 FPS와 같다고 해석할 수 없다.

30번 검사에서 회전 중 27번째 합성 포인터 입력까지 진행해 첫 2D 전환을 확인했고, 2D·3D 전환 총 12회를 마쳤다. 앞선 23·28·29번은 검사 입력 순서 문제로 첫 전환 전에 시간 초과됐다. 사용자 창에서 한 번 보고된 종료 기록은 `ucrtbase.dll`에 `0xc0000409`와 상세 코드 7이 남았다. 호출 스택이 없어 같은 원인으로 단정할 수 없다.

### 로그인한 데스크톱에서 이어서 볼 항목

- 실제 WinUI 창을 두 배율의 모니터 사이로 옮긴다. 클릭 위치와 기즈모, 가로·세로 변경 뒤 UI가 일치하는지 확인한다.
- 창을 최소화·복원하고 패널을 숨겼다가 표시한다. 기존 입력이 취소되고 숨김 중 시간과 믹서 진행이 정지하는지 확인한다. 게임에서 직접 정지한 상태도 검사한다.
- 닫기와 재열기를 반복해 창 이벤트, 스왑체인과 오디오 장치의 수명을 기록한다. 운영체제의 실제 표시 시각과 긴 프레임을 따로 측정한다.
- 유선·무선 출력 변경과 발음 지연, 청감은 무음 스트림 재시작과 분리한다.
