<!-- english: 58308258d2c6 -->
# 빠른 시작

명령 몇 줄이면 앱을 만들어 열어 볼 수 있습니다. 웹은 설치할 도구가 가장 적어서 처음 해 보기에 좋습니다.

## 1. 설치

[Rust](https://rustup.rs)가 필요합니다. 웹으로 실행하려면 [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/)도 설치하세요.

%%code 1%%

`rnkit doctor`를 실행하면 플랫폼별 도구가 설치돼 있는지 알 수 있습니다. 빠진 것이 있으면 설치 명령을 보여 주고, 바로 실행할지 묻습니다.

이미 만든 앱이 있다면 프로젝트를 옮기거나 OTA 업데이트를 내보내기 전에 [0.4로 업그레이드](./upgrade)를 읽어 보세요.

## 2. 앱 만들기

%%code 2%%

화살표 키와 Space로 플랫폼을 고릅니다. 새 앱에는 탭 두 개와 상세 화면 하나가 들어 있습니다.

## 3. 실행

%%code 3%%

`web` 자리에 `ios`, `android`, `macos`, `windows`를 넣어도 됩니다. iOS와 Android에서는 어느 휴대폰, 태블릿, 시뮬레이터를 쓸지 CLI가 묻습니다. 명령을 켜 둔 채 파일을 저장하면 바뀐 모습이 바로 보입니다.

## 플랫폼별로 필요한 도구

| 플랫폼 | 필요한 것 |
| --- | --- |
| 웹 | wasm-pack과 Rust 타깃 `wasm32-unknown-unknown` |
| iOS | Xcode가 설치된 Mac |
| macOS | Xcode가 설치된 Mac |
| Android | JDK 17, Android SDK 36, NDK 27.1, Gradle 9.4.1 |
| Windows | Windows x64와 MSVC, Windows SDK, .NET 8 SDK |

정확한 버전과 빌드 결과물은 [프로젝트 만들기](projects.md)에 있습니다.

## 다음으로

- [첫 앱](first-app.md)을 차근차근 만들어 봅니다.
- [상태](../guide/state.md)와 [레이아웃](../guide/layout.md)이 어떻게 동작하는지 알아봅니다.
- [새 앱에 무엇이 들어 있는지](projects.md#what-you-start-with) 살펴봅니다.
