# 닫은 게임이 계속 살아 있는지 확인하기

일반 앱에서는 [반복 실행 검사](../README.ko.md#앱-안에서-실행하기)로 시작한다. 두 번째 게임이 사라진 뒤 첫 게임이 계속 동작하는지, 그래픽 장치의 대기 시간이 끝난 뒤 무엇이 남는지 확인한다. 두 번째 게임을 한 번만 닫고 같은 시간 동안 첫 게임을 실행하는 대조군도 함께 측정할 수 있다.

여기서는 게임이 하나도 남지 않는 경우를 검사한다. 앱을 종료하면 운영체제가 함께 정리해 버리므로 **같은 프로세스에서 게임뷰만** 반복해서 만들고 닫는다. 계측은 메모리 사용량이나 실행 속도에 영향을 줄 수 있다. 성능 비교에는 일반 빌드를 쓴다.

## macOS

저장소 최상위에서 `cargo build --locked -p rnkit` 후 `target/debug/rnkit game lifetime --cycles 500`을 실행하면 아래 기록과 검사를 한 번에 진행한다. 기본값은 100회다. 10회까지 예열하며 11~2,000회를 지정할 수 있다. 검사에는 Python 3가 필요하다. 필요하면 `PYTHON` 환경 변수에 실행 파일 경로를 지정한다.

Mac은 [수명 검사 예제](../apple/examples/lifetime.rs)에 계측을 넣어 두었다. 패치를 적용하지 않고 저장소 최상위에서 실행한다. 결과 파일 덮어쓰기를 막기 위해 실행할 때마다 새 디렉터리를 만든다.

```sh
cd game
mkdir -p target
report=$(mktemp -d target/lifetime.XXXXXXXX)/lifetimes.tsv
cargo run --locked --profile play -p rnkit-game-apple --example lifetime -- "$report" 500
python3 -B verify_lifetimes.py --macos "$report" --cycles 500 --max-extra-allocations 0
```

같은 창에서 2D와 3D를 번갈아 연다. 처음 두 번은 각각 660프레임 이상 진행한다. 첫 60프레임을 예열한 뒤의 경과 시간(`active_us`), 게임에 전달한 시간(`game_us`), 실제 진행한 틱(`active_ticks`)을 기록한다. 이후에는 8프레임 이상 그린다. 창이 다른 창에 가려지거나 최소화되면 macOS에서 화면 갱신을 늦추거나 멈출 수 있으므로 검사가 끝날 때까지 창을 보이게 둔다. 닫을 때마다 타이머 콜백 10회, 마지막에는 120회를 기다린다. 앱이 스스로 종료할 때까지 창을 열어 둔다. 매번 지금까지 생성한 모든 게임뷰와 레이어를 약한 참조로 검사한다. 검사에 필요한 약한 참조의 저장 공간은 첫 게임을 열기 전에 할당한다. 각 회차의 실행 여부, 두 월드, GPU 핸들, 뷰와 레이어 수, Rust의 살아 있는 할당량을 기록한다. `--max-extra-allocations 0`은 10번째와 마지막 기록의 차이에 적용된다. 환경이 다르면 먼저 이 옵션을 빼고 추이를 확인한다.

자동 재생에 쓰는 [화면 갱신 콜백](../apple/src/display.rs)과 검사 진행용 타이머의 역할은 다르다. 게임뷰를 닫은 후에는 검사 타이머만 살아 있어야 한다. `observers`는 자동 재생 콜백이 잡아 둔 관찰자의 개수다. 시뮬레이션은 초당 60틱으로 제한한다. 직전 프레임의 잔여 시간이 있으므로 측정 구간 양끝에서 한 틱의 차이를 허용한다. 긴 정지 뒤에는 몰아서 진행할 틱 수도 제한한다.

## 이미 있는 기록 검사하기

세 플랫폼의 기록은 다른 운영체제에서도 확인할 수 있다. 저장소 최상위에서 아래와 같이 파일 경로와 **실제로 요청한 반복 횟수**를 전달한다. 검사할 앱을 설치하거나 창을 열지 않는다. 파일 경로는 아래 계측 절차로 만든 출력에 맞춘다.

```sh
target/debug/rnkit game lifetime --macos path/to/lifetimes.tsv --cycles 500
target/debug/rnkit game lifetime --ios path/to/lifetime.json --cycles 500
target/debug/rnkit game lifetime --android path/to/view-qa.tsv --cycles 100
target/debug/rnkit game lifetime --android path/to/view-qa.tsv --cycles 100 --after-gc --require-collected
target/debug/rnkit game lifetime --ios path/to/lifetime.json --cycles 500 --max-extra-bytes 0 --html ios-check.html
```

회차를 기록에서 추정하지 않으므로 중단된 검사도 잡아낼 수 있다. `--max-extra-allocations`와 `--max-extra-bytes`로 10회차 대비 마지막 회차에 허용할 증가량을 지정할 수 있다. 저장된 결과가 있으면 빌드나 기기 없이 [Python 검사기](../verify_lifetimes.py)를 직접 실행해도 된다.

## 그래프 읽기

CLI로 새로 측정하면 기록 옆에 `lifetime.html`이 생긴다. 예전 기록은 `--html 새파일.html`을 추가할 때만 그래프를 만든다. 기존 파일을 덮어쓰지 않는다. 완성된 기록이 증가량 기준이나 iOS의 해제 시간 기준을 넘으면 명령은 실패하고, 보고서에서도 실패 이유를 볼 수 있다. 불완전한 기록에서는 그래프가 만들어지지 않을 수 있다.

- 브라우저에서 파일을 열고 그래프 위의 항목을 고른다. **Rust 할당량**과 **Rust 할당 수**는 10회차를 0으로 맞춘다. 표에서 실제 값과 차이를 함께 볼 수 있다. 초기화 구간까지 보려면 **1~9회 포함**을 선택한다.
- **마지막 변화**를 누르면 10회 이후 Rust 할당 수나 바이트가 마지막으로 달라진 표본으로 이동한다. 10회와 25회 사이가 비어 있다면 이 두 표본 사이에서 변했다는 것까지만 알 수 있다.
- iOS의 **실패 회차**는 오류에 적힌 회차로 이동한다. 닫은 순간의 핸들 수와 10번째 화면 갱신 후의 수를 대조한다. 시간 초과가 발생해도 나중에 해제됐는지 확인할 수 있다.
- Android는 관측 시점을 같은 간격으로 표시한다. 원본 `android/view-qa.tsv`와 상위 폴더의 `view-qa.tsv`가 일치하고 같은 회차의 `android/checkpoints.json`이 있으면 네이티브 힙과 프로세스 전체 PSS도 선택할 수 있다. **텍스처 반환**과 **Java 객체 수거** 여부는 각각 확인한다.

## 모바일에서 직접 기록하기

저장소 루트에서 `cargo build --locked -p rnkit`으로 CLI를 만든다. Git과 Python 3.9 이상이 필요하다. [기록 도구](mobile.py)는 `game/target` 아래 임시 사본에만 계측 패치를 적용한다. 일반 앱 `dev.rnkit.gamehost`와 진단 앱 `dev.rnkit.gameqa`는 각각 설치된다. 명령은 진단 앱을 설치하거나 갱신하고 검사 후 종료한다. 매 실행마다 새로 만든 `game/target/lifetime-*` 폴더에 기록을 남긴다. 처음에는 12회로 시작해도 된다.

### Android

Android SDK와 NDK, Gradle, JDK, Rust Android 대상, `adb`를 준비한다. 전용 ARM64 에뮬레이터를 켠 뒤 잠금을 풀고 가로 화면에서 실행한다. 아래 일련번호는 `adb devices`에서 확인한 값으로 바꾼다.

```sh
target/debug/rnkit game lifetime --emulator emulator-5554 --cycles 100 --after-gc --require-collected --max-extra-allocations 0
```

[Android 패치](android.patch)는 첫 게임을 제거하고 3D를 여닫는 버튼을 만든다. 검사 중에는 에뮬레이터의 화면과 입력을 사용한다. 매번 녹색 지형과 닫힌 뒤 빈 패널을 확인한다. 100회 검사에서는 1·10·25·50·75·100회에 장치 재사용 시간까지 기다린다. 진단 앱은 그 시점에 약한 참조를 확인하고 GC를 요청한 뒤 한 번 더 관찰한다. 일반 앱에서는 GC를 요청하지 않는다.

첫 게임을 열기 전의 `android/before-open.json`과 닫고 난 뒤의 `android/checkpoints.json`을 비교한다. 첫 실행으로 한 번만 늘어난 양과 이후 반복에 따른 증가량을 나눠 본다. 진단용 Java 약한 참조 목록은 뷰와 텍스처용으로 각각 2,000칸을 미리 확보한다. `java` 행의 `view_slots`, `texture_slots`, `slot_bytes`로 측정 도구의 저장 공간도 확인할 수 있다.

100회를 넘기면 이후 100번마다, 그리고 마지막에 메모리를 다시 측정한다. 매회 반복되는 닫기 이벤트와 대기 후의 표본을 구분한다.

결과 폴더에 `view-qa.tsv`가 남는다. 그 아래 `android`에는 회차별 색 비율, 프로세스 통계, 이미지와 중간 기록도 있다. `--after-gc`로 GC 요청 후의 Rust 할당을 비교한다. `--require-collected`를 함께 쓰면 요청 후 최소 350ms를 기다린 각 표본에서 자바 뷰와 텍스처 객체가 모두 사라져야 통과한다. 기본 검사도 미반환 텍스처를 검출한다. 추가 조건만 실패했다면 수거 지연일 수 있다. 같은 환경에서 다시 측정하고 어떤 참조가 객체를 잡고 있는지 확인한다.

UI 스레드에 속한 리스너는 Android 수거 스레드가 UI 스레드에 정리를 요청한다. 유휴 상태의 처리 경로는 저장소 루트에서 `cargo test --locked -p rnkit-thread-bound`로 검사할 수 있다.

### iOS 시뮬레이터

Mac에 Xcode와 Rust의 `aarch64-apple-ios-sim` 대상을 설치한다. iOS 시뮬레이터 한 대를 켠 뒤 다음 명령을 실행한다. 여러 대가 켜져 있다면 `xcrun simctl list devices booted`에서 확인한 UDID를 `booted` 대신 지정한다.

```sh
target/debug/rnkit game lifetime --simulator booted --cycles 500 --max-extra-allocations 0
target/debug/rnkit game lifetime --simulator booted --cycles 100 --early-close
target/debug/rnkit game lifetime --simulator booted --cycles 100 --auto-clock
```

[iOS 패치](ios.patch)는 2D와 3D를 번갈아 연다. 처음 두 번은 60프레임, 이후에는 18프레임 이상 진행한다. `--early-close`는 매번 5프레임부터 닫기를 시도해 파이프라인을 준비하는 도중의 종료를 검사한다. 진단 앱이 Documents에 새로 기록한 `lifetime.json`을 Mac의 결과 폴더로 가져와 검사한다. 진행 중 멈추면 마지막으로 읽은 표본까지 확인할 수 있다.

기본 모드에서는 Swift가 `FrameDriver`로 게임을 진행한다. `--auto-clock`을 켜면 RNKit의 `game_view`가 스스로 화면을 갱신한다. Swift는 별도 디스플레이 콜백으로 진행 상황만 관찰한다. 하나의 게임에서 두 경로를 동시에 사용하지 않는다. `--early-close`와 함께 사용할 수 있다.

자동 모드에서는 게임이 열려 있을 때 관찰자가 하나 있어야 한다. 호스트를 닫은 직후(`during_close`), 종료 함수가 반환된 시점(`at_return`), 다음 화면 갱신(`after_one`), 유휴 시점(`after_idle`)에 남은 관찰자 수와 닫은 뒤 늘어난 틱(`extra_ticks`)이 모두 0이어야 한다. 한 프레임 뒤에 사라졌더라도 종료 시점에 남은 관찰자는 실패로 기록한다.

닫는 순간의 wgpu 핸들 수(`wgpu_at_close`)와 생성 중인 파이프라인 수(`creating_pipelines`)를 기록한다. 첫 번째로 핸들 수가 0이 된 디스플레이 콜백 번호와 경과 시간은 `gpu_release_frame`과 `gpu_release_us`에 남긴다. 기본 검사는 **10번째 콜백까지** 핸들이 모두 사라져야 통과한다. `--require-immediate`를 더하면 닫는 순간부터 0개여야 한다. 10번째 콜백에 남은 경우에도 최장 120번째 콜백까지 추적해 늦게 해제됐는지 보여 준다. 이후에 해제돼도 10번째의 실패 판정은 유지한다. 마지막 회차에는 360번째 콜백에도 다시 확인한다. 콜백 간격은 부하와 화면 주사율에 따라 달라진다.

## 결과 해석

- Apple에서는 게임뷰의 기본 레이어가 `CAMetalLayer`인지 매번 확인한다. Mac은 게임뷰에서 직접 검사하며, iOS는 RNKit 루트 아래의 뷰와 레이어 트리를 각각 훑어 게임마다 Metal 레이어가 하나이고 그 레이어를 뷰가 직접 소유하는지 검사한다. 일반 뷰에 Metal 하위 레이어가 자동으로 붙는 방식으로 되돌아가면 화면이 보여도 이 검사는 실패한다.
- Rust의 전역 할당기로는 UIKit, AppKit, Core Animation 내부의 할당을 전부 볼 수 없다. 뷰의 약한 참조가 사라져도 작은 할당이 반복마다 늘 수 있다. [실측 기록](../VALIDATION.ko.md)에는 앱 프로세스 점유량과 별도 실험에서 측정한 할당 크기별 변화도 있다. 이 실험에서만 시스템에 메모리 반환을 요청했다. 실제 게임은 닫힐 때마다 프로세스 전체의 메모리를 강제로 반환하지 않는다.
- 닫기 전 실제 장면과 렌더링 자원이 있어야 한다. 닫고 나서는 게임 월드와 렌더 월드, 텍스처, 버퍼 등 해당 게임의 소유 자원이 사라져야 한다.
- Android의 장치·큐·어댑터는 최대 5초 동안 재사용한다. 대기 작업 스레드는 UI 스레드마다 최대 2개다. 사용자 소유 핸들이 0개여도 그래픽 드라이버와 시스템 할당기의 메모리는 별개다.
- Rust 할당 개수와 바이트는 10회차를 기준으로 마지막 관측치와 비교한다. 기본값은 증감 출력이다. 회귀 기준을 정해 둔 환경에서는 `--max-extra-allocations 0 --max-extra-bytes 0`처럼 허용량을 지정한다. 양수인 차이가 한 번 생긴 것인지 매회 쌓인 것인지도 중간 기록에서 확인한다.
- [검사 도구](../verify_lifetimes.py)의 회귀 테스트는 게임 디렉터리에서 `python3 -B -m unittest discover -v -s tests -p test_lifetimes.py`로 실행한다. [실측 보고서](../VALIDATION.ko.md)에는 일반 앱과 계측 앱의 결과가 나뉘어 있다.
