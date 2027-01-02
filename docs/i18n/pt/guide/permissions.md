<!-- english: 3cb9396f8adc -->
# Permissões e configurações do app

Tudo o que iria em um plist, em um arquivo de entitlements ou no manifesto do Android fica em `Cargo.toml`.

## Permissões comuns

Uma linha vale para todas as plataformas. O texto é a justificativa que as plataformas da Apple mostram ao pedir a permissão.

%%code 1%%

| Nome | Apple | Android |
| --- | --- | --- |
| `camera` | câmera | `CAMERA` |
| `microphone` | microfone | `RECORD_AUDIO` |
| `speech` | reconhecimento de fala | `RECORD_AUDIO` |
| `photos` | fototeca | `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO` |
| `photos_add` | adicionar à fototeca | `WRITE_EXTERNAL_STORAGE` até a API 28 |
| `music` | Apple Music | `READ_MEDIA_AUDIO` |
| `location` | enquanto o app está em uso | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` |
| `location_always` | sempre | também `ACCESS_BACKGROUND_LOCATION` |
| `contacts` | contatos | `READ_CONTACTS` |
| `calendar` | calendários | `READ_CALENDAR`, `WRITE_CALENDAR` |
| `reminders` | lembretes | |
| `motion` | movimento e atividade física | `ACTIVITY_RECOGNITION` |
| `bluetooth` | Bluetooth | `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT` |
| `nfc` | NFC | `NFC` |
| `local_network` | rede local | `NEARBY_WIFI_DEVICES` |
| `tracking` | rastreamento | `AD_ID` |
| `biometrics` | Face ID | `USE_BIOMETRIC` |
| `notifications` | pedida durante o uso | `POST_NOTIFICATIONS` |
| `scheduled_notifications` | pedida durante o uso | `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED` |
| `push` | pedida durante o uso, acrescenta a capability | `POST_NOTIFICATIONS` |
| `connection` | | `ACCESS_NETWORK_STATE` |
| `internet` | | `INTERNET` |
| `vibration` | | `VIBRATE` |

O código por trás de `device::take_photo`, `device::locate` e `device::authenticate` só entra em um app da Apple quando `camera`, `location` ou `biometrics` é declarada. O mesmo vale para perguntar sobre `microphone` e `photos`.

O Android nega a rede a um app sem `internet`. Por isso `rnkit init` e `rnkit target add android` escrevem `internet = true`. Se o app nunca usa a rede, tire essa linha.

## Outras permissões e configurações

Para uma entrada que não está na tabela, use o nome da própria plataforma. O kit a repassa sem precisar conhecê-la, então uma entrada que a Apple ou o Google acrescente depois funciona de imediato.

%%code 2%%

- Uma lista, tabela, número ou booleano vira o tipo correspondente no plist.
- `manifest_xml` e `application_xml` recebem XML para serviços, receivers, providers e queries.
- `rnkit dev ios` e `rnkit run ios` assinam com os entitlements que o seu perfil permite e informam os que ele não permite.
- `ios.settings` vale para builds feitos com `rnkit`. Defina a versão também no Xcode se for arquivar por lá.
- A [versão](../start/settings.md#identifier-and-version) e os [links da web](../start/settings.md#web-links) têm configurações próprias.
- Os arquivos em `hosts` continuam funcionando. Um atributo em `Cargo.toml` prevalece sobre o mesmo atributo no manifesto do host.
