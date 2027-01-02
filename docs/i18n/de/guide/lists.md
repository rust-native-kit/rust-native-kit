<!-- english: 8f861a645ebc -->
# Listen

Lange Listen, die ihre Leseposition behalten, während Zeilen dazukommen, verschwinden oder ihre Größe ändern.

[Das Verlaufsbeispiel](../../examples/counter/src/lib.rs) zeigt eine Liste mit 100.000 Nachrichten neben einem gebundenen Textfeld. Der Liste gehören die Einträge und ein Index aus eindeutigen `u64`-Schlüsseln. Jede Plattform fordert Zeilen erst an, wenn sie gebraucht werden. Lieferst du einen String oder einen statischen String-Slice, geht der Text direkt in ein wiederverwendetes natives Label. Für einen Baum aus interaktiven Steuerelementen lieferst du eine View. Der Renderer kann mehrmals laufen und darf die Daten der Liste beim Aufbau nicht ändern.

%%code 1%%

Für eingehende Nachrichten nimmst du `.follow_end(Follow::WhenAtEnd)`. Schickt jemand selbst einen Entwurf ab, zeigt `handle.append_with_follow([message], Follow::Always)?` ihn auch dann, wenn die Liste gerade mitten in der Unterhaltung steht. Der native Adapter bekommt eine einzige Einfügung samt Zielposition. Das nächste normale `append` folgt wieder der ursprünglichen Regel der Liste. `Follow::Never` hält die aktuelle Position und ist der Standard.

Der Viewport ist standardmäßig 300 × 192 logische Einheiten groß. Die Anfangsmaße setzt du mit `.min_width()` und `.min_height()`. Zeilen beginnen mit Höhe 48. Setz `.row_height(76)` zwischen `.key(...)` und `.render(...)`, um die Anfangshöhe vorhandener und eingefügter Einträge zu ändern. Mit `set_height(key, height)` reichst du eine Messung nach. Das Handle hält nur eine schwache Referenz. Sollen doppelte Schlüssel am Anfang als Fehler behandelt werden, nimm `try_render`.

| Aufgabe | Listen-Handle |
| --- | --- |
| Seiten nachladen | `prepend(items)`, `append(items)` |
| Eine selbst gesendete Nachricht in einem Listen-Update zeigen | `append_with_follow(items, Follow::Always)` |
| Neben einem Schlüssel einfügen | `insert_before(key, items)`, `insert_after(key, items)` |
| Einen vorhandenen Eintrag ändern | `replace(key, item)` mit demselben Schlüssel |
| Eine Zeile mit gemessener Höhe verschieben | `move_before(key, target)`, `move_after(key, target)` |
| Einen Eintrag entfernen oder die Liste leeren | `remove(key)` gibt das Element zurück, `clear()` verwirft alles |
| Springen | `scroll_to_start()`, `scroll_to_key(key)`, `scroll_to_end()` |

## Zum Neuladen ziehen

