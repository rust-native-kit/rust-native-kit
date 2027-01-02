<!-- english: d77e4cacef45 -->
# 인앱 결제

`rnkit-store` 패키지는 플랫폼의 스토어로 상품과 구독을 판매합니다. iOS와 macOS에서는 StoreKit 2, Android에서는 Google Play Billing, Windows에서는 Microsoft Store입니다. 웹에는 이런 스토어가 없어 모든 호출이 `StoreError::Unsupported`로 답합니다. macOS 12 이전에서도 같습니다.

## 준비하기

%%code 1%%

App Store Connect, Play Console, Partner Center에서 상품을 만듭니다. 그 전에 유료 앱 계약에 서명하세요. 서명하지 않으면 스토어가 상품을 반환하지 않습니다.

- **iOS, macOS**: 식별자에서 In-App Purchase를 켭니다. 샌드박스 계정이나 TestFlight로 테스트하세요.
- **Android**: 서명한 빌드를 테스트 트랙에 한 번 올리고, 자신을 라이선스 테스터로 추가합니다. 결제 권한은 패키지에 들어 있습니다.
- **Windows**: 앱을 스토어에서 MSIX로 받아야 합니다. 상품은 Store ID로 지정합니다.

## 상품 보여 주고 사기

%%code 2%%

`product.price`는 그대로 보여 주세요. 통화는 스토어가 이미 맞춰 두었습니다. Google Play의 구독에는 기본 요금제가 여러 개 있을 수 있고 `product.offers`에 들어 있습니다. 그중 하나의 토큰을 `Order::offer`에 넘기세요.

`account`는 결제를 서비스의 계정과 잇습니다. 서버가 계정마다 보관하는 무작위 UUID를 쓰세요. Apple은 UUID만 받습니다.

## 나중에 들어오는 결제 받기

갱신, 다른 기기에서 한 결제, 아직 끝나지 않았던 결제는 나중에 옵니다. 앱의 첫 화면에서부터 받도록 하세요.

%%code 3%%

`purchase`가 반환한 뒤에도 같은 결제가 여러 번 올 수 있습니다. 서버에서 두 번째부터는 새 결제로 처리하지 않게 하세요.

## 모든 결제 마무리하기

구매한 것을 사용자에게 지급한 다음 `finish`를 호출하고, 코인처럼 써서 없어지는 것에는 `consume`을 호출합니다. 둘 다 호출하지 않으면 Google Play가 사흘 뒤에 환불합니다. 그때까지는 앱을 켤 때마다 `listen`과 `purchases`로 결제가 다시 오므로, 도중에 앱이 죽어도 잃어버리지 않습니다.

`purchases`는 사용자가 지금 가지고 있는 것을 반환합니다. 앱에 `restore`를 호출하는 "구매 복원" 버튼을 넣으세요. Apple이 요구하며, 누르면 로그인 창이 나옵니다.

## 서버에서 영수증 검증하기

앱은 사용자의 기기에서 변조될 수 있습니다. 앱 안에서 받은 스토어의 답은 화면을 그리기에는 충분하지만, 실제로 돈이 드는 것을 내주기에는 부족합니다. `purchase.proof`를 서버로 보내 서버가 판단하게 하세요.

| `store` | 서버가 하는 일 |
| --- | --- |
| `app_store` | Apple의 App Store Server Library로 `jws`의 서명을 Apple 루트 인증서까지 확인합니다. 번들 식별자, 상품, `appAccountToken`을 비교합니다 |
| `google_play` | Google Play Developer API에 `token`을 묻고 상품과 계정을 비교합니다. `signature`는 앱의 키로 `purchase`에 서명한 것입니다 |
| Microsoft | 결제에 영수증이 없습니다. 서버의 티켓을 `microsoft_store_key`에 넘기고, 반환받은 키로 Microsoft Store에 묻습니다 |

영수증 하나로 계정 두 개가 열리지 않도록 거래를 모두 저장해 두세요. 구독은 앱이 닫혀 있는 동안에도 끝나거나, 환불되거나, 유예 기간에 들어갑니다. 서버가 App Store Server Notifications와 Google Play의 실시간 알림을 받게 하세요.

## 들어 있지 않은 것

Google Play에서 구독을 다른 구독으로 바꾸기, 서버가 서명하는 프로모션 혜택, 환불 요청, 스토어 밖의 결제.
