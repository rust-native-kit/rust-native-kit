# RNKit Game으로 처음 만드는 게임

[패키지 선정과 현재 구조](ARCHITECTURE.ko.md) · [플랫폼별 실행 결과와 한계](VALIDATION.ko.md)

Sunward에는 2D 액션 게임 **Solar Harbor**와 3D 추격 게임 **Mint Grove**가 들어 있다. 두 게임 모두 모든 조각을 모으면 클리어한다. 먼저 기본 맵을 플레이해 보고, 편집기에서 직접 발판과 적을 옮긴 뒤 다시 플레이할 수 있다.

## 바로 해 보기

macOS에서는 `Sunward.app`, Windows에서는 압축을 푼 뒤 `Sunward.exe`를 연다. **EDIT**를 누르면 바로 맵을 편집할 수 있다. 예제 원본을 보려면 **F5**를 누른다. 원본 맵을 완료하는 실제 이동과 점프 입력을 재생한다.

소스에서 실행할 때는 저장소 최상위 폴더에서 다음 명령을 사용한다. Rust는 rustup으로 관리하며 게임 폴더는 1.97.1을 사용한다. 첫 빌드에서는 렌더러까지 컴파일한다.

```sh
cargo build --locked -p rnkit
target/debug/rnkit game studio
```

이 워크스페이스와 `rnkit game init`로 만든 프로젝트는 [셰이더와 Vulkan 자원의 수명 패치](vendor/README.md)를 사용한다. 기존 앱에서 `rnkit-game`을 경로 의존성으로만 추가하면 Cargo가 하위 패키지의 패치 설정을 무시한다. 그런 경우 **앱 워크스페이스 최상위** `Cargo.toml`에 아래 설정을 추가하고 실제 SDK 경로로 맞춘다. 3D만 쓰는 경우 `bevy_sprite_render`를 생략한다. 게임을 Android에 내보내지 않는다면 `wgpu-hal` 패치는 생략해도 된다. `cargo tree -i 패키지명`에서 각 폴더가 표시되는지 확인한다.

```toml
[patch.crates-io]
bevy_shader = { path = "../rust-native-kit/game/vendor/bevy_shader" }
bevy_sprite_render = { path = "../rust-native-kit/game/vendor/bevy_sprite_render" }
wgpu-hal = { path = "../rust-native-kit/game/vendor/wgpu-hal" }
```

### 첫 번째 맵 만들기

1. **3D >** 로 Mint Grove를 열고 **EDIT**를 누른다.
2. **Shard**를 선택하고 빈 칸을 누른다. 조각을 하나 더 배치할 수 있다.
3. **TUNE**에서 **Hearts**를 4로 올린다. 이동 속도, 적 속도, 대시 강도도 같은 방식으로 조절한다.
4. **Save**로 저장한 뒤 상단 **PLAY**를 누르거나 F2를 누른다. 점수판에 조각 8개와 체력 4가 표시된다.
5. **EDIT**에 다시 들어가 **Z Undo**와 **Y Redo**로 변경 사항을 되돌리거나 다시 적용한다. 맵마다 최근 변경 64개를 관리한다.

브러시를 선택하고 마우스나 손가락을 끌면 여러 칸을 연속으로 칠할 수 있다. 한 번의 Undo로 한 획 전체를 되돌린다. 시작점은 탭으로만 옮긴다. 새 시작점을 놓으면 이전 시작점은 비워진다. 마지막 조각이나 유일한 시작점을 지우는 편집은 거부된다. 기본 검증은 지형의 클리어 가능성까지 보장하지 않는다. 저장은 현재 맵에만 적용되므로 두 맵을 바꿨다면 각각 저장한다.

| 동작 | 키보드와 마우스 | 터치 |
| --- | --- | --- |
| 이동 | WASD 또는 방향키 | 화면 왼쪽을 누른 채 드래그 |
| 2D 점프 및 공중 점프, 3D 대시 | Space 또는 Enter | 화면 오른쪽 위쪽 플레이 영역 탭 |
| 2D 대시, 3D 근접 공격 | J, 왼쪽 Shift 또는 우클릭 | 화면 오른쪽 아래 탭 |
| 차원 전환 | Tab | 2D 또는 3D 버튼 |
| 재시작 및 일시정지 | R 및 P | RESET 및 II |
| 플레이와 편집 전환 | F2 | EDIT 또는 PLAY |
| 맵 편집 | 방향키로 이동한 뒤 숫자 0~6 | 브러시를 선택한 뒤 칸 탭 |
| 선택한 칸을 두 배 확대하거나 복원 | X | 2x 및 Fit |
| 속성 조정 | I, 위아래로 항목 선택, 좌우로 값 조절 | TUNE과 + 또는 − |
| 저장 및 다시 읽기 | S 및 L | Save 및 LOAD |
| 프레임 정보 켜기·끄기 | F3 | 플레이 중 점수 영역 누르기 |
| 원본 리플레이 | F5 | 데스크톱 단축키 |

