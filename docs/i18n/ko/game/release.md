<!-- english: 1632ca011254 -->
# 게임 출시하기

%%code 1%%

Windows용은 Windows에서, iPhone과 Mac용은 Mac에서 빌드합니다. `--target ios-sim`은 시뮬레이터용입니다. `rnkit game doctor --target android`는 빌드를 기다리기 전에 무엇이 빠졌는지 알려 줍니다.

## game.json에서

%%code 2%%

- **icon**은 투명한 곳이 없는 1024 × 1024 PNG입니다.
- **build**는 스토어에 올릴 때마다 커져야 합니다.
- **orientation**은 `landscape`, `portrait`, `any` 가운데 하나입니다.
- **android**는 결제, 순위표, 컨트롤러, 진동을 쓸 수 있는 패키지를 만듭니다. 새 프로젝트에는 들어 있습니다. 키는 [앱](/start/settings)과 같습니다.

iPhone 빌드에는 데이터를 모으지 않는다고 적힌 개인정보 파일이 들어갑니다. 게임이 데이터를 모은다면 직접 쓴 `PrivacyInfo.xcprivacy`를 프로젝트에 넣으세요.

## 결제

판매할 상품을 스토리 파일에 적습니다. 이름은 스토어의 상품 id입니다.

%%code 3%%

스토어와 통신하는 패키지는 [인앱 결제](/guide/store)에서 설명합니다. 결제가 들어올 때마다 다음과 같이 처리하세요.

1. `pending`이면 기다립니다.
2. `progress.deliver(&book.story, &purchase.product, &purchase.id)`를 호출합니다. 스토어가 같은 결제를 두 번 알려도 한 번만 줍니다.
3. 저장합니다. 그런 다음에야 `finish`로 스토어에 알립니다. 다시 살 수 있는 것이라면 `consume`을 씁니다.

비싼 상품은 내 서버에서 한 번 더 확인하세요.

## 순위표

Game Center와 Google Play Games는 [순위표와 업적](/guide/scores)에서 다룹니다.

## 테스트한 환경

| | 상태 |
| --- | --- |
| Mac (Apple silicon) | 게임, Studio, 패키지 |
| Direct3D 12를 쓰는 Windows | 게임, Studio, 패키지 |
| iPhone 17 | 단독 게임과 앱 안의 게임, 초당 60프레임과 120프레임 |
| Android | 에뮬레이터에서만. 휴대폰에서는 아직입니다. |
| Linux | 도구와 테스트. 플레이어용 패키지는 없습니다. |
| 웹 | 지원하지 않음 |

컨트롤러의 진동, 그리고 스토어에 올린 게임의 결제와 순위표는 구현돼 있고 컴파일도 되지만 실제로 테스트하지는 않았습니다. 광고 패키지는 아직 없습니다.

풀리지 않은 문제가 하나 있습니다. 2027년 1월, 몇 시간에 걸친 시험 도중 iPhone이 한 번 저절로 다시 시작했습니다. 원인은 모르며 그 뒤로는 일어나지 않았습니다.

아직 초기 단계의 엔진입니다. Rust API의 이름이 더 바뀔 수 있고, 언제 바뀌는지는 [변경 기록](https://github.com/rust-native-kit/rust-native-kit/blob/main/CHANGELOG.md)에서 알려 줍니다.
