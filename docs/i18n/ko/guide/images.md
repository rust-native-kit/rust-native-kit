<!-- english: c92bd4926c8a -->
# 이미지

앱 번들과 네트워크의 이미지를 보여 줍니다.

공개 리소스는 앱 Cargo.toml의 `[package.metadata.rnkit.app]` 아래에 선언합니다. 경로는 앱 루트를 기준으로 적습니다.

%%code 1%%

%%code 2%%

두 곳 모두 철자, 대소문자, 슬래시(/)까지 똑같이 적어야 합니다. 경로는 `assets/` 아래에 두세요. 숨은 폴더, 심볼릭 링크, 겹치는 결과물, 16 MiB가 넘는 파일은 빌드가 거절합니다. PNG, JPEG, GIF, WebP의 시그니처도 확인합니다. 디코딩은 호스트에 달려 있으니 어디서나 잘 보이게 하려면 움직이지 않는 PNG나 JPEG를 쓰세요. 시그니처가 맞다고 해서 올바른 이미지라는 보장은 없습니다. 리소스가 없거나 읽을 수 없으면 비워 둔 자리가 빈 채로 남습니다.

RNKit은 적은 파일을 어디서나 통하는 이름으로 `rnkit-images/`에 복사합니다. 이미지 컴포넌트는 필요할 때 디코딩하고, 캐시에서 밀려나거나 메모리가 모자라거나 직접 비울 때까지 결과를 함께 씁니다. 네이티브 앱은 패키지에 든 리소스를 쓰므로 네트워크 권한이 필요 없습니다. 웹 빌드는 이미지를 Wasm과 따로 둡니다. `rnkit-images/`를 포함한 사이트 전체를 한 출처에서 서빙하세요. 리소스 이름은 경로에서 나오므로, 같은 경로의 내용을 바꿨다면 파일을 다시 검증하게 하거나 버전을 붙인 파일 이름을 쓰세요. 브라우저에서 이미지를 처음 볼 때는 사이트가 그 이미지를 내려 줘야 합니다.

릴리스를 들여다보고 여러 호스트에서 같은 화면을 테스트하는 방법은 [오프라인 이미지 확인](../../scripts/pictures/README.md)에 있습니다.

## 패키지 안의 이미지

라이브러리 패키지도 자기 이미지를 담을 수 있습니다. 그 패키지를 쓰는 앱에는 파일을 복사하지 않아도 이미지가 함께 들어갑니다. `app` 아래가 아니라 패키지의 Cargo.toml에 이렇게 적습니다.

%%code 3%%

패키지 코드에서는 `asset!`으로 가리킵니다. 그 패키지의 `assets/` 폴더를 가리키므로 앱이나 다른 패키지에 같은 경로가 있어도 부딪히지 않습니다.

%%code 4%%

빌드는 crates.io 패키지까지 앱의 일반 의존성을 따라가며 앱 이미지와 똑같이 확인합니다. 배포하는 파일에 `assets/`가 들어 있어야 합니다. 패키지의 `include`나 `exclude`로 빼지 않았다면 Cargo가 넣어 줍니다. 앱 자신의 코드에서는 계속 `image("assets/...")`를 씁니다.

## 네트워크 이미지

%%code 5%%

이미지는 기본으로 48 × 48 자리를 차지합니다. 정사각형은 `.size(40)`으로 정합니다. `Cover`는 가운데에 맞춰 넘치는 부분을 자르며, `Contain`은 이미지 전체를 보여 줍니다. `image(move || url.get())`처럼 반응형 문자열을 쓰면 있던 컨트롤을 업데이트합니다. 가져올 수 없는 이미지는 자리가 빈 채로 남습니다. 뜻이 있는 이미지에는 접근성 이름을 주세요.

## 불러오는 동안과 실패했을 때

`.on_load`는 이미지가 도착했으면 `true`, 불러오지 못했으면 `false`를 알려 줍니다. 네트워크가 없거나, 파일이 없거나, 이미지가 아닌 파일일 때입니다. 그동안 원하는 것을 보여 주세요.

%%code 6%%

핸들러는 출처마다 한 번 호출되며, 전에 불러온 이미지나 번들의 이미지도 마찬가지입니다. 출처가 반응형이라면 출처를 바꿀 때 직접 둔 상태도 되돌리세요.

