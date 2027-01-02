<!-- english: af0999648eee -->
# Zustand

Zustand, Memos, Effekte und gemeinsame Modelle. Eine Änderung aktualisiert nur die Eigenschaften, die den Wert lesen.

## Das Richtige wählen

`state(|| initial)` gehört zum aktuellen Screen oder zur aktuellen Komponente. Das Handle ist kopierbar, an seinen Thread gebunden und besitzt den Wert nicht. `.get()` klont den Wert, `.with(|v| ...)` leiht ihn kurz aus. Mit `.set(v)` ersetzt du ihn, `.set_if_changed(v)` überspringt gleiche Werte, und `.update(|v| ...)` ändert ihn direkt. Beende alle Borrows, bevor du schreibst. Für eine Antwort, die spät eintrifft, gibt es `.try_set(v)`.

Enthält ein Zustands- oder Memo-Handle schon genau den Wert, den eine Eigenschaft braucht, übergib es direkt. Beispiele sind `text(title)`, `.enabled(can_save)`, `.gap(spacing)`, `.foreground(accent)`, `.gradient(fill)`, `.text_style(font)`, `.opacity(alpha)` und `progress("Pages").value(count)`. Der Renderer verfolgt dabei dieselben Lesezugriffe wie bei einer Closure. Eine Closure nimmst du, wenn du formatieren oder an Ort und Stelle etwas entscheiden willst. Eingaben in beide Richtungen wie `text_field().value(draft)` brauchen einen beschreibbaren Zustand.

Teilen sich mehrere Screens eines Fensters Daten, nimm ein Modell. `#[model]` macht aus Feldern Zustands-Handles. `model::<T>()` liefert eine gemeinsame Standardinstanz, `model_by::<T>(key)` eine Instanz pro Schlüssel; beide bleiben, bis die Wurzel ersetzt wird. Ein vorübergehendes `scoped_model_by::<T>(key)` wird mit seinem letzten Nutzer freigegeben, sofern `model_by` es nicht festhält. Jeder Nutzer muss es selbst anfordern. Ein anderes Fenster hat seinen eigenen Speicher.

%%code 1%%

## Modellmethoden und geordnetes Speichern

Nimm für jedes unabhängige Stück Zustand ein eigenes Modell. Lesen kannst du es in einem Builder, einem Button-Handler, einer Eigenschaftsbindung oder einem UI-Task. RNKit sucht das Modell in dem Fenster, in dem der Callback entstanden ist. Worker und native Dienste bekommen eigene Daten übergeben. `scoped_model_by` gehört in den Builder, damit RNKit merkt, wann der letzte Nutzer verschwindet.

%%code 2%%

Ein gewöhnliches Feld wird zu einem `State<T>`. Mit `#[model(transient)]` bleibt ein Feld aus den Hot-Reload-Snapshots heraus. Für lokale Werte entspricht dem `transient_state(String::new)`. Beide behalten ihren Wert, solange ihr Besitzer eingehängt ist, und beginnen nach einem Wechsel der VM wieder mit dem Initialisierer.

Das optionale `#[model(handle)]` behält ein kopierbares Handle mit eigenem Zustand, initialisiert über `Default`. Liegt eine Queue in einem gemeinsamen Modell, kann sie fertig speichern, auch wenn ein untergeordnetes Sheet schon geschlossen ist. Soll das Schließen die Arbeit abbrechen, ruf `task_queue()` im Sheet selbst auf.

`push` führt Futures in der Reihenfolge aus, in der sie eingereicht wurden. `is_pending` verfolgt alles, was noch aussteht, und `clear` verwirft nur wartende Aufträge. Schlägt einer fehl, wird der Fehler vermerkt, und der nächste kann laufen. Könnte ein späteres Schreiben ein Leseergebnis veralten lassen, vergleich `revision()` vor und nach dem Lesen. Wird die Wurzel ersetzt, verschwindet die Queue. Ein externer Schreibvorgang, der schon abgeschickt ist, kann trotzdem wirksam werden.

## Berechnete Werte

