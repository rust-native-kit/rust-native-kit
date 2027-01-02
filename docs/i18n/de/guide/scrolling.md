<!-- english: 15ccfff3ecf4 -->
# Scrollen

Die Scroll-View der Plattform, ihre Position und ihre Gesten.

Für ein fertig gebautes Formular, eine Karte oder eine Toolbar nimmst du `scroll_view(content)`. Sie enthält ein Kind; Messung, Gesten und Nachlauf gehören der Plattform. Der Viewport ist standardmäßig 300 × 192 logische Einheiten groß, vertikal und mit Scrollbalken. Eine begrenzte, positive Größe setzt du mit `.viewport(width, height)`. Für große Sammlungen gibt es [Listen](lists.md), die schon selbst scrollen und Zeilen wiederverwenden.

%%code 1%%

- `.on_scroll` meldet geänderte, begrenzte Werte für `offset` und `max_offset` in ganzen Einheiten. `progress()` liefert einen Bruchteil von 0 bis 1, oder 0, wenn es nichts zu scrollen gibt. `.on_reach_start` und `.on_reach_end` lösen bei jedem Erreichen eines Endes einmal aus. Ein Start bei null und fehlender Scrollweg lösen kein Nachladen aus. Native Scrollmeldungen gibt es nur auf Wunsch. Auch die Callbacks für die Enden schalten sie ein.
- Hol dir `.handle()` in einem Screen oder einer Komponente, bevor du die View weitergibst. Wiederholte Aufrufe liefern dasselbe Handle. Mit `scroll_to(offset)`, `scroll_to_start()` und `scroll_to_end()` springst du sofort. In einem Batch gilt das letzte Ziel, ausgeführt nach den Änderungen am Inhalt. Gibt es den Besitzer nicht mehr, bewirkt das Handle nichts.
- Unter iOS und Android hält ein vertikales `scroll_to_end()` das letzte Element im Blick, wenn die Tastatur die Höhe des Viewports ändert. Wegscrollen oder ein anderes Ziel löst das wieder. Bei neuen Nachrichten forderst du das Ende nach der Änderung am Inhalt erneut an. Eine normale Scroll-View beginnt oben. Siehe die [Layout-Prüfung für Mobilgeräte](../../scripts/layout/README.md#keep-the-end-of-a-conversation-visible-on-a-phone).
- Das [lauffähige Beispiel](../../examples/counter/src/scroll.rs) hat eine horizontale Toolbar in vertikalem Inhalt. Spring zum letzten Tag und drück den darüberliegenden Speichern-Button, um Palette und Form zu ändern. Android sichert beide Positionen auch, wenn die Activity ersetzt wird. Wie sich verschachtelte Gesten auf derselben Achse verhalten, hängt von der Plattform ab.
- Führ `cargo run --locked -p counter --example macos -- --scroll` aus, öffne `#scroll` auf der Website des Zählers oder starte den iOS-Zähler mit `-scroll`. Ist das Android-Debug-APK installiert, nimmst du `python3 examples/counter/hosts/android/check.py emulator-5554 --scroll`. Unter Windows führst du sowohl `--scroll --check` als auch `--rust --scroll --check` aus.

Ein Button in einer Scroll-View zeigt unter iOS und Android sofort, dass er gedrückt ist, und lässt los, sobald der Finger zu scrollen beginnt. Unter iOS holt `delays_content_touches(true)` die kurze Wartezeit von UIKit zurück. Mit `can_cancel_content_touches(false)` darf die Scroll-View ein Steuerelement, das schon einer Berührung folgt, nicht mehr abbrechen. Ein schnelles Wischen kann innerhalb eines einzigen Steuerelements beginnen und enden. Der native Pan-Recognizer entscheidet, bevor das Loslassen zugestellt wird, damit kein Button versehentlich auslöst.

## Von einer inneren View aus scrollen

Eine Zeile kennt das Handle der Scroll-View um sich herum nicht immer. Diese Modifier wenden sich an die nächste, auch an die Scroll-View, die ein Sheet mit Höhenangabe mitbringt.

%%code 2%%

| Modifier | Wirkung |
| --- | --- |
| `.reveal(when)` | Scrollt jedes Mal, wenn `when` true wird, gerade so weit, dass die View zu sehen ist. Es wartet, bis die View ihren Platz hat, funktioniert also auch für eine eben hinzugefügte Zeile. |
| `.hold_scroll(when)` | Hält den Inhalt still, solange `when` true ist, auch unter einem Finger, der schon aufliegt. Das ist für Zeilen, die der Finger mitnimmt. |
| `.scroll_to_start_on(value)` | Springt an den Anfang, sobald sich `value` ändert. Das ist für den Fall, dass eine andere Seite an die Stelle des Inhalts tritt. |

Ohne umgebende Scroll-View tun sie nichts. Unter macOS und Windows gibt es keinen Finger, der aufliegt, dort hat `.hold_scroll` keine Wirkung.

## Zum Neuladen ziehen

Mit `.refresh(refreshing, load)` kann man den Inhalt nach unten ziehen. Dann läuft `load`, und die Plattform zeigt ihre eigene Ladeanzeige, solange `refreshing` true ist.

%%code 3%%

| Plattform | Was zu sehen ist |
| --- | --- |
| iOS | das Refresh-Control des Systems |
| Android | das Swipe-to-Refresh-Layout von AndroidX um die Scroll-View |
| macOS, Windows, Web | nichts: Diese Geste gibt es dort nicht, und `load` läuft nie. Biete dort einen Button an. |

Das gibt es für eine vertikale `scroll_view` und für eine [`list`](lists.md#pull-to-load-again).

## Änderungen für Scroll-Adapter

Bau native Hosts mit der passenden Rust-Bibliothek neu. Eigene Renderer implementieren `Renderer::scroll_to` und behandeln `Kind::Scroll`. Die Befehlstransporte für Android und Windows benutzen den Erzeugungs-Opcode 12. Sein sonst ungenutztes Gap-Feld enthält in den Bits 0–4 horizontal, Scrollbalken, Beobachten, verschachteltes Scrollen unter Android und Verkettung unter Windows. Die Bits 5–6 kodieren das Overscroll von Android als Standard, immer, nur bei scrollbarem Inhalt oder nie. Opcode 13 trägt eine Position als i64 in Little Endian, -1 steht für das Ende. Beobachtete Bewegung schickst du über `Connections::scrolled`. Ruf `save_scroll` auf, bevor du einen austauschbaren Host neu verbindest, auch für nicht beobachtete Bereiche. Stell Positionen wieder her, wenn alle Kinder angehängt sind. Autoren einfacher Steuerelemente, die `Attributes::foreground` direkt benutzen, übergeben jetzt `Some(Prop::Fixed(color))` oder eine dynamische Eigenschaft.