- Android 앱에는 네트워크를 쓰는 권한이 필요합니다. Cargo.toml의 `[package.metadata.rnkit.permissions]` 아래에 `internet = true`를 적습니다. [권한](permissions.md)을 보세요. Android 호스트가 있는 새 앱에는 이 줄이 이미 있습니다. 없으면 네트워크의 이미지가 모두 실패하고, 로그가 빠진 줄을 알려 줍니다.
- 공개된 정적 이미지에는 절대 HTTPS URL을 주세요. 개발 중에는 호스트 규칙이 허락하면 `127.0.0.1`과 `localhost`의 HTTP도 됩니다. 브라우저는 blob URL을 지원하고, 다른 출처에서 가져오려면 CORS가 필요합니다. 이 API에서는 요청 헤더를 직접 정할 수 없습니다. 내용이 바뀌는 이미지에는 버전을 붙인 URL을 쓰세요.
- [Rust 풀](../../crates/rnkit-image/src/pool.rs)은 UI 스레드마다 URL, 대상 픽셀 크기, 맞춤 방식이 같은 내려받기와 디코딩을 함께 씁니다. 마지막 바인딩이 사라지면 취소를 요청합니다. 늦게 온 결과가 재사용된 셀을 바꾸지는 못합니다. 네이티브 목록은 미리 가져온 행이나 방금 보였던 행의 바인딩을 남겨 둘 수 있습니다.
- 디코딩 캐시는 기본으로 UI 스레드마다 32 MiB, 256개까지입니다. HTTP 캐시는 명시된 `max-age`를 쓰되 5분을 넘지 않고, `private`, `no-cache`, `no-store`는 뺍니다. 화면의 컨트롤, 임시 디코더 버퍼, HTTP 캐시는 메모리를 더 씁니다. Apple과 Android는 HTTP 디스크 캐시를 64 MiB로 잡고, Windows와 브라우저는 시스템의 HTTP 캐시를 씁니다. 앱을 다시 켠 뒤에도 재사용되는지는 서버 헤더와 호스트 규칙에 달려 있습니다.
- Apple은 ImageIO 섬네일, Android는 ImageDecoder나 샘플링한 BitmapFactory, WinUI는 Windows Imaging Component를 씁니다. 브라우저는 비동기 ImageBitmap을 기기 크기의 캔버스에 그린 뒤 비트맵을 해제합니다. 잠깐 원본 해상도로 디코딩할 수 있으니, 원본이 크면 섬네일 크기의 이미지를 따로 내려 주세요.
- 직접 만든 Android 호스트에는 [RnkitImages.kt](../../platforms/android/rnkit-android/kotlin/dev/rnkit/RnkitImages.kt), `android.permission.INTERNET`, `com.squareup.okhttp3:okhttp:4.12.0`을 넣으세요. 직접 만든 WinUI 호스트에는 [RnkitImage.cs](../../platforms/windows/rnkit-windows/RnkitImage.cs)를 넣고, 화면을 올리기 전에 디스패처에서 `RnkitImage.Install(module, window)`를 호출합니다. 목록에는 `RnkitList.Install(module)`도 함께 호출하세요. 예제는 두 시스템에서 모두 Rust 컨트롤 경로를 씁니다.

재사용은 UI 스레드에서 `rust_native::image_cache()`로 관리합니다. `stats()`는 디코딩한 바이트, 한도, 항목 수, 대기 중인 요청을 알려 줍니다. `set_budget(bytes)`는 필요하면 가장 오래 쓰지 않은 섬네일부터 바로 내보내며, 0이면 재사용을 끕니다. `clear()`는 한도를 그대로 둡니다. 비우기 전에 시작한 요청은 화면의 뷰를 업데이트할 수 있지만 비운 캐시를 다시 채우지는 않습니다.

처음 요청할 때 [iOS 메모리 경고](https://developer.apple.com/documentation/uikit/uiapplication/didreceivememorywarningnotification), [macOS 메모리 압박 이벤트](https://developer.apple.com/documentation/dispatch/dispatchsource/makememorypressuresource%28eventmask%3Aqueue%3A%29), [Android 메모리 콜백](https://developer.android.com/reference/android/content/ComponentCallbacks2)에 연결합니다. macOS에서 경고나 심각 수준의 압박이 오거나, iOS 경고가 오거나, Android 앱이 UI를 숨기면 재사용하려고 둔 이미지를 비웁니다. 보이는 뷰의 이미지는 남습니다. Windows와 브라우저에서도 같은 함수로 캐시를 직접 관리할 수 있습니다.

[풀과 프레임 테스트](../../crates/rnkit-image/tests/pipeline.rs)는 `cargo test --locked -p rnkit-image`로 실행합니다. [행 100,000개 예제](../../examples/counter/src/lib.rs)를 실행하려면 앱의 루프백 주소를 서빙하는 컴퓨터에서 `python3 examples/counter/photos.py`를 시작하세요. 포트 18637에서 생성한 PNG 16개를 서빙하며 첫 번째는 일부러 늦춥니다. 이웃한 행은 둘씩 같은 URL을 씁니다. Swap은 첫 이미지만 바꾸고, Mid, End, Back은 재사용을 테스트합니다.

| 호스트 | 이미지 서버를 켠 채 실행하기 |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_history` |
| iOS 시뮬레이터 | Xcode 인자 `-photos`로 Counter를 띄웁니다. |
| Android 디버그 | `adb -s emulator-5554 reverse tcp:18637 tcp:18637`을 실행한 다음 `python3 examples/counter/hosts/android/check.py emulator-5554 --photos`를 실행합니다. 직접 만져 보려면 CounterActivity를 `--es screen photos`로 띄우세요. 끝나면 `adb -s emulator-5554 reverse --remove tcp:18637`로 연결을 지웁니다. 127.0.0.1의 HTTP는 디버그 예제에서만 됩니다. |
| Windows | 대화형 데스크톱 세션에서 WinUI 예제를 `--photos --check`로 실행합니다. |
| 웹 | [브라우저 빌드](../counter.md#browser)를 한 뒤 [사진 화면](http://127.0.0.1:4173/#photos)을 엽니다. Chromium 테스트는 HTTP 서버를 따로 띄워 디코딩, 함께 쓰는 요청, 취소, 서로 다른 URL 50,000개에서의 행 재사용을 확인합니다. |

같은 목록을 열고, 스크롤하고, 닫는 시간을 플랫폼 코드를 직접 쓴 것과 비교하려면 [사진 목록 성능 테스트](../../examples/counter/bench/README.md)을 보세요.
