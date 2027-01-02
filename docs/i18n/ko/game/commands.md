<!-- english: 54981f272333 -->
# 명령어

모두 `rnkit game`으로 시작합니다. 프로젝트 폴더 안에서는 그 프로젝트를 쓰고, 밖에서는 `--project PATH`를 줍니다. `--help`를 붙이면 모든 옵션이 나옵니다.

| 명령 | 하는 일 |
| --- | --- |
| `init NAME` | 프로젝트를 만듭니다. `--dimension 3d`, `--player`, `--touch`, `--tiles`, `--landscape`, `--multiplayer`, `--hz 120` |
| `add` | 앱에 엔진을 추가합니다 |
| `run` | 저장한 씬을 플레이합니다. `--pair`는 플레이어 둘과 서버를 엽니다. |
| `studio` | 편집기를 엽니다. `--with-game`은 직접 쓴 Rust 코드를 포함하고, `--check`는 창 없이 씬을 확인합니다. |
| `level NAME` | 씬을 추가합니다. `--from main`은 씬을 복사하고, 이름을 안 적으면 모두 나열합니다. |
| `test` | 테스트를 실행합니다. `--input-script FILE`은 녹화한 입력을 재생합니다. |
| `doctor` | 빠졌거나 잘못된 것을 찾습니다. `--target android`, `--json` |
| `build` | 앱을 만듭니다. `--target macos`, `windows`, `ios`, `ios-sim`, `android` |
| `profile` | 프레임 시간을 측정합니다 |
| `report` | 측정 결과를 보여 주고 비교합니다 |
| `server` | 멀티플레이 프로젝트의 서버를 띄웁니다 |
| `sync` | `Cargo.toml`을 바꾼 뒤 `Cargo.lock`을 맞춥니다 |
| `import` | Tiled나 LDtk의 맵을 읽습니다 |
| `tiles` | 큰 타일 레이어를 조각조각 읽는 파일로 씁니다 |

## 도구

편집기와 패키지를 만드는 도구는 별도의 프로그램입니다. 필요한 명령을 처음 쓸 때 crates.io에서 `~/.rnkit/tools`로 설치됩니다. `rnkit` 버전마다 도구가 따로 있어서 오래된 프로젝트도 계속 돌아갑니다. 다른 곳에 두려면 `RNKIT_HOME`을 정하세요.

## 업데이트

%%code 1%%

그런 다음 `Cargo.toml`에서 `rnkit-game`의 버전을 같은 번호로 바꾸고, `rnkit game sync`와 `rnkit game test`를 실행합니다.
