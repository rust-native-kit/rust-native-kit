<!-- english: 6c07e18700e8 -->
# 크래시 리포트

사람들이 이미 쓰고 있는 앱에서 무엇이 잘못됐는지 알아냅니다. `rust-native-kit`의 기능에 `"crash"`를 추가하세요.

%%code 1%%

`send_report`는 직접 만드는 [API 함수](api-functions.md)입니다. 직접 보내지 않는 한 아무것도 기기 밖으로 나가지 않습니다. 리포트는 `forget`을 호출할 때까지 기기에 남고, 최근 20개만 보관합니다.

| | Rust의 패닉 | Rust 밖의 크래시 | 앱이 응답하지 않음 |
| --- | --- | --- | --- |
| iOS, macOS | 예 | 예, MetricKit에서 | 예 |
| Android | 예 | 예, Android 11부터 | 예, Android 11부터 |
| Windows | 예 | 아니요 | 아니요 |
| 웹 | 예 | 스크립트 오류 | 아니요 |

- `kind`는 `Panic`, `Native`, `Hang`, `Script` 가운데 하나입니다. 작업 하나만 실패하고 앱이 종료되지 않은 패닉도 기록합니다.
- 네이티브 크래시는 다음에 앱을 켤 때에야 시스템이 알려 주며, Apple의 리포트는 그보다 조금 늦을 수 있습니다. 잠시 뒤나 다음에 켤 때 `pending`을 다시 확인하세요.
- Android에서 앱을 끝낸 패닉은 Rust에서 한 번, 시스템에서 한 번, 모두 두 번 올 수 있습니다.
- 패닉 메시지에는 앱이 넣은 내용이 담길 수 있습니다. 개인 정보가 서버로 가지 않도록 앱의 패닉 문구를 살펴보고, 스토어의 개인정보 항목에 크래시 데이터를 적으세요.

## 트레이스 읽기

출시한 앱에는 함수 이름이 없습니다. 줄마다 파일과 그 안의 주소가 나옵니다.

%%code 2%%

같은 빌드의 심볼에서 주소를 찾습니다. Apple 시스템에서는 `atos -o App.app.dSYM/Contents/Resources/DWARF/App -arch arm64 -offset 0x1a2b3c`를, Android에서는 `llvm-symbolizer --obj=<unstripped library> 0x1a2b3c`를 쓰세요.