Mit `.refresh(refreshing, load)` kann man die Liste nach unten ziehen, wie bei einer [Scroll-View](scrolling.md#pull-to-load-again). Dann läuft `load`, und die Plattform zeigt ihre eigene Ladeanzeige, solange `refreshing` true ist.

%%code 2%%

Die Geste gibt es unter iOS und Android. Desktop und Browser haben keine und rufen `load` nie auf.

## Abschnitte

Eine Liste kann verschiedene Arten von Zeilen enthalten, jede mit eigener Höhe. Leg die Überschriften der Abschnitte in dieselben Daten wie die Zeilen und rendere jede Art auf ihre Weise.

%%code 3%%

Schlüssel müssen in der ganzen Liste eindeutig sein, auch die der Überschriften. `.into_node()` gibt beiden Arten von Zeilen denselben Typ. Eine Überschrift scrollt mit ihren Zeilen weg und bleibt nicht oben stehen.

Für Autoren eigener Listen-Adapter: `Change::Append.follow` enthält jetzt `Follow`. Verarbeite `Never`, `WhenAtEnd` und `Always` im selben Update, das die Zeilen anwendet. Für `WhenAtEnd` zählt die Position des Viewports vor dem Einfügen.

Eingefügtes behält die Reihenfolge des Iterators. Fehlt der Bezugsschlüssel oder ist ein neuer Schlüssel doppelt, scheitert die ganze Operation. Verschiebst du einen Eintrag an seine aktuelle Stelle, geht kein natives Update hinaus. Einfügen an einem der Enden benutzt die entsprechende Seitenoperation.

Standardmäßig bleiben der erste sichtbare Eintrag und die Position darin im Blick. Verschiebst du ihn, folgt ihm die Ansicht. Entfernst du ihn, rückt sein Nachfolger nach oben, soweit die Liste reicht. Mit `.preserve_scroll_position(false)` bleibt stattdessen die Scrollposition fest. Beim Anhängen folgt die Liste dem Ende nur, wenn du es eingeschaltet hast und der Viewport schon dort war. Länger lebende Änderungen gehören ins Modell, denn beim nativen Wiederverwenden kann der lokale Zustand einer Zelle verloren gehen. Siehe die [Bearbeitungsszenarien](../../scripts/layout/README.md#edit-rows-in-place).

| Ziel | Adapter | Beispiel oder Prüfung starten |
| --- | --- | --- |
| macOS | NSCollectionView in einer NSScrollView | `cargo run --locked -p counter-native --example appkit_history` |
| iOS und iPadOS | UICollectionView | Starte die beiliegende Xcode-App mit `-history`. Auch die Simulatorprobe `uikit_input` testet den Verlauf. |
| Android | AndroidX RecyclerView mit LinearLayoutManager | Starte CounterActivity mit `--es screen history` oder führ mit einem Debug-APK `python3 examples/counter/hosts/android/check.py emulator-5554 --history` aus. |
| Windows | WinUI ItemsRepeater in einem ScrollViewer | Starte das WinUI-Beispiel mit `--history --check` auf einem interaktiven Desktop. |
| Web | Scroll-Container des Browsers mit wiederverwendetem DOM-Ausschnitt | Öffne [den Verlaufs-Screen](http://127.0.0.1:4173/#history). Die Browsertests prüfen IME-Komposition und wiederholtes Aufräumen. |

Apple-Builds kompilieren den Swift-Adapter für Collections über Cargo. Das Android-Beispiel enthält in beiden Varianten den Kotlin-Adapter des Kits und RecyclerView. Windows installiert die C#-Factory für den Repeater auf dem Dispatcher, bevor der in Rust erzeugte Screen eingehängt wird. Diese Listen benutzen den Weg über native Views. Die alternativen Hosts mit gepackten Befehlen übertragen keine Rust-Closures für Zeilen.

Die gemeinsamen Verträge prüft `cargo test --locked -p rnkit-list`, die Datenoperationen in Rust misst `cargo run --locked --release -p rnkit-list --example measure`. Unter macOS vergleicht `RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` synchrone Label-Schreibzugriffe über das Handle mit direkten AppKit-Aufrufen. Beide Messungen lassen das aufgeschobene Zeichnen weg. Die Aktion Grow stellt eine verspätete Höhenänderung nach. Download und Dekodierung werden unter [Bilder aus dem Netz](images.md#network-images) geprüft. Frame-Zeiten auf dem Gerät sind noch ein eigenes Thema.

## Interaktive Zeilen

Das [Karten-Beispiel](../../examples/counter/src/lib.rs) baut eine wiederverwendbare Komponente aus zwei Labels und einem Button. Eine Zeile darf auch direkt einen Stack zurückgeben.

%%code 4%%

- Platzierung, Scrollen und Wiederverwendung steuert die Plattform. Für jede angeforderte Zelle hängt der Host einen eigenen Komponentenbaum ein. Zellen außerhalb des Viewports kann die Plattform im Cache behalten.
- Lokaler `state` und `updater()` enden, wenn die Zeile gelöst wird. Eine Auswahl, die bleiben soll, speicherst du am Screen unter dem stabilen Schlüssel des Elements. Ein Eintrag mit `model_by` lebt so lange wie die Wurzel, überleg dir das bei großen Feeds also gut. Für gemeinsame Werte, die mit dem letzten Nutzer verschwinden dürfen, nimmst du `scoped_model_by`.
- Ändern sich Felder oft, nimm reaktive Eigenschaften, denn sie aktualisieren die vorhandenen Steuerelemente. `handle.replace(key, value)` baut den Inhalt des Elements neu auf, falls es gerade existiert. Auch das Einfügen von Einträgen kann dazu führen, dass das OS sichtbare Zeilen neu anfordert. Die Zeilenhöhe ist explizit gesetzt. Ändert sich die gemessene Größe des Inhalts, ruf `set_height` auf.
- Das Beispiel startest du mit `RNKIT_CARDS=1 cargo run --locked -p counter-native --example appkit_history`, unter iOS mit dem Startargument `-cards`, unter Android mit `--es screen cards`, unter WinUI mit `--cards --check` oder als [Web-Beispiel](http://127.0.0.1:4173/#cards). Die Android-Debug-Probe nimmt `--cards`.
- Lebensdauer, Zustand und Aufräumen prüft `cargo test --locked -p rust-native-kit --test rows`. Unter macOS misst `RNKIT_CARDS=1 RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` einen direkten Label-Schreibzugriff, eine Zustandsänderung und den Austausch einer ganzen Zeile. Das sind synchrone Kosten auf dem UI-Thread; Layout und Anzeige laufen zwischen den Batches.

## Eine Unterhaltung mit Bildern, Nachladen und Navigation

Die [Inbox](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) kommt mit einem einzigen Rust-Screen für die Unterhaltung, einen Archiv-Tab und typisierte Nachrichtendetails aus. Am Anfang gibt es 100.000 Zeilen und einen Entwurf. Eine verzögerte Anfrage stellt 100 Nachrichten voran und ändert die Quelle des ersten Vorschaubilds. Das Eingabefeld sollte dabei sein natives Objekt, die Einfügemarke und markierten Text behalten. Auch nach der Rückkehr aus den Details oder einem Tab-Wechsel sollten Entwurf und sichtbare Position gleich sein. Das Absenden fügt eine Nachricht hinzu und folgt dem Ende.

Die lokalen Testbilder liefert `python3 examples/counter/photos.py` auf dem Rechner, auf dem die App läuft. Das Beispiel speichert Nachrichten im Arbeitsspeicher, einen externen Chatdienst gibt es nicht.

| Plattform | Beispiel oder Prüfung starten |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_inbox` oder `sh examples/counter/hosts/macos/bundle.sh run --inbox` |
| iOS und iPadOS | Nimm das Startargument `-inbox`. Echte UI-Aktionen führt `testInbox` aus. Die separate Simulatorprobe `uikit_input` testet den markierten Bereich direkt. |
| Android | Nimm das Debug-APK, `adb -s emulator-5554 reverse tcp:18637 tcp:18637` und dann `python3 examples/counter/hosts/android/check.py emulator-5554 --inbox`. |
| Windows | Führ `Counter.exe --inbox --rust --check` in einer angemeldeten Desktop-Sitzung aus. |
| Web | Öffne `/#inbox` auf dem Beispielserver. Der Chromium-Test benutzt eigene Bildantworten und gibt das alte Foto erst frei, wenn das neue erschienen ist. |

Für einen erzeugten Host, das plattformübergreifende Szenario und das optimierte Android-APK gibt es die [eigenständige Testumgebung der Unterhaltung](../../scripts/inbox/README.md).

Die Android-Prüfung benutzt zwei Activities. Die normale nimmt Systemeingaben an. Die Debug-Probe steuert eine echte Editor-Verbindung mit einer einzigen Testquelle, damit die Systemtastatur nicht gleichzeitig denselben Bereich übernimmt. Die Windows-Prüfung deckt Fokus und Auswahl ab, simuliert aber kein Windows-IME.