## 게임뷰 크기 정하기

화면 전체는 `.fill()`, 네이티브 툴바 아래 남는 공간은 세로 스택에서 `.fill_width().grow(1)`, 고정 미리보기는 `.dimensions(320, 180)`으로 배치한다. 이 값은 호스트의 논리 단위다. 예를 들어 배율이 3인 화면에서 320×180은 960×540개의 픽셀이 된다. RNKit이 실제로 할당한 뷰 크기를 카메라와 입력이 같이 사용한다.

[GameViewport](src/viewport.rs)는 게임에 주어진 사각형과 기준 크기를 받아 화면 좌표와 게임 좌표를 변환한다. `Contain`은 전체 영역이 보이게 맞추고 빈 여백의 클릭을 무시한다. `Cover`는 화면을 다 채우고 넘치는 부분을 자른다. `PixelPerfect`는 물리 픽셀 기준 정수 배율을 사용하고 너무 작은 화면에서는 전체가 들어오게 축소한다.

두 샘플은 15×9칸 맵을 사용한다. HUD와 여백을 제외한 영역에 960×456 게임 좌표를 비율에 맞게 표시한다. 같은 스테이지가 보이도록 두 카메라의 배율을 맞춘다. 창을 줄여도 세션과 게임 규칙은 유지된다. 터치 버튼은 논리 단위로 배치한다. 너비가 좁으면 브러시가 두 줄이 되고, 가로로 긴 미리보기에서는 양옆에 표시된다. 이 구성에는 Taffy 의존성이 없다.

편집 중 브러시를 한 번 더 누르면 선택이 해제된다. 빈손으로 칸을 고르고 **2x**를 누르면 그 칸 근처를 확대한다. **Fit**을 눌러 전체 맵으로 돌아온다. [Android 예제](android/demo/src/lib.rs)의 **Two views**로 두 번째 게임을 열 수 있다. 두 뷰는 세션과 저장 폴더가 각각 따로 있다.

Android에서는 각 뷰가 전용 스레드에서 그려진다. 뷰를 닫을 때 월드와 표면을 정리한 뒤 UI 스레드마다 최대 두 개의 유휴 렌더 스레드를 남긴다. 같은 렌더 스레드에 다음 뷰가 5초 안에 들어오면 GPU 장치를 다시 쓴다. 서로 다른 활성 뷰 사이에 게임 상태나 렌더링 장치를 공유하지 않는다.

마지막 게임을 닫은 뒤 앱 전체 메모리가 처음 수준으로 즉시 돌아오지 않을 수 있다. `GameViewHandle`은 사라진 패널의 약한 참조를 비운다. Android가 자바 콜백을 수거할 때 [해제 대기열](../crates/rnkit-thread-bound/src/lib.rs)에 작업이 생기면 [UI 스레드](../platforms/android/rnkit-android/src/motion.rs)가 처리한다. 새 화면을 열거나 직접 GC를 호출할 필요가 없다. [반복 검사](diagnostics/README.ko.md)로 게임 월드, GPU 자원, 자바 객체와 Rust 할당을 따로 확인할 수 있다.

**닫은 뒤 무엇이 남는지 확인하려면** 같은 장면을 다시 열고 닫은 다음 매번 같은 시간만큼 기다린 상태를 비교한다. Android는 뷰가 사라진 뒤에도 `SurfaceTexture` 파괴 콜백이 올 수 있다. [어댑터](android/src/surface.rs)는 이때 게임을 붙잡지 않고 마지막 GPU 작업과 표면 분리를 마치면 텍스처를 반환한다. 장치 캐시가 만료된 뒤에도 프로세스 메모리는 바로 줄지 않을 수 있다. [반복 검사 결과](VALIDATION.ko.md)와 [검사 도구](verify_lifetimes.py)에서 닫힌 월드, 네이티브 뷰, GPU 핸들과 Rust 할당량을 구분해 볼 수 있다.

