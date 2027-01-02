<!-- english: 3cb9396f8adc -->
# Berechtigungen und App-Einstellungen

Alles, was in eine plist, eine Entitlements-Datei oder ein Android-Manifest gehört, steht in `Cargo.toml`.

## Häufige Berechtigungen

Eine Zeile gilt für alle Plattformen. Der Text ist die Begründung, die Apple-Plattformen zusammen mit der Frage zeigen.

%%code 1%%

| Name | Apple | Android |
| --- | --- | --- |
| `camera` | Kamera | `CAMERA` |
| `microphone` | Mikrofon | `RECORD_AUDIO` |
| `speech` | Spracherkennung | `RECORD_AUDIO` |
| `photos` | Fotomediathek | `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO` |
| `photos_add` | zur Fotomediathek hinzufügen | `WRITE_EXTERNAL_STORAGE` bis API 28 |
| `music` | Apple Music | `READ_MEDIA_AUDIO` |
| `location` | während die App benutzt wird | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` |
| `location_always` | immer | zusätzlich `ACCESS_BACKGROUND_LOCATION` |
| `contacts` | Kontakte | `READ_CONTACTS` |
| `calendar` | Kalender | `READ_CALENDAR`, `WRITE_CALENDAR` |
| `reminders` | Erinnerungen | |
| `motion` | Bewegung und Fitness | `ACTIVITY_RECOGNITION` |
| `bluetooth` | Bluetooth | `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT` |
| `nfc` | NFC | `NFC` |
| `local_network` | lokales Netzwerk | `NEARBY_WIFI_DEVICES` |
| `tracking` | Tracking | `AD_ID` |
| `biometrics` | Face ID | `USE_BIOMETRIC` |
| `notifications` | wird zur Laufzeit gefragt | `POST_NOTIFICATIONS` |
| `scheduled_notifications` | wird zur Laufzeit gefragt | `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED` |
| `push` | wird zur Laufzeit gefragt, ergänzt die Capability | `POST_NOTIFICATIONS` |
| `connection` | | `ACCESS_NETWORK_STATE` |
| `internet` | | `INTERNET` |
| `vibration` | | `VIBRATE` |

Der Code hinter `device::take_photo`, `device::locate` und `device::authenticate` ist nur dann in einer Apple-App, wenn `camera`, `location` oder `biometrics` eingetragen ist. Dasselbe gilt für die Abfrage von `microphone` und `photos`.

Ohne `internet` verweigert Android einer App das Netzwerk. Deshalb schreiben `rnkit init` und `rnkit target add android` die Zeile `internet = true`. Geht deine App nie online, nimm sie heraus.

## Alles andere

Steht ein Eintrag nicht in der Tabelle, nimm den Namen der Plattform. Das Kit reicht ihn weiter, ohne ihn zu kennen. So funktioniert auch sofort, was Apple oder Google später ergänzen.

%%code 2%%

- Listen, Tabellen, Zahlen und Booleans werden in der plist zum passenden Typ.
- `manifest_xml` und `application_xml` nehmen XML für Services, Receiver, Provider und Queries.
- `rnkit dev ios` und `rnkit run ios` signieren mit den Entitlements, die dein Profil erlaubt, und nennen die übrigen.
- `ios.settings` gilt für Builds über `rnkit`. Archivierst du in Xcode, setz die Version auch dort.
- [Version](../start/settings.md#identifier-and-version) und [Weblinks](../start/settings.md#web-links) haben eigene Einstellungen.
- Die Dateien unter `hosts` funktionieren weiterhin. Ein Attribut in `Cargo.toml` hat Vorrang vor demselben im Manifest des Hosts.