Ein einzelner, billiger Ausdruck darf in der Closure der Eigenschaft stehen. Willst du eine Berechnung ohne Schreibzugriff zwischenspeichern, nimm `state.map(|value| ...)` für eine Eingabe und `memo(move || ...)` für mehrere. Beide liefern ein `Memo<T>` und verfolgen, welche Werte bei jeder Berechnung gelesen werden. `.map()` lässt sich an ein Memo anhängen. Die Closure bekommt eine Referenz, auch große Eingaben musst du also nicht klonen. Das Ergebnis muss ein eigener Wert sein und `PartialEq` implementieren.

Leg jedes Memo einmal im Builder eines Screens, einer Komponente oder eines Modells an. Es rechnet beim ersten Gebrauch und teilt das Ergebnis, bis sich eine Eingabe ändert. Auch wenn du noch im Eingabe-Handler liest, siehst du die neuesten Werte. Bleibt das Ergebnis gleich, kann ein Memo seine eigenen Abonnements ändern, ohne seine Nutzer zu wecken.

Muss eine Änderung ein anderes System erreichen, deklarier einmal im Builder einen `effect`. Er läuft nach dem Einhängen und jedes Mal, nachdem die Eigenschaften und Befehle eines Batches an den Renderer übergeben wurden. Gibt er eine Closure zurück, läuft sie einmal vor der nächsten Wiederholung oder beim Entfernen. Auch ein verborgener Tab kann eingehängt bleiben. Ein Effekt verfolgt nur, was er in seinem Rumpf synchron liest. `untracked` liest einen Schnappschuss, hebt aber das Verbot nicht auf, aus einer Eigenschaftsberechnung heraus zu schreiben.

%%code 3%%

Läuft ein Effekt durch einen Zyklus in einem Update mehr als 64-mal, bricht er mit einem Fehler ab, der die Stelle seiner Deklaration nennt. Schreib in einem Effekt möglichst nicht in eine seiner Abhängigkeiten zurück, und nimm für berechnete Werte `memo`. Asynchrone Grenzen beginnen ein neues Update.

### Laden nach Schlüssel und explizite Aktionen

%%code 4%%

- `resource(key, load)` lädt beim Einhängen und nach jeder Änderung des Schlüssels. Schlüssel implementieren `PartialEq + Clone`. Eine neue Anfrage löst die alte ab. `.reload()` fragt denselben Schlüssel noch einmal an, höchstens einmal pro Batch.
- `async_action(load)` wartet zunächst. `.run(input)` liefert false, wenn schon eine Anfrage läuft oder der Besitzer weg ist. `.restart(input)` ersetzt die laufende. Für unabhängige Anfragen nimmst du `task` und eine Reihenfolge, die zu deiner App passt.
- Beide nehmen Futures, die `Result<T, E>` liefern. `.with(...)` funktioniert, ohne einen der Typen zu klonen. Scheitert der Loader, bleibt `E` erhalten. Scheitert die Task-Infrastruktur, bekommst du `Interrupted`. Eine laufende Anfrage hat keinen vorherigen Wert.
- `.cancel()` setzt eine laufende Operation in den Wartezustand zurück. Beim Entfernen wird ausstehende Arbeit verworfen. Auch eine veraltete Antwort, deren Wecken schon eingereiht war, kann so noch verworfen werden. Ein entfernter Server hat die Anfrage vielleicht trotzdem bearbeitet. Sichere Schreibvorgänge, die nach außen wirken, deshalb mit der Deduplizierung oder den Transaktionsregeln des Dienstes ab.
- Der Executor der UI erzeugt den Loader und pollt ihn. Halte synchrone Arbeit kurz und lagere schwere Berechnungen mit `compute` aus.

Ein Memo-Handle bleibt wie ein Zustands-Handle auf seinem UI-Thread.

%%code 5%%

## Beispiele

Liegt ein Wert schon in einem Zustand oder Memo, binde ihn mit `text(title)` oder `button("Save").enabled(can_save)`. Das [Notiz-Beispiel](../../scripts/fields/README.md) prüft zusätzlich die native Textbearbeitung mit einem gemeinsamen Rust-Test.