일반 앱과 같은 조건에서 반복하려면 [앱 안에서 실행하기](#앱-안에서-실행하기)를 참고한다. 모든 게임뷰를 없앤 뒤 실제 생존 객체를 추적하려면 [단일 뷰 진단 절차](diagnostics/README.ko.md)를 사용한다.

### 한 창에서 게임뷰를 반복해서 열고 닫기

Mac에서 CLI를 빌드하고 저장소 루트에서 실행한다. Python 3가 필요하다. 같은 창에서 2D와 3D를 번갈아 실행하고 검사가 끝나면 자동으로 창을 닫는다. 각 실행은 `game/target/lifetime-*/lifetimes.tsv`에 따로 기록된다.

```sh
target/debug/rnkit game lifetime --cycles 100
# 구동 중인 iOS 시뮬레이터 또는 전용 Android ARM64 에뮬레이터에서 검사
target/debug/rnkit game lifetime --simulator booted --cycles 100
target/debug/rnkit game lifetime --emulator emulator-5554 --cycles 100 --after-gc --require-collected
```

게임이 실제로 그려졌는지, 닫힌 월드와 GPU 자원, 뷰와 레이어가 사라졌는지 매회 검사한다. 10회차와 마지막 회차의 Rust 할당량 차이도 출력한다. 예를 들어 `--max-extra-allocations 0`을 붙이면 할당 개수가 증가했을 때 실패로 처리한다. [모바일 진단 앱 준비와 기록 읽기](diagnostics/README.ko.md#모바일에서-직접-기록하기)도 있다.

## 내 프로젝트로 분리하기

프로젝트마다 고유한 라이브러리 이름을 만들고 Cargo 빌드 결과를 해당 프로젝트의 `target`에 둔다. 첫 빌드에서 렌더러를 컴파일한 뒤 같은 프로젝트 안에서 캐시를 재사용한다. `CARGO_TARGET_DIR`이나 `CARGO_BUILD_BUILD_DIR`을 따로 지정한다면 프로젝트마다 다른 폴더를 쓴다.

```sh
target/debug/rnkit game init my-world --with-studio --dimension 3d
target/debug/rnkit game test --project my-world
target/debug/rnkit game studio --project my-world
target/debug/rnkit game demo --project my-world
```

영문자로 시작하고 영문자, 숫자, 하이픈, 밑줄로 구성된 새 폴더 이름을 쓴다. 기존 폴더는 덮어쓰지 않는다. Studio를 포함하면 두 게임의 코드와 맵, 패키징 스크립트가 모두 복사된다. `--dimension`은 첫 장면을 정한다. `--with-studio`를 빼면 선택한 차원의 작은 예제만 만든다. 새 프로젝트는 로컬 SDK를 경로로 참조하므로 저장소를 옮길 때는 새 프로젝트의 Cargo.toml과 rules/Cargo.toml도 확인한다.

| 바꾸고 싶은 부분 | Studio 프로젝트에서 볼 파일 |
| --- | --- |
| 배치와 맵별 설정 | `levels/harbor.json`, `levels/grove.json` |
| 이동, 충돌, 전투, 적의 추적 방식 | `rules/src/lib.rs` |
| 화면, 카메라, HUD, 터치 영역 | `src/view.rs`, `src/layout.rs` |
| 2D 캐릭터 | `art/player.png` |
| 3D 캐릭터와 첫 애니메이션 | `src/pip.gltf` 및 `src/view.rs`의 `load_player` |
| 편집기 브러시와 속성 | `src/editor.rs` 및 `rules/src/lib.rs`의 `PROPERTIES` |
| 효과음 | `src/sound.rs`와 `--sfx` 옵션 |
| 입력과 게임 실행 연결 | `src/lib.rs`, SDK의 `game/src/host.rs` |

Studio는 편집 중인 맵의 외부 변경을 약 0.4초 간격으로 확인한다. 편집 내용이 남아 있으면 자동 반영을 멈춘다. 이때 **LOAD**로 디스크 버전을 확인하고 **Undo**로 내 작업을 복구할 수 있다. 잘못된 파일은 원본 편집 도구에서 복구한 뒤 다시 불러온다. 게임을 종료하기 전에는 Save를 누른다.

### 2D 캐릭터 교체

`--with-studio` 프로젝트의 `art/player.png`를 바꾼다. 같은 크기의 6프레임이 가로 한 줄에 놓인 일반 PNG를 쓴다. 예제 파일은 42×9픽셀이고 한 프레임은 7×9픽셀이다. 파일은 최대 4MiB, 한 프레임은 최대 512×512픽셀이다. 움직이는 PNG는 지원하지 않는다.

`rnkit game studio`로 실행하면 편집 중에 약 0.4초 간격으로 변경을 확인한다. 디코딩이 끝난 뒤 새 이미지를 표시한다. 파일이 누락되거나 깨지면 기존 그림을 유지하고 오류를 표시한다. 빌드 시점에도 PNG를 검증하고 앱에 포함한다. 기본 예제의 원본은 `game/gallery/art/player.png`다.

### Tiled와 LDtk에서 맵 가져오기

```sh
target/debug/rnkit game import map.tmj my-world/levels/harbor.json --layer Gameplay --replace
target/debug/rnkit game import world.ldtk my-world/levels/grove.json --level Garden --layer Gameplay --replace
```

`--replace`는 기존 파일 교체를 명시한다. 맵의 숫자 속성도 교체되므로 필요한 값은 백업한다. 맵 파일은 최대 16MiB, 변환한 문서는 64KiB까지 읽는다. SDK의 격자는 가로와 세로가 각각 1~128칸이다. 기본 두 게임과 편집기는 **15×9**를 사용한다. Tiled는 단일 타일셋과 압축하지 않은 유한 직교 타일 레이어, LDtk는 파일에 포함된 IntGrid 레이어를 사용한다.

| 값 | 문자 | 2D / 3D |
| --- | --- | --- |
| 0 | `.` | 빈 곳 |
| 1 | `#` | 벽 |
| 2 | `*` | 조각 |
| 3 | `!` | 적 |
| 4 | `S` | 시작점 |
| 5 | `=` | 이동 발판 / 계단 |
| 6 | `/` | 스프링 / 경사로 |

Tiled의 첫 타일 ID가 1이 아니면 첫 타일부터 위 표의 1~6 순서로 배치한다.

## 패키징과 저장 위치

```sh
target/debug/rnkit game build --project my-world --target macos
target/debug/rnkit game build --project my-world --target windows
target/debug/rnkit game build --project my-world --target android
target/debug/rnkit game build --project my-world --target ios-sim
target/debug/rnkit game build --project my-world --target ios
```

현재 호스트와 맞는 항목을 선택한다. `--project`를 생략하면 SDK 예제인 Sunward를 패키징한다. 실행 가능한 개발 환경에서는 `--run`을 붙인다. Android는 ARM64 개발용 APK, iOS 시뮬레이터는 Apple Silicon용이다. iPhone과 iPad는 개발자 서명, 프로비저닝 프로파일, 설치 대상 기기가 필요하다. [플랫폼별 준비 사항과 환경 변수](README.md#package-a-local-build)를 참고한다.

패키징할 때 프로젝트의 저장된 맵을 검증하고 앱에 포함한다. 실행 시 사용자 저장본이 있으면 먼저 읽는다. 파일 이름은 `harbor.json`과 `grove.json`이다.

| 실행 환경 | 사용자 저장 폴더 |
| --- | --- |
| CLI 및 생성한 프로젝트 | 해당 게임의 `levels/` |
| macOS 앱 번들 | `~/Library/Application Support/<Cargo 패키지 이름>/levels/` |
| Windows 배포 폴더 | `%LOCALAPPDATA%\RNKit\<Cargo 패키지 이름>\levels` |
| Android | 앱 내부 데이터의 `files/levels/` |
| iOS | 앱 컨테이너의 `Documents/levels/` |

## 플레이 검증

효과음은 `target/debug/rnkit game demo --sfx`로 켠다. 오디오 출력이 있는 데스크톱에서 아래 검사를 따로 실행할 수 있다. 한 프로세스에서 앱을 세 번 열고 닫는다. 매번 기본 출력에 무음 샘플을 30번씩 재생한다. 재생할 때마다 이전 플레이어가 사라졌는지 확인하고, 게임을 내린 뒤에는 세 효과음의 강한 참조가 모두 사라졌는지 검사한다. 기본 테스트에서는 이 검사를 건너뛴다.

```sh
cd game
cargo test --locked --profile play -p rnkit-gallery --features sfx --lib sound::tests::one_shot_players_finish_and_handles_follow_their_game -- --exact --ignored
```

다음 명령은 저장소 최상위 폴더에서 실행한다.

- `target/debug/rnkit game test`는 렌더러를 빼고 시계, 맵, 충돌, 전투, 리플레이와 로컬 대전을 검사한다. `--full`을 붙이면 편집기, Rapier 2D·3D 등 모든 기능을 켜고 워크스페이스 테스트를 실행한다. 두 명령 모두 실제 기기에서 실행하는 그래픽 검사와 별도로 쓴다.
- `target/debug/rnkit game test --vendor`는 SDK에서 직접 수정한 세 패키지의 원래 단위 테스트를 실행한다. `--full --vendor`를 함께 쓰면 이 검사 후 게임 워크스페이스도 검사한다. 외부 패키지의 개발용 의존성은 [별도 워크스페이스](vendor/Cargo.toml)에서 관리한다. 현재 컴퓨터에서 지원하는 백엔드의 검사만 실행된다.
- `target/debug/rnkit game test --project my-world`로 내 프로젝트의 저장된 맵과 규칙을 검사한다. Studio 프로젝트는 설정값 범위를 확인하고, 3D에서는 시작점과 연결되지 않은 조각의 좌표도 알려준다. 두 맵에 각각 최대 600틱 분량의 입력을 보내 이동과 재시작을 확인한다. 통과해도 직접 제작한 맵의 모든 점프와 전투가 가능하다는 보장은 없다. Studio 없는 작은 예제는 해당 렌더러를 컴파일한 뒤 이동과 초기화 테스트를 실행한다.
- 프레임 측정은 `target/debug/rnkit game profile --rounds 5`로 실행한다. 각 게임에서 60프레임 워밍업 후 180프레임씩 다섯 번 측정한다. 두 게임의 화면, 회차별 `report.json`, 프레임 단위의 `frames.csv`, 전체 표본을 모은 `summary.json`은 `game/target/captures/`에 남는다. `--render-stats`를 붙이면 지원되는 렌더 패스의 진단값도 기록한다.
- 화면 주사율이 다른 기기에서 같은 구간을 비교하려면 `game profile --fixed-step`을 쓴다. 화면 한 프레임마다 게임을 정확히 한 틱씩 진행하고 실제 시간으로 화면 간격을 잰다. 이때 플레이 속도는 디스플레이에 따라 달라지므로 실제 플레이를 측정할 때는 옵션을 뺀다. 두 방식은 결과의 `timing`에서 구별할 수 있다.
- `game profile --project my-world --fixed-step`은 생성한 Studio 프로젝트의 코드와 맵에 같은 예제 입력을 보낸다. 기기에 남아 있는 저장본이 있으면 앱에 포함된 맵보다 먼저 읽는다. 회차별 `game_ticks`, `phase`, `score`, `player_position`으로 같은 지점을 비교한다.
- 모바일은 `target/debug/rnkit game profile --target android` 또는 `target/debug/rnkit game profile --target ios-sim`을 사용한다. `ANDROID_SERIAL`이나 `IOS_SIMULATOR`로 기기를 지정할 수 있다. 앱을 설치하고 재시작하므로 현재 편집 내용을 먼저 저장한다. 측정 중에는 앱을 화면에 띄워 둔다. 실행할 때마다 `game/target/captures/<플랫폼>/` 아래에 폴더를 만든다.
- 로컬 대전은 첫 터미널에서 `target/debug/rnkit game server`를 실행한 후 다른 두 터미널에서 각각 `target/debug/rnkit game demo --race --seat 1`, `target/debug/rnkit game demo --race --seat 2`를 실행한다. 동일 PC의 UDP 31972에서 동작하는 2인 테스트다.
- Windows용 Studio 패키지에서는 압축을 풀고 `check-windows.cmd`를 실행하면 두 장면을 세 번씩 실행한 뒤 결과 폴더를 연다.
- 기본 맵 측정 후 `python3 game/verify_profiles.py game/target/captures`로 두 장면의 표본 수, 화면 크기, 시간 분포와 합계를 검사한다. 이 오프라인 검사에는 Python과 Pillow가 필요하다. PNG를 열어 항구의 노을과 숲의 녹색 지형도 검사한다. 기본 아트나 입력 녹화를 바꾸면 색상과 위치 기준을 다시 정한다.
- 모바일의 실행별 폴더도 인수로 추가할 수 있다. `--fixed-step`으로 측정한 폴더끼리는 240틱 시점의 좌표, 점수, 체력, 게임 단계를 대조하고 3D 대시 장면에 흰색 캐릭터가 보이는지 확인한다. 실시간 모드에서는 각 기기가 같은 프레임 수를 표시하는 동안 다른 수의 틱을 진행할 수 있어 좌표를 대조하지 않는다.
- 두 샘플은 전용 이동·충돌 규칙을 쓴다. 물리 기반 게임에는 SDK의 Rapier 2D/3D 플러그인을 켤 수 있다. RNKit 내장 GPU 뷰는 macOS, iOS, Android에 있다. Windows는 독립 창으로 실행한다.

### 프레임 성능 기준 정하기

다음 예제는 각 장면의 전체 표본에서 평균 55 FPS 이상, p95 프레임 간격 22ms 이하를 요구한다. 장치와 목표 주사율에 맞게 두 값을 정한다. 하나라도 기준을 벗어나면 명령이 실패하고, 어느 장면에서 벗어났는지와 측정값을 출력한다. `--project`로 만든 게임과 모바일 측정에도 같은 옵션을 쓸 수 있다.

```sh
target/debug/rnkit game profile --rounds 5 --min-fps 55 --max-p95-ms 22 --out game/target/first-profile
target/debug/rnkit game report game/target/first-profile
python3 -B game/verify_profiles.py --require-trace --min-fps 55 --max-p95-ms 22 game/target/first-profile
```

- `--out`에는 아직 없는 경로를 지정한다. 기준만 지정하면 매번 `target/captures/<플랫폼>/profile-*`에 새 기록을 만든다. 실패한 측정값도 분석할 수 있다.
- 측정이 끝나면 같은 폴더의 `frames.html`을 브라우저에서 연다. 장면과 회차를 선택하고 막대를 누르거나 슬라이더를 움직여 개별 프레임을 확인한다. 전체에서 가장 긴 프레임으로 바로 이동할 수도 있다. 인터넷 연결은 필요 없다. 이미 수집한 `report.json`과 `frames.csv`가 있으면 `game report`만 실행해 그래프를 다시 만든다.
- 평균 FPS는 프레임 수를 실제 전체 소요 시간으로 나눈 값이다. p95는 프레임 간격을 정렬했을 때 95% 지점의 값이다. 화면이 일시적으로 멈춘 경우도 포함한다. 플레이 중 점수 영역을 누르거나 F3을 누르면 최근 최대 240프레임의 통계를 볼 수 있다.
- `frames.csv`의 `run`은 `report.json`에서 1부터 센 순번이다. 매 회차의 61~240프레임마다 실제 간격과 메인 스케줄 실행 시간을 마이크로초로 기록한다. 렌더링은 동시에 진행될 수 있다. GPU 실행 시간이나 입력부터 화면 반응까지 걸린 시간을 직접 측정하는 항목은 없다.
- 위 Python 명령은 기본 맵에 쓰는 추가 검사다. Pillow로 장면을 확인하고 원본 180개 표본에서 평균, 긴 프레임 수, 최댓값과 백분위수를 다시 계산해 회차별 보고서와 전체 요약을 대조한다.

## 앱 안에서 실행하기

게임뷰를 자주 바꾸는 화면은 [Mac 반복 실행 예제](apple/examples/lifetime.rs)와 [실행 방법](diagnostics/README.ko.md#macos)을 참고한다. 창을 계속 열어 둔 채 2D와 3D를 교체하면 창을 닫아야 해제되는 객체도 찾을 수 있다.

Mac용 GameHost의 [예제 코드](apple/examples/embedded.rs)는 네이티브 점수판과 안내문 사이에 960×540 논리 단위의 게임뷰를 넣는다. 게임에서 조각을 모으면 해당 세션의 점수를 읽어 RNKit 상태를 갱신한다. 샘플 프로젝트에서 게임 이름이나 UI를 바꿀 때도 이 구조를 그대로 쓸 수 있다.

Apple 플랫폼에서는 게임뷰마다 한 가지 방식으로만 프레임을 보낸다.

- 일반 화면은 [`game_view`](apple/src/lib.rs)에 게임 설치 함수와 상태를 읽는 함수를 넘긴다. 뷰가 열리면 디스플레이 주기에 맞춰 그리기 시작하고, 제거될 때 콜백을 해제한다. macOS 14 이전에는 60Hz 타이머를 쓴다.
- 앱에서 이미 자체 화면 갱신을 관리한다면 [iOS 예제](apple/examples/ios_host.rs)처럼 게임마다 `FrameDriver`를 하나 만들고 `driver.view(...)`를 배치한다. 화면이 갱신될 때 `frame`을 한 번 호출한다. 백그라운드에 들어갈 때 `suspend`를 호출하고 다음 활성화까지 호출을 멈춘다.
- 관찰 함수 안에서 창을 닫아도 그 함수가 끝날 때까지 현재 월드를 읽을 수 있다. 다시 연 게임은 독립된 상태로 시작한다. 화면 배치만 바꿀 때는 같은 뷰와 호스트를 유지한다.

자동 재생을 검사하려면 iOS 시뮬레이터 하나를 켠 뒤 `target/debug/rnkit game lifetime --simulator booted --auto-clock --cycles 100`을 실행한다. [반복 검사 안내](diagnostics/README.ko.md)에 프로젝트를 변경하지 않고 실행하는 방법과 보고서를 읽는 법을 정리했다.

저장소 루트에서 `bash game/apple/macos.sh run`을 실행하면 로컬 서명된 `game/target/GameHost.app`을 만들고 연다. 뒤의 `run`을 빼면 패키징만 한다.

Android에서 사용자가 닫을 수 있는 게임 패널에는 [예제](android/demo/src/lib.rs)처럼 패널마다 `GameViewHandle`을 하나 두고 `game_view_with_handle`로 연결한다. 닫기를 누르면 중복 입력을 막고 `handle.close(callback)`을 한 번 호출한다. 렌더 스레드가 마지막 프레임과 게임 정리를 마치면 콜백이 실행된다. **콜백 안에서** 패널을 레이아웃에서 제거한다. 이 순서를 지키면 두 번째 뷰를 닫는 동안 첫 번째 게임을 계속 진행할 수 있다.

저장소 루트에서 아래 명령으로 플랫폼별 예제를 실행한다. Android 예제는 ARM64, API 28 이상을 대상으로 한다. 빌드에는 Android SDK와 NDK, JDK, Gradle이 필요하다.

```sh
RUSTUP_TOOLCHAIN=1.97.1 target/debug/rnkit --manifest-path game/android/demo/Cargo.toml build android --debug
adb install -r game/android/demo/target/rnkit/android/debug/App.apk
adb shell am start -n dev.rnkit.gamehost/dev.rnkit.app_rnkit_game_host.MainActivity
cd game
cargo run --locked --profile play -p rnkit-game-apple --example embedded
GAME_PROFILE=play apple/ios.sh run booted --dual --stress
```

iOS 시뮬레이터에서 직접 조작하려면 `GAME_PROFILE=play apple/ios.sh run booted`로 실행한다. **Two views**를 누르면 3D 숲이 열리고, **One view**를 누르면 2D 게임만 남는다. 위에서 **Resize game**을 눌러 같은 게임의 크기를 바꿀 수 있다. 실행 옵션은 다음과 같다.

| iOS GameHost 옵션 | 확인할 동작 |
|---|---|
| `--dual` | 두 게임을 띄운 채로 시작 |
| `--dual --stress` | 3D 화면을 떼었다 다시 붙이며 두 뷰 크기 변경 |
| `--dual --reopen --cycles 500` | 2D 세션을 유지하면서 3D 게임을 500회 닫고 다시 생성 |
| `--toggle --cycles 200` | 화면의 두 번째 버튼을 통해 3D 게임을 100번 열고 닫기 |

자동 조작 중에는 별도로 버튼을 누르지 않는다. 테스트 결과는 앱의 Documents에 각각 `resize.json`, `remount.json`, `toggle.json`으로 남는다. 첫 게임의 틱과 측정 시점의 뷰 수, 프로세스 메모리를 확인한다.

실제 iPhone·iPad용 앱은 `aarch64-apple-ios` Rust 대상과 Xcode의 iPhoneOS SDK가 필요하다. `RNKIT_IOS_TARGET=device GAME_PROFILE=play bash apple/ios.sh`를 실행하면 기본적으로 `GameHost-unsigned.app`이 만들어진다. 기기에 설치하려면 해당 앱의 번들 ID, 서명 인증서, 프로비저닝 프로파일, 권한 파일과 기기 ID를 각각 `IOS_BUNDLE_ID`, `IOS_SIGN_IDENTITY`, `IOS_PROFILE`, `IOS_ENTITLEMENTS`, `IOS_DEVICE_ID`에 지정하고 같은 명령에 `run`을 붙인다. Sunward와 GameHost에는 서로 다른 번들 ID를 지정한다.

테스트 전용 Android 에뮬레이터에서 2D 항구를 열고 **Resize game**과 **Two views**가 보이는 상태에서 시작한다. 실제 장치 번호와 새 결과 폴더를 지정한다. 이 검사는 전경 앱을 확인한 뒤 버튼을 누르며, 뷰의 크기와 개수, 프로세스 메모리, 화면을 기록한다. 매번 항구의 노을과 3D 지형의 색을 대조해 빈 뷰를 검출한다. 원본 예제의 색을 바꿨다면 검사 기준도 함께 바꾼다. `*-pixels.json`의 대기 시간에는 화면 전송과 검사 시간이 포함된다.

```sh
python3 android/stress.py --serial emulator-5554 --cycles 100 --out target/host-run
```

캐시가 만료된 상태끼리 비교하려면 두 번째 게임만 반복해서 닫는 검사에 `--idle-checks`를 붙인다. 첫 회와 이후 10회마다 닫은 직후의 기록은 `remount.json`에, 6초를 더 기다린 값은 `remount-idle.json`에 저장한다. 첫 게임은 계속 실행되며 강제 GC를 호출하지 않는다.

```sh
python3 android/stress.py --serial emulator-5554 --mode remount --idle-checks --cycles 100 --out target/host-idle
```

첫 게임을 계속 그리는 동안 생기는 변화도 비교할 수 있다. 앞 검사를 끝내고 앱을 다시 시작해 같은 첫 화면으로 돌아간다. 아래 검사는 두 번째 뷰를 단 한 번 열고 닫은 다음 첫 측정 시점부터 앞선 검사와 같은 시간 간격으로 메모리를 기록한다. `control.json`의 `cycle`은 실제로 닫은 횟수인 1이고, `reference_cycle`은 비교할 원본 회차다. 두 검사는 서로 다른 프로세스에서 실행하므로 각 실행의 첫 측정값 대비 변화를 비교한다.

```sh
python3 android/stress.py --serial emulator-5554 --control-from target/host-idle/remount-idle.json --out target/host-control
```

`target/host-control/comparison.html`을 열면 첫 종료 뒤의 변화량 두 개를 같은 시간축에서 비교할 수 있다. **최대 차이**는 두 변화량의 차이가 가장 컸던 시점으로 이동한다. **실제 값**으로 바꾸면 그래프에서 양쪽의 절대값을 볼 수 있다. 대조군은 한 번만 닫았으므로 n회차 표시는 반복 실행 쪽의 회차다. 이미 측정한 두 파일이 있다면 새 이름으로 그래프만 만들 수 있다.

```sh
python3 -B android/view_report.py target/host-idle/remount-idle.json target/host-control/control.json --html target/host-compare.html
```

사용자가 게임을 열자마자 닫는 동작은 따로 재현한다. 두 번째 렌더링 표면이 생기면 3D 장면의 표시를 기다리지 않고 닫기 버튼을 누른다. 준비 단계와 마지막 확인 때는 두 게임을 끝까지 그려서 검사한다. `timings.json`의 시간에는 ADB 통신과 입력 처리, 표면 확인이 포함되며 실제 첫 프레임이 표시된 시점은 알 수 없다.

```sh
python3 android/stress.py --serial emulator-5554 --mode early-close --cycles 100 --out target/host-early
```

홈 화면으로 갔다가 돌아오는 경로도 따로 검사할 수 있다. 같은 시작 화면에서 아래 명령을 실행한다. 두 게임을 열고 홈 버튼을 누른 뒤 매번 같은 프로세스로 돌아오는지, 두 렌더링 영역의 크기와 내용이 복원되는지 확인한다. 마지막에는 두 번째 게임을 닫고 6초 뒤의 메모리도 기록한다.

```sh
python3 android/stress.py --serial emulator-5554 --mode resume --cycles 10 --out target/host-resume
```
