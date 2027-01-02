<!-- english: 66a9e9a6812d -->
# Android 바인딩

Android SDK, AndroidX, Material을 Rust에서 호출합니다.

`platforms/android/rnkit-android-sdk`는 `tools/rnkit-codegen`이 `android.jar`로 생성합니다. API 37.0과 API 36을 합친 기준에서 선언 99,559개 가운데 99,485개를 바인딩합니다. 나머지 74개는 final 클래스의 protected 멤버라 어떤 클래스도 닿을 수 없습니다. [`api.tsv`](../../platforms/android/rnkit-android-sdk/api.tsv)에는 모든 선언의 Rust 이름이나 이름이 없는 이유가 있고, 이후 SDK 버전에서도 이름이 바뀌지 않도록 고정합니다. 하위 클래스만 닿을 수 있는 선언 2,319개, 곧 protected 멤버와 추상 클래스의 생성자는 따로 표시합니다.

`since` 열은 `rnkit_android_sdk::with_api(env, 30, || manager.get_current_window_metrics())`처럼 씁니다. 클로저에 들어가기 전에 `SDK_INT`를 확인하고, 오래된 기기에서는 `UnsupportedApi { required, actual }`을 반환합니다. 클래스를 찾고 만드는 일도 클로저 안에 두세요. 권한 확인, 선택 기능, SDK 확장은 별개입니다. SDK를 바로 호출하면 그 멤버가 있다고 가정합니다.

`android-os` 기능을 켜면 `api_version(env)`가 SDK의 주 버전과 부 버전을 한 번 읽습니다. 36보다 낮으면 주 버전과 0을 반환합니다. 36.1에서 추가된 API에는 `with_api_range(env, (36, 1).., || ...)`를 쓰세요. SDK에서 없어진 것은 표의 `removed` 열이 상한을 알려 주며 그 버전 자체는 들어가지 않습니다. 예를 들어 예전 FingerprintManager 바인딩은 `(23, 0)..(37, 0)`에서 쓸 수 있습니다. 표에는 두 JAR의 선언이 모두 있고, 기기는 그 일부만 지원할 수 있습니다.

Android 컨트롤의 팩토리나 설정 클로저에서 단 로컬 인터페이스 리스너는 그 뷰에 속합니다. 컨트롤을 없애거나 Activity와 끊으면 함께 풀립니다. 떨어진 리스너는 반환 타입에 맞는 Java의 기본값을 반환합니다. 함께 쓰는 프록시, 그 클로저 밖의 작업, 논리적인 화면은 수명이 따로입니다. 이제 `Subclass::state`는 값으로 역참조되는 가드를 반환합니다. 같은 것인지 비교하려면 `&*guard`를 빌리세요. JNI 인자를 직접 구현한다면 unsafe `Arg`의 규칙을 지켜야 합니다. 임시 지역 참조는 JNI 프레임을 벗어날 수 없습니다.


- 함수가 있는 Java 패키지마다 Cargo 기능이 하나씩, 모두 297개 있습니다. crates.io가 받는 300개를 넘지 않습니다. 타입은 언제나 컴파일되고 멤버는 기능을 켰을 때 컴파일됩니다. 상수만 있는 패키지 세 개, `android.telephony.ims.stub`, `dalvik.annotation.optimization`, `javax.xml`에는 기능이 없고 상수가 언제나 컴파일됩니다.
- 참조는 JNI 핸들입니다. `&TextView`에는 감싸는 것도 참조 횟수도 없습니다. 지금의 네이티브 호출이 끝난 뒤에도 가지고 있으려면 `global()`을 쓰세요.
- `@NonNull` 반환은 `&T`이고 나머지는 `Option<&T>`입니다. 선언된 예외는 `Result`가 됩니다. 나머지 예외는 경계까지 올라가 Java에서 다시 던져지고, 그 전에 막으려면 `catch`를 씁니다.
- 인터페이스 1,099개마다 `implement`와 `implement_local`이 있는 `_Impl` 트레이트가 있습니다. 추상 메서드가 하나인 477개는 `from_fn`과 `from_fn_local`로 클로저도 받습니다. 안에 든 작은 클래스와 `java.lang.reflect.Proxy`가 호출을 나르므로 앱에서 Java를 쓸 필요가 없습니다.
- `extend` 기능을 켜면 final이 아니고 생성자가 있는 클래스 2,114개를 모두 Rust에서 상속할 수 있습니다. 앱이 요청할 때 바인딩이 클래스를 Android에서는 dex 파일로, 데스크톱 VM에서는 class 파일로 쓰고 Java가 메모리에서 불러옵니다. 여기서도 앱은 Java를 쓰지 않습니다.

%%code 1%%

