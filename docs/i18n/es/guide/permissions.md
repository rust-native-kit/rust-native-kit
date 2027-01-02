<!-- english: 3cb9396f8adc -->
# Permisos y ajustes de la app

Todo lo que necesita un plist, un archivo de entitlements o un manifiesto de Android va en `Cargo.toml`.

## Permisos habituales

Una línea vale para todas las plataformas. El texto es el motivo que muestran las plataformas de Apple junto a la pregunta.

%%code 1%%

| Nombre | Apple | Android |
| --- | --- | --- |
| `camera` | cámara | `CAMERA` |
| `microphone` | micrófono | `RECORD_AUDIO` |
| `speech` | reconocimiento de voz | `RECORD_AUDIO` |
| `photos` | fototeca | `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO` |
| `photos_add` | añadir a la fototeca | `WRITE_EXTERNAL_STORAGE` hasta la API 28 |
| `music` | Apple Music | `READ_MEDIA_AUDIO` |
| `location` | mientras se usa la app | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` |
| `location_always` | siempre | además, `ACCESS_BACKGROUND_LOCATION` |
| `contacts` | contactos | `READ_CONTACTS` |
| `calendar` | calendarios | `READ_CALENDAR`, `WRITE_CALENDAR` |
| `reminders` | recordatorios | |
| `motion` | movimiento y actividad física | `ACTIVITY_RECOGNITION` |
| `bluetooth` | Bluetooth | `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT` |
| `nfc` | NFC | `NFC` |
| `local_network` | red local | `NEARBY_WIFI_DEVICES` |
| `tracking` | seguimiento | `AD_ID` |
| `biometrics` | Face ID | `USE_BIOMETRIC` |
| `notifications` | se pide durante la ejecución | `POST_NOTIFICATIONS` |
| `scheduled_notifications` | se pide durante la ejecución | `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED` |
| `push` | se pide durante la ejecución, añade la capacidad | `POST_NOTIFICATIONS` |
| `connection` | | `ACCESS_NETWORK_STATE` |
| `internet` | | `INTERNET` |
| `vibration` | | `VIBRATE` |

El código de `device::take_photo`, `device::locate` y `device::authenticate` solo está en una app de Apple cuando se indican `camera`, `location` o `biometrics`. Lo mismo vale para preguntar por `microphone` y `photos`.

Android niega la red a una app sin `internet`. Por eso `rnkit init` y `rnkit target add android` escriben `internet = true`. Quita la línea si tu app nunca se conecta.

## Todo lo demás

Para una entrada que no está en la tabla, usa el nombre que le da la plataforma. El kit la pasa sin necesidad de conocerla, así que una entrada que Apple o Google añadan más adelante funciona desde el primer momento.

%%code 2%%

- Una lista, una tabla, un número o un booleano se convierten en el tipo correspondiente del plist.
- `manifest_xml` y `application_xml` aceptan XML para servicios, receivers, providers y queries.
- `rnkit dev ios` y `rnkit run ios` firman con los entitlements que permite tu perfil e indican los que no.
- `ios.settings` se aplica a las compilaciones hechas con `rnkit`. Si archivas en Xcode, define allí también la versión.
- La [versión](../start/settings.md#identifier-and-version) y los [enlaces web](../start/settings.md#web-links) tienen sus propios ajustes.
- Los archivos de `hosts` siguen funcionando. Un atributo de `Cargo.toml` tiene prioridad sobre el mismo atributo en el manifiesto del host.
