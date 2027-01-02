<!-- english: c92bd4926c8a -->
# Bilder

Bilder aus dem App-Bundle und aus dem Netz.

Öffentliche Ressourcen deklarierst du unter `[package.metadata.rnkit.app]` in der Cargo.toml der App. Die Pfade gelten relativ zum Wurzelordner der App.

%%code 1%%

%%code 2%%

Achte an beiden Stellen auf dieselbe Schreibweise, Groß- und Kleinschreibung und auf normale Schrägstriche. Die Pfade müssen unter `assets/` liegen. Der Build lehnt versteckte Bestandteile, Symlinks, doppelte Ausgaben und Dateien über 16 MiB ab. Er prüft die Signaturen von PNG, JPEG, GIF und WebP; dekodiert wird auf dem Host. Auf allen Plattformen sicher sind unbewegte PNG- und JPEG-Bilder. Eine richtige Signatur garantiert noch kein gültiges Bild. Fehlt eine Ressource oder ist sie nicht lesbar, bleibt der reservierte Rahmen leer.

RNKit kopiert die aufgelisteten Dateien unter portablen Namen nach `rnkit-images/`. Die Bildkomponente dekodiert erst bei Bedarf und teilt dekodierte Einträge, bis sie verdrängt werden, der Speicher knapp wird oder du den Cache leerst. Native Apps lesen die mitgelieferten Ressourcen ohne Netzwerkberechtigung. Im Web bleiben Bilder vom Wasm getrennt. Liefere die ganze Website samt `rnkit-images/` von einem Ursprung aus. Der Name einer Ressource ergibt sich aus ihrem Pfad. Tauschst du den Inhalt unter demselben Pfad aus, lass die Datei neu validieren oder nimm einen Dateinamen mit Version. Beim ersten Zugriff muss der Browser das Bild von der Website laden können.

Wie du ein Release untersuchst und denselben Screen auf mehreren Hosts testest, zeigt die [Offline-Prüfung für Bilder](../../scripts/pictures/README.md).

## Bilder in einem Paket

Ein Bibliothekspaket kann eigene Bilder mitbringen. Jede App, die davon abhängt, nimmt sie ohne Kopieren auf. Trag sie in der Cargo.toml des Pakets ein, aber nicht unter `app`:

%%code 3%%

Im Code des Pakets sprichst du sie mit `asset!` an. Das Makro zeigt auf den `assets/`-Ordner des Pakets, gleiche Pfade in der App oder in anderen Paketen führen also nie zu Konflikten.

%%code 4%%

Der Build folgt den normalen Abhängigkeiten der App, auch zu Paketen von crates.io, und prüft deren Bilder genauso wie die der App. `assets/` muss mit veröffentlicht werden. Cargo nimmt den Ordner auf, sofern `include` oder `exclude` ihn nicht ausschließt. Im Code der App selbst bleibst du bei `image("assets/...")`.

## Bilder aus dem Netz

%%code 5%%

Ein Bild reserviert standardmäßig einen Rahmen von 48 × 48. Für ein Quadrat nimmst du `.size(40)`. `Cover` zentriert und beschneidet den Inhalt, `Contain` zeigt das ganze Bild. Mit `image(move || url.get())` und einem reaktiven String aktualisierst du das vorhandene Steuerelement. Ist ein Bild nicht verfügbar, bleibt der Rahmen leer. Trägt ein Bild Bedeutung, gib ihm ein Label für Screenreader.

## Während ein Bild lädt, und wenn es scheitert

`.on_load` sagt dir, ob das Bild angekommen ist (`true`) oder nicht geladen werden konnte (`false`), etwa weil das Netz fehlt, die Datei nicht existiert oder gar kein Bild ist. Was in der Zwischenzeit zu sehen ist, entscheidest du.

%%code 6%%

Der Handler wird für jede Quelle einmal aufgerufen, auch für ein schon geladenes Bild und für eines aus dem Bundle. Bei einer reaktiven Quelle setzt du deinen eigenen Zustand zurück, wenn du die Quelle änderst.

