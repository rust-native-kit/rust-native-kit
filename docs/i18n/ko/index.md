<!-- english: 6a43883dbc81 -->
---
layout: home
title: Rust Native Kit
titleTemplate: Rust로 만드는 iOS, Android, macOS, Windows, 웹 네이티브 앱
description: Rust 코드 하나로 iOS, Android, macOS, Windows, 웹 네이티브 앱을 만듭니다. 각 플랫폼의 컨트롤을 그대로 쓰고, 핫 리로드와 OTA 업데이트를 지원합니다.
hero:
  name: Rust Native Kit
  text: Rust로 만드는 네이티브 앱
  tagline: Rust 코드 하나로 iOS, Android, macOS, Windows, 웹까지. 컨트롤은 각 플랫폼의 것을 그대로 씁니다.
  image:
    src: /icon.svg
    alt: Rust Native Kit
  actions:
    - theme: brand
      text: 시작하기
      link: /start/quick-start
    - theme: alt
      text: 첫 앱 만들기
      link: /start/first-app
    - theme: alt
      text: GitHub
      link: https://github.com/rust-native-kit/rust-native-kit
features:
  - title: 플랫폼 컨트롤 그대로
    details: 버튼 하나가 iPhone에서는 UIButton, Android에서는 Android Button, Windows에서는 WinUI Button, 브라우저에서는 button 요소가 됩니다.
    link: /guide/controls
  - title: 핫 리로드
    details: 파일을 저장하면 열려 있는 앱에 바로 반영됩니다. 시뮬레이터는 물론 실제 휴대폰에서도 되고, 보던 화면과 단순한 상태는 그대로 남습니다.
    link: /start/hot-reload
  - title: OTA 업데이트
    details: 출시한 앱에 서명한 수정본을 내 서버에서 바로 보냅니다. 업데이트가 실패하면 저절로 이전 버전으로 돌아갑니다.
    link: /ota
  - title: 앱을 직접 보는 AI
    details: 새 앱에는 AI가 읽을 키트 안내서가 들어 있습니다. AI가 실행 중인 앱을 보고, 버튼을 눌러 보고, 결과를 스스로 확인합니다.
    link: /start/ai
  - title: SDK도 전부 그대로
    details: 공통 API로 부족하면 플랫폼의 어떤 뷰 클래스든 화면에 놓거나, Rust에서 SDK를 바로 호출합니다.
    link: /native/
  - title: 바뀐 곳만 업데이트
    details: 속성마다 자기가 읽는 상태를 구독합니다. 상태가 바뀌면 그 속성만 업데이트되고 나머지 화면은 그대로입니다.
    link: /guide/state
  - title: 플랫폼다운 내비게이션
    details: 탭, 스택, 링크를 한 번만 선언합니다. 뒤로 가기 제스처, 시스템의 뒤로 버튼, 브라우저 기록이 사용자에게 익숙한 대로 동작합니다.
    link: /guide/navigation
  - title: 테스트 하나로 다섯 플랫폼
    details: UI 시나리오를 Rust로 쓰고, 각 플랫폼의 실제 앱에서 실행합니다.
    link: /testing
---

<img class="showcase" src="/hero.webp" alt="iPhone, macOS, 브라우저, Android에서 실행한 같은 여행 앱">

## 화면은 Rust 함수입니다

%%code 1%%

::: warning 초기 개발 단계
아직 버전마다 API가 바뀝니다.
:::
