<!-- english: 6a80d11d9462 -->
# Push-Mitteilungen

Dein Server schickt eine Nachricht über den Dienst der jeweiligen Plattform, und ein Tipp darauf öffnet einen Screen der App. Das Paket `rnkit-push` besorgt das Token, das dein Server braucht, meldet Nachrichten, während die App läuft, und gibt den Link einer angetippten Nachricht wie jeden anderen an die App weiter.

| Plattform | Dienst | Was das Token enthält |
| --- | --- | --- |
| iOS, macOS | Apple Push Notification service | Ein Geräte-Token und die Angabe, ob es zur Sandbox gehört |
| Android | Firebase Cloud Messaging | Die Firebase-Installations-ID |
| Windows | Windows Push Notification Services | Eine Kanaladresse. Nur für ein MSIX mit einer Identität aus dem Partner Center |
| Web | Web Push | Ein Abonnement des Browsers |

Plant das Gerät eine Mitteilung selbst, brauchst du kein Paket. Siehe [`device::Notice`](./device.md).

## Einrichten

%%code 1%%

- **iOS**: `push = true` ergänzt die Push-Capability. Schalte im Apple-Entwicklerportal Push Notifications für die Kennung ein und leg einen APNs-Schlüssel an, mit dem dein Server signiert. `rnkit build ios --signed` benutzt für App Store, Ad hoc und Enterprise den Produktivdienst, jeder andere Build die Sandbox. Selbst bestimmen kannst du das mit `"aps-environment"` unter `[package.metadata.rnkit.ios.entitlements]`.
- **macOS**: Eine App, die Push ohne Profil beansprucht, startet macOS nicht. Entwicklungs-Builds antworten deshalb mit einem Fehler von Apple. Für `rnkit build macos --signed` legst du ein Developer-ID-Profil mit Push-Mitteilungen an und setzt `profile = "Notes.provisionprofile"` unter `[package.metadata.rnkit.macos]`.
- **Android**: Leg in der Firebase-Konsole eine App mit deiner Kennung an und lade `google-services.json` herunter. Der Build liest den Eintrag mit der Kennung der App. Eine Datei reicht also für jede [Umgebung](../start/settings.md), die du dort angelegt hast. Geräte brauchen die Google Play-Dienste.
- **Windows**: Reserviere die App im Partner Center und setz `identity`, `publisher` und `publisher_name` unter `[package.metadata.rnkit.windows]`. Stammt ein Build nicht aus einem MSIX mit dieser Identität, antwortet er mit `PushError::Unsupported`. Microsoft beschreibt diesen Kanal für UWP-Apps und empfiehlt für Desktop-Apps den Notification Manager des Windows App SDK. Der funktioniert aber nicht in jeder eigenständigen App, und genau solche baut das Kit.
- **Web**: Erzeug mit deiner Web-Push-Bibliothek ein VAPID-Schlüsselpaar und trag den öffentlichen Schlüssel in `PUSH_WEB_KEY` ein. Der private bleibt auf deinem Server. Push braucht `https` oder `localhost`. Auf einem iPhone muss die App zuerst zum Home-Bildschirm hinzugefügt werden.

## Das Token holen

%%code 2%%

`register` fragt nach der Berechtigung, ruf es beim ersten Mal also aus einem Button auf. Danach rufst du es bei jedem Start auf und schickst das Token erneut an deinen Server, denn ein Dienst kann es austauschen. `Token` wird zu JSON mit dem Namen seines Dienstes serialisiert:

%%code 3%%

`unregister` beendet Nachrichten an dieses Gerät, etwa nach dem Abmelden. `show_while_open(false)` blendet Nachrichten bei geöffneter App aus und meldet sie nur, zum Beispiel für die Unterhaltung, die gerade zu sehen ist. Ein Browser zeigt sie trotzdem an.

## Eine Nachricht senden

Schreib die Adresse eines Screens in `link`. Ein Tipp öffnet die App dann genau dort, über [`on_open_url` und die Routen](./navigation.md), die auch andere Links benutzen. Nimm eines der `schemes` oder eine der `domains` der App.

**APNs**: Sende per POST an `api.push.apple.com`, oder an `api.sandbox.push.apple.com`, wenn `sandbox` true ist. Das Topic ist die Kennung der App. `link` steht neben `aps`.

%%code 4%%

**FCM**: Nimm die HTTP-v1-API mit der Installations-ID als `fid`. Sende nur `data`. Die App zeigt die Nachricht dann selbst an, mit ihrem eigenen Icon und immer gleich, egal ob sie offen oder geschlossen ist.

%%code 5%%

Gibt es einen Teil `notification`, zeigt Firebase die Nachricht, wenn die App geschlossen ist. Der Link aus `data` funktioniert trotzdem. Setz `android.notification.icon` auf `rnkit_notification`, damit das einfarbige Icon der App erscheint.

**WNS**: Sende den Toast per POST mit dem Header `X-WNS-Type: wns/toast` an den Kanal. Windows öffnet den Link selbst, deshalb muss er eines der `schemes` der App benutzen.

%%code 6%%

**Web Push**: Verschlüssle dieses JSON mit deiner Bibliothek. `link` ist eine Adresse derselben Website. `tag` ersetzt eine frühere Nachricht mit demselben Tag.

%%code 7%%

Jeder weitere Text neben `link` bei Apple und Android oder unter `data` im Web kommt in `message.data` an. Titel und Text kann der Dienst, der sie überträgt, mitlesen. Lass also weg, was privat bleiben soll.

## Nicht enthalten

- Nachrichten, die eine geschlossene App wecken, ohne etwas anzuzeigen. Ist die App geschlossen, führt Android für eine Nachricht keinen Rust-Code von dir aus.
- Bilder, Buttons und Antworten in einer Mitteilung.
- `Event::Message` für eine Nachricht, die das System angezeigt hat, während die App im Hintergrund war.
