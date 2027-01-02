<!-- english: 5382d01878a7 -->
# 순위표와 업적

`rnkit-scores` 패키지는 점수와 업적을 iOS와 macOS에서는 Game Center로, Android에서는 Google Play Games로 보냅니다. Windows, Linux, 웹에는 이런 서비스가 없어 모든 호출이 `ScoresError::Unsupported`로 답합니다. macOS 12 이전에서도 같습니다.

## 준비하기

%%code 1%%

- **iOS, macOS**: 식별자에서 Game Center를 켜고 App Store Connect에서 순위표와 업적을 만듭니다.
- **Android**: Play Console의 Play Games Services에서 게임을 만들고 빌드의 서명을 등록합니다. 업적을 나눠서 알린다면 100단계의 증분 업적으로 만드세요.

## 쓰기

%%code 2%%

게임이 시작할 때 `sign_in`을 한 번 호출합니다. 로그인하지 않았으면 다른 호출은 모두 `ScoresError::SignedOut`으로 답하고 게임은 계속됩니다. `show_board`와 `show_achievements`는 시스템이 제공하는 화면을 엽니다.

점수는 플레이하는 사람의 기기에서 오므로 조작될 수 있습니다. 보상이 걸려 있다면 내 서버에서 확인하세요.
