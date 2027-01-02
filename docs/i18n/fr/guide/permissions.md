<!-- english: 3cb9396f8adc -->
# Autorisations et réglages de l’app

Tout ce que demandent un plist, un fichier d’entitlements ou un manifeste Android se met dans `Cargo.toml`.

## Autorisations courantes

Une ligne couvre toutes les plateformes. Le texte est la raison que les plateformes Apple affichent avec la question.

%%code 1%%

| Nom | Apple | Android |
| --- | --- | --- |
| `camera` | appareil photo | `CAMERA` |
| `microphone` | microphone | `RECORD_AUDIO` |
| `speech` | reconnaissance vocale | `RECORD_AUDIO` |
| `photos` | photothèque | `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO` |
| `photos_add` | ajout à la photothèque | `WRITE_EXTERNAL_STORAGE` jusqu’à l’API 28 |
| `music` | Apple Music | `READ_MEDIA_AUDIO` |
| `location` | pendant l’utilisation de l’app | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` |
| `location_always` | toujours | aussi `ACCESS_BACKGROUND_LOCATION` |
| `contacts` | contacts | `READ_CONTACTS` |
| `calendar` | calendriers | `READ_CALENDAR`, `WRITE_CALENDAR` |
| `reminders` | rappels | |
| `motion` | mouvements et forme | `ACTIVITY_RECOGNITION` |
| `bluetooth` | Bluetooth | `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT` |
| `nfc` | NFC | `NFC` |
| `local_network` | réseau local | `NEARBY_WIFI_DEVICES` |
| `tracking` | suivi | `AD_ID` |
| `biometrics` | Face ID | `USE_BIOMETRIC` |
| `notifications` | demandé à l’exécution | `POST_NOTIFICATIONS` |
| `scheduled_notifications` | demandé à l’exécution | `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED` |
| `push` | demandé à l’exécution, ajoute la capacité | `POST_NOTIFICATIONS` |
| `connection` | | `ACCESS_NETWORK_STATE` |
| `internet` | | `INTERNET` |
| `vibration` | | `VIBRATE` |

Le code derrière `device::take_photo`, `device::locate` et `device::authenticate` n’est présent dans une app Apple que si `camera`, `location` ou `biometrics` est déclaré. Il en va de même pour demander l’accès à `microphone` et à `photos`.

Android refuse le réseau à une app sans `internet`. C’est pourquoi `rnkit init` et `rnkit target add android` écrivent `internet = true`. Retirez la ligne d’une app qui ne va jamais en ligne.

## Tout le reste

Pour une entrée absente du tableau, utilisez le nom que lui donne la plateforme. Le kit la transmet sans la connaître : une entrée qu’Apple ou Google ajoutera plus tard fonctionnera donc tout de suite.

%%code 2%%

- Une liste, une table, un nombre ou un booléen prend le type correspondant dans le plist.
- `manifest_xml` et `application_xml` acceptent du XML pour les services, les receivers, les providers et les queries.
- `rnkit dev ios` et `rnkit run ios` signent avec les entitlements que votre profil autorise et nomment ceux qu’il refuse.
- `ios.settings` s’applique aux builds faits avec `rnkit`. Si vous archivez dans Xcode, définissez-y aussi la version.
- La [version](../start/settings.md#identifier-and-version) et les [liens web](../start/settings.md#web-links) ont leurs propres réglages.
- Les fichiers sous `hosts` fonctionnent toujours. Un attribut de `Cargo.toml` l’emporte sur le même attribut dans le manifeste de l’hôte.
