<!-- english: d2f213615e54 -->
# 영상, 소리, 녹음

`rnkit-media` 패키지는 플랫폼마다의 플레이어로 영상과 소리를 재생하고 마이크를 녹음합니다.

| 플랫폼 | 플레이어 | 화면 | 녹음기 |
| --- | --- | --- | --- |
| iOS | `AVPlayer` | `AVPlayerViewController` | `AVAudioRecorder` |
| macOS | `AVPlayer` | `AVPlayerView` | `AVAudioRecorder` |
| Android | Media3 `ExoPlayer` | `PlayerView` | `MediaRecorder` |
| Windows | `MediaPlayer` | `MediaPlayerElement` | `MediaCapture` |
| 웹 | `<video>` | `<video>` | `MediaRecorder` |

%%code 1%%

## 영상 재생하기

%%code 2%%

`player()`는 만든 화면에 속하고 화면이 닫히면 멈춥니다. `load`는 파일을 열고 기다립니다. 기기에 있는 파일에는 `Media::file(path)`를 쓰세요.

| 호출하는 것 | |
| --- | --- |
| `play`, `pause`, `toggle` | 끝난 뒤 `play`를 호출하면 처음부터 |
| `seek(seconds)` | |
| `volume(0.0..=1.0)` | iPhone 브라우저는 무시합니다 |
| `rate(0.25..=4.0)` | 목소리의 높이는 그대로입니다 |
| `repeat(true)` | 끝나면 다시 시작합니다 |

화면에는 시스템의 조작 버튼이 함께 나옵니다. 직접 만든 버튼을 쓰려면 `.controls(false)`로 숨기세요. `bind_controls`와 `bind_fit`은 상태를 따라갑니다. 플레이어 하나는 한 번에 한 곳에만 보여 주세요.

## 소리 재생하기

소리는 `video` 없는 플레이어입니다.

%%code 3%%

## 플레이어 따라가기

`status()`는 재생하는 동안 1초에 네 번쯤 뷰를 최신으로 유지합니다.

- `state`: `Idle`, `Loading`, `Playing`, `Paused`, `Ended`, `Failed`
- `position`, `duration`, `buffered`는 초 단위입니다. 파일이 열리기 전이나 실시간 스트림에서는 `duration`이 `None`입니다
- `error`: 시스템이 알려 준 내용입니다. 사용자가 아니라 개발자가 볼 내용입니다

브라우저는 사용자가 무언가를 누르기 전에는 소리를 내지 않습니다. 그때는 `error`에 이유가 담기고 플레이어는 멈춰 있습니다.

## 녹음하기

%%code 4%%

%%code 5%%

`start`는 필요하면 마이크 허가를 묻고, 거절하면 `MediaError::Denied`를 반환합니다. `status().level`은 음량 표시에 쓰도록 1초에 열 번쯤 0에서 1 사이로 바뀝니다. `cancel`은 녹음을 버리고, 화면을 닫아도 마찬가지입니다.

파일은 앱의 임시 파일 사이에 놓이는 M4A의 AAC입니다. 남기려면 옮기거나 올리세요. 브라우저에서 `path`는 `blob:` 주소이고 `mime`이 형식을 알려 주며, WebM일 수도 있습니다.

Windows에서는 시스템의 개인정보 설정이 마이크 사용 여부를 정합니다. 막혀 있으면 `start`가 `MediaError::Denied`를 반환합니다. `level`은 기본 마이크의 값입니다.

## 다른 앱 뒤에 있을 때

- **iOS**: 플레이어가 멈춥니다. 시스템이 앱을 일시 중단하면 녹음도 더 늘어나지 않습니다.
- **Android**: 플레이어가 멈춥니다. 전화가 오거나, 다른 플레이어가 켜지거나, 헤드폰을 뽑아도 멈춥니다. 앱이 계속 뒤에 있으면 Android가 마이크 입력을 막습니다.
- **macOS, Windows, 웹**: 소리가 계속 납니다.

마이크의 샘플, 앱이 만든 소리, 픽셀로 만드는 영상은 [`rnkit-av`](./av.md)를 보세요.

다른 앱 뒤에서 계속 재생하기, 잠금 화면의 조작 버튼, 자막, 직접 만드는 PIP(화면 속 화면), 보호된 영상은 이 패키지에 없습니다. 어떤 파일이 재생되는지는 시스템에 달려 있습니다. H.264와 AAC의 MP4가 안전합니다. HLS는 iOS, macOS, Android에서 됩니다. Windows와 브라우저에서는 스트림을 먼저 테스트해 보세요.
