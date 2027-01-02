<!-- english: c8a63d64376b -->
# Windows 바인딩

WinUI 3과 Windows App SDK를 Rust에서 호출합니다.

`platforms/windows/rnkit-windows-sdk`는 `tools/rnkit-codegen`이 Windows App SDK 1.8의 메타데이터로 생성하며, WinUI 3과 WebView2도 들어 있습니다. 코드에서 쓸 수 있는 선언 20,506개를 모두 바인딩합니다. 클래스 1,346개, 인터페이스 2,719개, 델리게이트 59개, 열거형 441개, 구조체 29개와 그 생성자, 메서드, 필드입니다. 20,563개 가운데 나머지 57개는 어노테이션과 버전 표시입니다. 모든 선언의 Rust 이름과 필요한 기능은 [`api.tsv`](../../platforms/windows/rnkit-windows-sdk/api.tsv)에 있습니다.

메서드의 키에는 선언한 인터페이스, 매개변수 타입, 반환 타입이 들어 있습니다. 색인으로는 `type`, `kind`, `key`를 함께 쓰세요. 프로젝션은 오버로드에 번호를 붙이기 전에 구현 인터페이스를 찾습니다. 대상이 모호한 메서드는 찾지 못한 것으로 알립니다.


- 코드는 Microsoft의 생성기 `windows-bindgen`에서 나오므로 타입과 호출이 `windows` 크레이트와 같습니다. `rnkit-codegen`은 메타데이터를 찾고, 그 생성기가 `Windows.*` 밖의 라이브러리에서 빠뜨리는 것(Cargo 기능과 조건 하나)을 추가하고, 결과를 메타데이터와 대조합니다.
- 시스템 자체, 곧 `Windows` 아래의 모든 네임스페이스는 `windows` 크레이트입니다. `rnkit_windows_sdk::Windows`가 바로 그 크레이트이므로, 여기 시그니처에 나오는 `Uri`나 `Color`는 앱에 이미 있는 타입과 같습니다. 그 크레이트에 없는 `Windows.UI.Xaml.Interop`만 생성합니다.
- 네임스페이스마다 Cargo 기능이 하나씩 있습니다. `Microsoft.UI.Xaml.Controls`는 `UI_Xaml_Controls`입니다. 기능을 켜면 상위 네임스페이스와, 타입들이 상속하는 네임스페이스도 함께 켜지므로 켜진 네임스페이스의 타입은 모두 있습니다. 메서드를 쓰려면 시그니처에 나오는 타입의 네임스페이스도 켜야 합니다.
- 기본 Windows 호스트는 필요한 컨트롤만 빌드합니다. `rust_native::windows::sdk`로 다른 메서드를 호출하려면 `rust-native-kit`의 `windows-controls` 기능을 켜세요. 네임스페이스를 직접 더 고르려면 같은 버전의 `rnkit-windows-sdk`에 의존하면서 공개된 Cargo 기능을 켭니다. Cargo가 요청을 합치므로 Rust 타입과 인터페이스 배치는 같습니다. `_rnkit_`로 시작하는 기능은 어댑터 전용입니다. [릴리스 빌드 측정](../benchmarks.md#windows-control-bindings)을 보세요.
- 이벤트는 클로저를 받아 `EventRevoker`를 반환하는 메서드입니다. 그 값을 드롭하면 핸들러가 떨어집니다. 메타데이터의 `remove_` 메서드 486개가 모두 이렇게 처리됩니다.
- Rust는 `_Impl` 트레이트와 `windows-core`의 `implement` 매크로로 열린 인터페이스 124개와 재정의할 수 있는 인터페이스 42개를 모두 구현할 수 있고, 델리게이트 59개를 모두 클로저로 만들 수 있습니다. 클래스를 상속할 때는 `compose`를 쓰며, SDK가 파생 클래스에 주는 생성자 365개 모두에 있습니다.
- Windows는 핸들러와 인터페이스를 구현한 타입을 어느 스레드에서든 호출할 수 있어야 한다고 요구합니다. 그래서 `windows-core`는 `Send`와 `Sync`를 요구합니다. 화면의 상태와 컨트롤에 대한 참조는 둘 다 아닙니다. `windows::on_event`는 그런 것을 담은 핸들러를 추가해 주고, 다른 곳에서는 `windows::Local`에 담으면 됩니다. `Local::try_get()`은 UI 스레드에서 `Rc` 가드를, 다른 곳에서는 `None`을 반환합니다. `get()`은 다른 스레드에서 패닉을 일으킵니다. 다른 스레드에서 놓은 것은 소유자가 다음에 접근할 때나 스레드가 끝날 때 정리합니다. Android의 로컬 콜백도 같은 저장소를 씁니다.

%%code 1%%

restore는 SDK 버전 하나의 패키지를 전용 폴더에 두고, 생성기가 그것을 읽습니다. 두 번째 명령은 생성하고, 세 번째는 다른 곳에 다시 생성해 모든 바이트를 저장소와 비교합니다. check는 어느 시스템에서든 기능 116개를 모두 1분쯤에 컴파일합니다. 다른 곳에서는 크레이트가 비어 있어서 Windows 타깃을 지정하며, 링크하지 않고 타입만 검사합니다. 마지막 명령은 Windows가 필요합니다. Windows App SDK 런타임 없이, Rust가 구현한 델리게이트와 인터페이스를 실행합니다. 두 테스트 모두 x64 Windows에서 통과했습니다. WinUI 호스트도 대화형 데스크톱에서 확인 세 가지를 모두 통과했습니다. 직접 만든 파생 클래스는 아직 따로 실행해 테스트해야 합니다.