- `class`에는 하위 클래스가 재정의할 수 있는 메서드마다 함수가 하나씩, 모두 20,521개 있습니다. 메서드를 처음 선언한 클래스에 맞춰 써 두었습니다. 본문은 Rust 값, 객체, 인자를 받습니다. `this.above()`는 Java의 `super`이고, `this.protected()`에는 protected 멤버가 있습니다. 상위 클래스의 생성자는 이름이 그대로이고 인자로 Rust 값을 하나 더 받습니다.
- Java가 평범한 함수를 호출하기 때문에 본문은 아무것도 붙잡지 못합니다. 필요한 것은 Rust 값에 두세요. 붙잡는 본문은 빌드되지 않습니다.
- Java가 객체를 수거하면 Rust 값도 드롭됩니다. `extend`는 어느 스레드에서나 쓸 수 있는 값을 받고, `extend_local`은 객체를 만든 스레드에 값을 둡니다.
- 중간 클래스가 final로 만든 메서드에는 본문을 줄 수 없습니다. 기기에서 나는 오류가 아니라 타입 오류입니다.
- 상위 클래스에 없는 인터페이스도 추가할 수 있습니다. `class.implement::<Checkable>()`는 `android.widget.Checkable`의 메서드에 쓸 함수를 줍니다. 그러면 목록이 Rust로 쓴 행을 체크하고, Rust로 쓴 어댑터가 `Filterable`이 됩니다.
- 본문이 없는 메서드가 있으면 클래스를 정의할 때 메서드 이름과 함께 거절합니다. 상위 클래스의 추상 메서드나, 추가한 인터페이스에서 기본 본문이 없는 메서드입니다. 생성기가 공개 API에서 그 목록을 만들고, 상위 클래스가 이미 구현했는지는 기기가 알려 줍니다.

%%code 2%%

매니페스트에 적은 구성 요소, 곧 Activity, 서비스, 리시버, 프로바이더는 Android가 이름을 보고 직접 만듭니다. 앱이 실행되는 동안 Rust가 쓴 클래스에는 Android가 불러올 이름이 없으므로, 먼저 물어보라고 알려 줘야 합니다. 매니페스트에 이 저장소의 하나뿐인 Java 클래스를 구성 요소의 팩토리로 적으면, 그 클래스가 Rust 라이브러리를 불러와 먼저 묻습니다.

%%code 3%%

%%code 4%%

- `rust_native::android::activity`는 키트 화면의 Activity입니다. 회전했을 때처럼 Android가 Activity를 바꿔도 화면의 상태를 유지합니다.
- [`Components.java`](../../platforms/android/rnkit-android-sdk/java/dev/rnkit/Components.java)는 모든 앱에서 같습니다. 그 폴더를 호스트의 Java 소스에 추가하세요. Rust가 적지 않은 이름은 앱의 클래스로 남으므로 Kotlin과 Rust의 구성 요소가 한 매니페스트에 함께 있을 수 있습니다.
- Android에는 API 레벨 28부터 이 팩토리가 있습니다. API 레벨 26과 27에서는 Rust만 답하는 이름이 시작되지 않습니다.
- 레이아웃 파일에 적은 뷰와 `Application` 객체는 여전히 앱의 클래스로 만듭니다.

%%code 5%%

세 번째 명령은 빌드하는 컴퓨터의 Java VM에서 `-Xcheck:jni`로 `java.*` 바인딩을 실행합니다. Rust가 상속한 클래스와 `components!` 매크로도 들어 있습니다. JDK가 없으면 그렇다고 알리고 통과합니다. 마지막 명령은 크레이트를 다시 생성해 저장소의 것과 비교합니다. 두 번 생성해도 바이트가 같고, 앞서 만든 표가 없어도 이름이 같습니다.

## AndroidX와 Material

선택해서 쓰는 [rnkit-android-libraries](../../platforms/android/rnkit-android-libraries) 크레이트는 플랫폼과 같은 JNI 핸들을 씁니다. `androidx-core-graphics`나 `com-google-android-material-color`처럼 호출할 패키지의 Cargo 기능을 켜세요. 맞는 AAR이 Android 호스트에 있어야 합니다. 디버그 카운터는 `androidx.core:core:1.18.0`과 `com.google.android.material:material:1.13.0`으로 생성된 Rust 호출과 Kotlin 호출을 비교합니다. 디버그 매니페스트는 RNKit 구성 요소 팩토리를 고릅니다. 두 APK 모두 기록 예제에 쓸 AndroidX RecyclerView 1.3.2를 담고 있습니다. 선택 사항인 Material 바인딩 확인은 디버그 APK에서만 합니다.

생성기는 안에 든 `classes.jar`를 모두 읽고, 결과물의 버전을 확인하고, 합성된 클래스와 제한된 클래스를 빼고, 감싸는 클래스를 살펴보고, `@RequiresApi` 레벨을 기록합니다. 고정해 둔 공개 규칙으로 이 두 릴리스에서 찾은 숨은 Java 선언과 Kotlin 내부 진입점도 뺍니다. 두 의존성 가운데 하나를 올리기 전에 새 소스와 이 규칙을 대조하세요. [LibraryVisibility.java](../../tools/rnkit-codegen/scripts/LibraryVisibility.java)는 라이브러리를 실행하지 않고 `@hide`가 붙은 Java 선언을 나열합니다.