Zu Komponentenzustand, Modellen für einzelne Räume, zwischengespeicherten Selektoren und dem Aufräumen steht mehr in der [Anleitung zu Zustand und Async](../../crates/rust-native-kit/src/state.md). Das [Bücherregal nach Jahreszeiten](../../examples/counter/src/lookup.rs) behält mit `resource(key, load)` nur das neueste Suchergebnis und ignoriert mit `async_action(save)` ein zweites Speichern, solange das erste läuft. Öffne im Web `#lookup` oder nimm im macOS-Beispiel `--lookup`. Der Katalog und seine absichtlichen Verzögerungen laufen lokal.

Mit `cargo run --release -p rust-native-kit --example memo_cost` vergleichst du Abonnements und unbeteiligte Änderungen bei 1, 256 und 4.096 Elementen. Gemessen wird Rust mit einem Test-Renderer, ohne Layout und Anzeige des Systems.

## Regeln zur Laufzeit

- Jede `Runtime` besitzt ein Fenster. `mount` ersetzt die Wurzel. Builder laufen, wenn ihre Instanz eingehängt wird. Gewöhnliche Hilfsfunktionen teilen die Lebensdauer ihres Aufrufers.
- `state` gehört zu dem Screen oder der Komponente, die gerade gebaut wird. `State<T>` ist ein kopierbares Handle, das nur auf dem UI-Thread gilt. Mit `get` klonst du, mit `with` liest du über eine Referenz, mit `set` ersetzt du, und mit `update` änderst du direkt. Beende Borrows vor dem Schreiben. Nach dem Entfernen liefert `try_with` den Wert `None`, und `try_set` gibt den nicht verwendeten Wert zurück.
- Die Closure einer Eigenschaft abonniert die Zustände, die sie liest. Schreibzugriffe planen betroffene Eigenschaften einmal pro Batch ein. Beim Neuberechnen werden zuerst die Abhängigkeiten abgeglichen, dann wird das Ergebnis mit dem letzten Wert des Hosts verglichen. Ein unveränderter Wert wird nicht geschrieben.
- `press` leert die Warteschlange automatisch. Nimm `batch` für mehrere Eingaben und `flush` nach Schreibzugriffen oder Anfragen außerhalb eines Events. Ein Batch schiebt das Rendern auf, macht Zustandsänderungen aber nicht rückgängig. App-Code außerhalb eines Events benutzt `updater()`.
- Das [Beispiel mit gemeinsamen Modellen](../../crates/rust-native-kit/tests/models.rs) setzt `#[model]` auf ein benanntes Struct. Jedes gewöhnliche Feld wird zu einem unabhängigen `State`, initialisiert aus `Default`. Mit `#[model(transient)]` beginnt ein Feld bei jedem Wechsel der Screen-VM von vorn. `#[model(handle)]` ist für kopierbare, zusammengesetzte Handles wie `TaskQueue`. `model::<T>()` teilt eine Instanz innerhalb der eingehängten Wurzel. `model_by::<T>(key)` unterscheidet Schlüssel nach Typ und Wert. Wird die Wurzel ersetzt, verschwinden ihre Modelle. Soll ein Raum früher enden, ruft jeder Nutzer in seinem Builder `scoped_model_by::<T>(key)` auf. Schließt der letzte, wird das Modell freigegeben. Ein Aufruf von `model_by` hält den Schlüssel fest, bis die Wurzel ersetzt wird. Ein Zustands-Handle zu kopieren verlängert seine Lebensdauer nicht. Für bestehende Nachrichten benutzt das Beispiel einzelne Handles. Das [Listen-Handle](lists.md) kann Einträge nach Schlüssel einfügen, entfernen und umordnen.
- Ein [Ergebnis-Screen](../../crates/rust-native-kit/tests/screen.rs) benutzt `#[screen(result = T)]` und ein lokales `navigation()`-Handle. Gib `nav.finish(value)` aus einem Button zurück oder ruf `.send()` auf. Die erste angenommene Anfrage beendet den Screen am Ende des Batches. `.on_result(...)` bekommt dann `Some(value)`, oder `None` beim Abbrechen. Native Stacks und Präsentationen sind unter [Navigation](navigation.md) beschrieben.
