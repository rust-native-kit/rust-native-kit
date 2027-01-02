<!-- english: 3cb9396f8adc -->
# Разрешения и настройки приложения

Всё, что нужно plist, файлу прав или манифесту Android, указывается в `Cargo.toml`.

## Частые разрешения

Одна строка действует для всех платформ. Текст — это причина, которую платформы Apple показывают вместе с вопросом.

%%code 1%%

| Имя | Apple | Android |
| --- | --- | --- |
| `camera` | камера | `CAMERA` |
| `microphone` | микрофон | `RECORD_AUDIO` |
| `speech` | распознавание речи | `RECORD_AUDIO` |
| `photos` | медиатека | `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO` |
| `photos_add` | добавление в медиатеку | `WRITE_EXTERNAL_STORAGE` до API 28 включительно |
| `music` | Apple Music | `READ_MEDIA_AUDIO` |
| `location` | при использовании приложения | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` |
| `location_always` | всегда | ещё и `ACCESS_BACKGROUND_LOCATION` |
| `contacts` | контакты | `READ_CONTACTS` |
| `calendar` | календари | `READ_CALENDAR`, `WRITE_CALENDAR` |
| `reminders` | напоминания | |
| `motion` | движение и фитнес | `ACTIVITY_RECOGNITION` |
| `bluetooth` | Bluetooth | `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT` |
| `nfc` | NFC | `NFC` |
| `local_network` | локальная сеть | `NEARBY_WIFI_DEVICES` |
| `tracking` | отслеживание | `AD_ID` |
| `biometrics` | Face ID | `USE_BIOMETRIC` |
| `notifications` | запрашивается во время работы | `POST_NOTIFICATIONS` |
| `scheduled_notifications` | запрашивается во время работы | `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED` |
| `push` | запрашивается во время работы, добавляет возможность push | `POST_NOTIFICATIONS` |
| `connection` | | `ACCESS_NETWORK_STATE` |
| `internet` | | `INTERNET` |
| `vibration` | | `VIBRATE` |

Код `device::take_photo`, `device::locate` и `device::authenticate` попадает в приложение Apple, только если указаны `camera`, `location` или `biometrics`. То же относится к запросам доступа к `microphone` и `photos`.

Без `internet` Android не пускает приложение в сеть, поэтому `rnkit init` и `rnkit target add android` записывают `internet = true`. Если приложение никогда не выходит в сеть, уберите эту строку.

## Всё остальное

Если записи нет в таблице, укажите её под именем самой платформы. Фреймворк передаст её как есть, поэтому всё, что Apple или Google добавят позже, заработает сразу.

%%code 2%%

- Список, таблица, число и логическое значение становятся в plist соответствующим типом.
- `manifest_xml` и `application_xml` принимают XML для сервисов, приёмников, провайдеров и запросов.
- `rnkit dev ios` и `rnkit run ios` подписывают приложение с теми правами, которые разрешает ваш профиль, и перечисляют остальные.
- `ios.settings` действует для сборок через `rnkit`. Если архивируете в Xcode, задайте версию и там.
- У [версии](../start/settings.md#identifier-and-version) и [веб-ссылок](../start/settings.md#web-links) есть отдельные настройки.
- Файлы в `hosts` по-прежнему работают. Атрибут из `Cargo.toml` важнее такого же в манифесте хоста.
