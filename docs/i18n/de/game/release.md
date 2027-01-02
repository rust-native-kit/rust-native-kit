<!-- english: ec291bbbf936 -->
# Spiel veröffentlichen

%%code 1%%

Für Windows baust du unter Windows, für iPhone und Mac auf einem Mac. `--target ios-sim` ist für den Simulator. `rnkit game doctor --target android` sagt dir, was noch fehlt, bevor du auf einen Build wartest.

## In game.json

%%code 2%%

- **icon** ist ein PNG mit 1024 × 1024 Pixeln ohne Transparenz.
- **build** muss bei jedem Upload in einen Store höher sein.
- **orientation** ist `landscape`, `portrait` oder `any`.
- **android** erzeugt ein Paket, das Käufe, Bestenlisten, Controller und Vibration nutzen kann. In neuen Projekten ist es schon da. Die Schlüssel sind dieselben wie bei [einer App](/start/settings).

Ein iPhone-Build enthält eine Datenschutzdatei, nach der keine Daten erhoben werden. Erhebt dein Spiel doch welche, leg eine eigene `PrivacyInfo.xcprivacy` ins Projekt.

## Käufe

Was du verkaufst, steht in einer Story-Datei. Die Namen sind die Produkt-IDs aus dem Store.

%%code 3%%

Das Paket, das mit den Stores spricht, ist unter [In-App-Käufe](/guide/store) beschrieben. So behandelst du jeden eingehenden Kauf:

1. Ist er `pending`, warte noch.
2. Ruf `progress.deliver(&book.story, &purchase.product, &purchase.id)` auf. Jeder Kauf wird damit nur einmal gutgeschrieben, auch wenn der Store ihn zweimal meldet.
3. Speichere. Erst danach bestätigst du dem Store den Kauf mit `finish`, oder mit `consume`, wenn man das Produkt mehrmals kaufen kann.

Teure Käufe solltest du auf einem eigenen Server prüfen.

## Bestenlisten

Game Center und Google Play Games sind unter [Bestenlisten und Erfolge](/guide/scores) beschrieben.

## Was schon getestet ist

| | Stand |
| --- | --- |
| Mac (Apple Silicon) | Spiele, Studio, Pakete |
| Windows mit Direct3D 12 | Spiele, Studio, Pakete |
| iPhone 17 | Spiele, eigenständig und in einer App, mit 60 und 120 FPS |
| Android | Nur im Emulator, noch nicht auf einem Telefon |
| Linux | Server und Werkzeuge. Kein Paket für Spieler. |
| Web | Nicht unterstützt |

Einiges ist geschrieben und kompiliert, wurde aber noch nicht unter echten Bedingungen getestet: die Vibration von Controllern sowie Käufe und Bestenlisten eines Spiels im Store. Ein Paket für Werbung gibt es noch nicht.

Ein Problem ist offen: Im Januar 2027 hat sich das iPhone bei stundenlangen Tests einmal von selbst neu gestartet. Die Ursache ist unbekannt, seitdem ist es nicht wieder passiert.

Die Engine ist jung. Namen in der Rust-API können sich noch ändern; wann das passiert, steht im [Changelog](https://github.com/rust-native-kit/rust-native-kit/blob/main/CHANGELOG.md).
