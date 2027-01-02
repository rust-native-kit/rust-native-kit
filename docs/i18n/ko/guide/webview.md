<!-- english: c25815b49d5c -->
# 앱 안의 웹 페이지

`rnkit-webview` 패키지는 플랫폼마다의 웹 뷰로 웹 페이지나 직접 쓴 HTML을 화면의 일부로 보여 줍니다.

| 플랫폼 | 뷰 |
| --- | --- |
| iOS, macOS | `WKWebView` |
| Android | `android.webkit.WebView` |
| Windows | `WebView2` |
| 웹 | `<iframe>`. 할 수 있는 일이 더 적습니다. [브라우저에서](#in-a-browser)를 보세요 |

웹사이트로 보내기만 한다면 `device::open_link`로 충분하고 패키지가 필요 없습니다. Google은 웹 뷰 안에서 로그인하는 것을 허락하지 않습니다.

%%code 1%%

## 페이지 보여 주기

%%code 2%%

페이지에는 정해진 크기가 없으니 뷰에 크기를 주세요. 주소는 함수로 넘깁니다. 그 안에서 읽는 상태가 바뀌면 뷰가 새 페이지를 불러옵니다. `WebSource::html(html)`은 앱에 있는 HTML을 보여 주고, `.base(url)`은 그 안의 상대 링크가 시작하는 곳을 정합니다.

`page`는 핸들러에 복사해 넣는 작은 값입니다. `back`, `forward`, `reload`, `stop`이 있고, 뷰가 화면에 없으면 `WebError::NotShown`을 반환합니다.

## 페이지 따라가기

| `WebEvent` | 언제 |
| --- | --- |
| `Started { url }` | 페이지를 불러오기 시작할 때 |
| `Finished { url, back, forward }` | 다 불러왔을 때. 두 값은 앞뒤로 갈 곳이 있는지 알려 줍니다 |
| `Failed { url, message }` | 페이지 자체를 불러오지 못했을 때. 이미지 하나가 빠진 것은 알리지 않습니다 |
| `Title(text)` | 제목이 바뀌었을 때 |
| `Message { text, origin }` | 페이지가 메시지를 보냈을 때 |
| `Outside(url)` | 규칙에 따라 안에 두지 않는 링크일 때 |

## 안에서 열 링크 고르기

- `Links::all()`은 모든 웹 주소를 안에서 엽니다. 기본값입니다.
- `Links::only(["example.com", "*.example.com"])`은 이 호스트만 안에서 엽니다. `*.`는 하위 도메인만 뜻하고 그 호스트 자체는 포함하지 않습니다.
- `.report_only()`는 나머지 링크를 열지 않고 `WebEvent::Outside`로 넘깁니다.

규칙 밖의 링크는 `http`, `https`, `mailto`, `tel`, `sms`로 시작하면 브라우저에서 열립니다. 다른 주소는 알리기만 합니다. 페이지가 그런 주소로 아무 앱이나 켤 수 있기 때문입니다. 새 창을 요청하는 링크는 같은 뷰에서 열립니다.

## 페이지와 메시지 주고받기

`evaluate`는 JavaScript를 실행하고 마지막 값을 JSON으로 반환합니다.

%%code 3%%

페이지가 `rnkit.postMessage("saved")`로 글을 보내면 `WebEvent::Message`로 받습니다. 뷰가 여는 페이지라면 어디서든 호출할 수 있으니, 메시지를 처리하기 전에 `origin`을 확인하세요.

스크립트가 예외를 던지면 iOS, macOS, Windows, 그리고 브라우저에서 직접 쓴 HTML일 때 `WebError::Script`가 나옵니다. Android는 `null`로 답합니다. Android에서 메시지를 받으려면 웹 메시지 리스너를 지원하는 Android System WebView가 필요합니다. 더 오래된 WebView라면 페이지에 `rnkit` 객체가 없습니다.

## 브라우저에서

브라우저는 한 사이트가 다른 사이트 안을 건드리지 못하게 합니다. 다른 사이트의 주소라면 `back`, `forward`, `stop`, `evaluate`가 `WebError::Unsupported`를 반환합니다. `Title`, `Failed`, 링크 규칙도 되지 않고, `reload`를 호출하면 처음 주소로 돌아갑니다. 이런 페이지는 `parent.postMessage("saved", "https://your-app.example")`로 메시지를 보냅니다. 프레임 안에 표시되는 것을 막아 둔 사이트도 있습니다.

직접 쓴 HTML은 내 사이트에 접근할 수 없는 샌드박스에서 실행됩니다. 여기서는 `evaluate`, 제목, 메시지, 링크 규칙이 모두 됩니다.

## 화면이 닫힐 때

뷰는 페이지를 멈추고 메모리를 해제합니다. Android에서는 앱이 다른 앱 뒤에 있는 동안에도 페이지가 멈춥니다. 다른 시스템은 스스로 멈춥니다.

쿠키는 브라우저의 쿠키와 따로 앱의 저장소에 남습니다. Windows에서는 `%LOCALAPPDATA%\rnkit` 아래에 있습니다. Windows 11에는 WebView2 런타임이 들어 있습니다. 더 오래된 Windows에는 [Microsoft의 설치 프로그램](https://developer.microsoft.com/microsoft-edge/webview2/)이 필요할 수 있습니다.