- Unter Android braucht eine App die Berechtigung für das Netzwerk: `internet = true` unter `[package.metadata.rnkit.permissions]` in Cargo.toml, siehe [Berechtigungen](permissions.md). In einer neuen App mit Android-Host steht die Zeile schon. Ohne sie scheitert jedes Bild aus dem Netz, und das Log nennt die fehlende Zeile.
- Gib für ein öffentliches, unveränderliches Bild eine absolute HTTPS-URL an. Zum Entwickeln geht auch HTTP auf `127.0.0.1` und `localhost`, wenn der Host es erlaubt. Der Browser unterstützt Blob-URLs und verlangt bei fremden Ursprüngen CORS. Eigene Anfrage-Header kennt diese API nicht. Für wechselnden Inhalt nimmst du URLs mit Version.
- Der [Rust-Pool](../../crates/rnkit-image/src/pool.rs) teilt laufende Downloads und Dekodierungen auf jedem UI-Thread nach URL, Zielgröße in Pixeln und Einpassung. Verschwindet die letzte Bindung, wird der Abbruch angefordert. Späte Ergebnisse können eine wiederverwendete Zelle nicht mehr ändern. Native Listen behalten eine Bindung manchmal für vorab geladene oder eben noch sichtbare Zeilen.
- Der Cache für dekodierte Bilder fasst pro UI-Thread standardmäßig bis zu 32 MiB und 256 Einträge. Für HTTP-Einträge gilt das explizite `max-age`, höchstens fünf Minuten; `private`, `no-cache` und `no-store` sind ausgeschlossen. Aktive Steuerelemente, temporäre Dekodierpuffer und der HTTP-Cache brauchen zusätzlichen Speicher. Auf Apple-Plattformen und Android ist ein HTTP-Festplattencache von 64 MiB eingerichtet, Windows und Browser benutzen den des Systems. Ob Bilder den nächsten Start überstehen, hängt von den Server-Headern und vom Host ab.
- Apple-Plattformen benutzen Thumbnails von ImageIO, Android ImageDecoder oder BitmapFactory mit Sampling, WinUI die Windows Imaging Component. Der Browser zeichnet ein asynchrones ImageBitmap in ein Canvas in Gerätegröße und gibt es danach frei. Dabei kann er die Quelle kurz in voller Auflösung dekodieren. Liefere bei großen Originalen also passende Vorschaubilder aus.
- Für eigene Android-Hosts nimmst du [RnkitImages.kt](../../platforms/android/rnkit-android/kotlin/dev/rnkit/RnkitImages.kt), `android.permission.INTERNET` und `com.squareup.okhttp3:okhttp:4.12.0` auf. Für einen eigenen WinUI-Host nimmst du [RnkitImage.cs](../../platforms/windows/rnkit-windows/RnkitImage.cs) und rufst vor dem Einhängen auf dem Dispatcher `RnkitImage.Install(module, window)` auf, für Listen zusätzlich `RnkitList.Install(module)`. Das Beispiel benutzt auf beiden Systemen den Weg über Rust-Steuerelemente.

Die Wiederverwendung steuerst du auf dem UI-Thread mit `rust_native::image_cache()`. `stats()` meldet dekodierte Bytes, Budget, Zahl der Einträge und laufende Anfragen. `set_budget(bytes)` verdrängt bei Bedarf sofort die am längsten nicht benutzten Vorschaubilder; null schaltet die Wiederverwendung ab. `clear()` behält das Budget. Anfragen, die vor dem Leeren begonnen haben, können eingehängte Views noch aktualisieren, füllen den Cache aber nicht wieder.

Mit der ersten Anfrage verbindet sich der Cache mit den [Speicherwarnungen von iOS](https://developer.apple.com/documentation/uikit/uiapplication/didreceivememorywarningnotification), den [Druck-Events von macOS](https://developer.apple.com/documentation/dispatch/dispatchsource/makememorypressuresource%28eventmask%3Aqueue%3A%29) oder den [Speicher-Callbacks von Android](https://developer.android.com/reference/android/content/ComponentCallbacks2). Warnung oder kritischer Druck unter macOS, eine Warnung unter iOS oder eine Android-App, die ihre UI verbirgt, geben wiederverwendbare Bilder frei. Aktive Views behalten ihre Bilder. Unter Windows und im Browser gibt es dieselben Funktionen zum Steuern von Hand.

`cargo test --locked -p rnkit-image` führt die [Pool- und Frame-Tests](../../crates/rnkit-image/tests/pipeline.rs) aus. Für das [Beispiel mit 100.000 Zeilen](../../examples/counter/src/lib.rs) startest du `python3 examples/counter/photos.py` auf dem Rechner, auf den die Loopback-Adresse der App zeigt. Es liefert auf Port 18637 sechzehn erzeugte PNGs aus und verzögert das erste absichtlich. Je zwei benachbarte Zeilen teilen sich eine URL. Swap ändert nur das erste Bild. Mid, End und Back testen die Wiederverwendung.

| Host | So startest du mit laufendem Testserver |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_history` |
| iOS-Simulator | Starte Counter mit dem Xcode-Argument `-photos`. |
| Android Debug | Führ `adb -s emulator-5554 reverse tcp:18637 tcp:18637` aus, dann `python3 examples/counter/hosts/android/check.py emulator-5554 --photos`. Zum Ausprobieren von Hand startest du CounterActivity mit `--es screen photos`. Entfern die Zuordnung nach dem Test mit `adb -s emulator-5554 reverse --remove tcp:18637`. Nur das Debug-Beispiel erlaubt HTTP zu 127.0.0.1. |
| Windows | Starte das WinUI-Beispiel mit `--photos --check` in einer interaktiven Desktop-Sitzung. |
| Web | Öffne nach dem [Browser-Build](../counter.md#browser) [den Foto-Screen](http://127.0.0.1:4173/#photos). Die Chromium-Tests starten einen eigenen HTTP-Testserver und prüfen Dekodierung, geteilte Anfragen, Abbruch und wiederverwendete Zeilen mit 50.000 verschiedenen URLs. |

Die [Performance-Messungen der Fotoliste](../../examples/counter/bench/README.md) vergleichen Öffnen, Scrollen und Schließen derselben Liste mit direktem Plattformcode.