[라이브러리 표](../../platforms/android/rnkit-android-libraries/api.tsv)에는 타입 615개(Core 341개, Material 274개), 호출할 수 있거나 하위 클래스에서만 쓰는 멤버 7,129개, 인터페이스 구현 107개, Rust로 상속할 수 있는 클래스 198개가 있습니다. 패키지 기능 83개는 따로따로 켤 수 있습니다. 묶음 전체는 `androidx-core`나 `material`로 켜고, 메서드를 재정의하려면 해당 패키지와 함께 `extend`를 켜세요. 단독 JNI 호스트는 첫 콜백 전에 `activity.register_class_loader()`를 호출해야 합니다. 키트의 액티비티는 로더를 알아서 설치합니다.

- 상위 클래스를 일부만 아는 구체 클래스는 그 클래스가 선언한 재정의만 내놓습니다. `declared`로 표시된 55행이 이 규칙을 씁니다. 정의가 온전하지 않은 추상 상위 클래스와 숨은 클래스가 나오는 시그니처는 쓸 수 없습니다. 해결하지 못한 행마다 이유가 있습니다. final 클래스와 호출할 수 있는 생성자가 없는 클래스는 이 API로 상속할 수 없습니다.
- [해결된 의존성 계층](../../tools/rnkit-codegen/src/android/libraries/references.tsv)은 참조 타입 62개를 줍니다. MaterialButton에서 Button으로, 다시 View로 바꾸는 변환을 그대로 쓸 수 있게 합니다. 외부 라이브러리의 메서드 바인딩이 추가되지는 않습니다.
- 디버그 Android 호스트는 [ABI 목록](../../platforms/android/rnkit-android-libraries/abi.tsv)을 APK에 설치된 클래스와 비교합니다. API 36 휴대폰과 36.1 태블릿 에뮬레이터에서 멤버 디스크립터 7,129개를 모두 찾았고 대입 관계 829개를 확인했습니다. 따로 실행하는 테스트는 글자 방향, 색, Rust로 재정의한 Material 버튼, 타입이 지워진 슬라이더 콜백의 확인된 다운캐스트, 상위 클래스를 호출하는 AndroidX 풀을 다룹니다. 릴리스 APK에는 이 목록이 없습니다.
- 호스트의 의존성을 올릴 때는 실제 Gradle 런타임 클래스패스에서 참조 스냅샷을 다시 생성하세요. 저장소의 파일을 바꾸기 전에 달라진 곳을 살펴봅니다. 클래스패스 파일에는 로컬 경로가 있으며 `target` 아래에 있습니다.

%%code 6%%

%%code 7%%

## 다른 앱 안의 화면

`rust_native::android::open(root, 0, view)`는 Expo나 Kotlin처럼 키트로 만들지 않은 앱의 `FrameLayout`에 키트 화면을 넣고 키를 반환합니다. 뒤로 버튼은 `system_back(env, key)`로 넘기세요. 화면에서 돌아갈 곳이 있었는지 알려 줍니다. 뷰가 사라질 때는 `close(env, key)`를 호출합니다.

키트가 자기 앱에 추가하는 Kotlin 파일도 복사하세요. 파일을 고르거나 권한을 물으면 Activity에서 답을 받아야 하는데, 여기서 Activity는 다른 앱의 것입니다. 그래서 키트가 뷰 없는 프래그먼트 `dev.rnkit.RnkitResults`를 추가해 거기서 답을 받습니다. Activity에는 코드가 필요 없습니다.

패키지는 `rust_native::android::with_context(|context| ...)`로 시스템의 정보를 읽습니다. 첫 화면이 열리기 전이나 UI 스레드가 아닌 곳에서는 `None`으로 답합니다.

## 네이티브 의존성과 저장소

`rnkit check`와 `rnkit build`는 Android ABI마다 고른 NDK의 타깃별 C 컴파일러, C++ 컴파일러, archiver, ranlib을 설정합니다. `rnkit dev`에서 네이티브를 빌드할 때도 같습니다. 도구를 직접 정했다면 그대로 둡니다. CLI 밖에서 실행한 `cargo check`는 직접 준 환경을 씁니다. [다른 빌드 시스템을 위한 Android NDK 안내](https://developer.android.com/ndk/guides/other_build_systems)를 보세요.

Android 호스트는 애플리케이션 컨텍스트를 넘기고 `RnkitSecrets.kt` 확장을 알아서 담습니다. 공유 Rust 소스에서 [기기 저장소](../guide/device.md#native-storage)를 쓰세요.

이미 설치된 앱에 예전 데이터베이스 키가 있다면, 그 앱이 128비트 태그의 Android Keystore AES-GCM을 쓰고 Base64로 된 암호문과 IV를 SharedPreferences에 따로 저장했을 때만 다음을 켜세요.

%%code 8%%

`store.database_key(slot, true)`는 기존 데이터베이스의 키가 새 저장소에 없을 때만 값을 가져옵니다. 예전 키가 없거나 읽을 수 없으면 오류를 반환합니다. 원래 설정은 그대로 둡니다. 새 데이터베이스, 보통의 `get`과 `set`, 다른 운영 체제는 이 옵션을 무시합니다.
