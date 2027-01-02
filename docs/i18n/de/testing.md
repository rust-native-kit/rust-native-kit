<!-- english: a7b9bcb4b7f3 -->
# Eine erzeugte App testen

Wähl die Prüfung, die deine Frage beantwortet. Für interaktive Änderungen gibt es die [Prüfungen für Screen-Übergänge](transition-testing.md). Sie testen Tastatur, schnelle Eingaben, Abbruch, Größenänderung und Wiederherstellung, während sich etwas ändert.

| Befehl | Was dann bestanden ist |
| --- | --- |
| `rnkit test --locked` | Die Cargo-Tests im Workspace der App, auch die ohne Oberfläche |
| `rnkit test --target web --locked` | Die Cargo-Tests und ein Host-Build |
| `rnkit test open_details --target web --locked` | Ein benanntes UI-Szenario, beobachtet auf der laufenden Website |

In einem neuen Projekt führst du vor dem ersten dieser Befehle einmal `cargo generate-lockfile` aus. In der CI sollten sowohl die Workspace-Tests als auch die passenden Szenarien laufen, denn ein benanntes Szenario führt die anderen Tests nicht aus. `--filter` wählt gewöhnliche Rust-Tests aus.

## Ein Szenario schreiben

Die Standardvorlage enthält [open_details](../tools/rnkit-build/templates/app/tests/ui.rs). Das Szenario prüft den Button auf Home, öffnet Details, prüft den Zurück-Button, geht zurück und prüft Home noch einmal. Ein Selektor wie `app.button("Go back")` zeichnet für sich allein nichts auf. Erst `.expect_enabled()` prüft, ob der Button bereit ist.

Weitere Szenarien legst du in `tests/ui.rs` ab. Die Vorlage importiert `App` und hat `rnkit-test` als Entwicklungsabhängigkeit. Dieses Beispiel benutzt den [Seitenzähler](../tools/rnkit-build/templates/tests/ui.rs) aus dem Reader-Beispiel.

%%code 1%%

Das Makro zeichnet eine Abfolge in einem ignorierten Cargo-Test auf. Die CLI wählt ihn über den genauen Namen aus, baut den Host und gibt die aufgezeichneten Schritte an einen eigenen Treiber weiter. Eine Abfolge beschreibst du mit normalen Rust-Schleifen und -Funktionen. Geprüft und gedrückt wird erst beim Abspielen. Ein Sleep bremst also nur die Aufzeichnung. Auf das Ergebnis einer Aktion wartest du mit Erwartungen. Ein Szenario hat 1–1024 Schritte und braucht mindestens eine Erwartung.

Jeder Schritt sucht das Element neu. Nimm für `expect_text` ein eindeutiges Stück angezeigten Klartext und für `button` den Namen, den Screenreader vorlesen. Haben zwei Buttons denselben Namen, gib ihnen in der App mit `.test_id("reader.next")` eine stabile ID und prüf im Test **beide** Werte.

%%code 2%%

Ein passender Button muss vor dem Drücken aktiv sein. Bei mehrdeutigen Treffern oder einem unsicheren Klick hält der Treiber an. Er nimmt nie einfach den ersten Treffer und wiederholt keinen Klick, der vielleicht schon angekommen ist. Selektoren sollten keine privaten Daten enthalten. Weitere Layout-Prüfungen zeigen die [Reader-Checks](../scripts/reader/README.md).

## Echte Eingabe auf Mobilgeräten

%%code 3%%

Starte ein benanntes Szenario mit `rnkit test login_rotation --target ios --json` oder `--target android`. Schalte auf dem Testgerät eine angedockte Bildschirmtastatur ein und schließ vorher Hinweise vom ersten Start, etwa die Handschrift-Einführung von Gboard. Eine schwebende Tastatur oder Einführung kann die getesteten Steuerelemente verdecken. Ein mobiles `.tap()` berührt die Mitte des Buttons mit einer echten Touch-Folge. Prüf danach den entstandenen Zustand, denn aus der Eingabe allein geht nicht hervor, welche View sie bekommen hat. `.press()` benutzt unter Android eine Accessibility-Aktion. Der Inspektorbefehl `rnkit press` schickt ein Event. Für jeden geplanten Klick oder Tipp nennt der JSON-Bericht die Methode. Nach einem normalen Testende stellen die mobilen Treiber die ursprüngliche Ausrichtung wieder her. Während eines Drawer-Übergangs unter Android warten Button-Aktionen, bis das Ziel erreichbar ist. Der Inhalt hinter einem offenen Drawer bleibt für die Button-Suche verborgen, der Button zum Schließen bleibt verfügbar.

Melden `rnkit press` oder `rnkit type`, dass die Eingabe bestätigt ist, der neue Screen aber nicht gelesen werden konnte, sieh mit `rnkit look` nach. Die App hat die Eingabe dann schon bekommen. Lief die Zeit vor der Bestätigung ab, sieh dir erst den Screen an und entscheide dann, ob du es wiederholst.

## Größe und Abstand prüfen

Benenne ein sichtbares Element mit `.test_id("note.title")`. Nach einer Interaktion suchst du dieselbe ID noch einmal, auch wenn das ursprüngliche Element ersetzt wurde.

%%code 4%%

Jedes Maß ist eine Prüfung. Ein horizontaler Abstand ist die linke Kante des Ziels minus die rechte des anderen Elements, ein vertikaler die Oberkante des Ziels minus die Unterkante des anderen. Beide gelten in jeder Schriftrichtung physisch. Die Elemente brauchen verschiedene IDs, und jede ID muss genau einmal vorkommen.

Benutzt werden die Grenzen, die eine native Bedienungshilfe oder der Browser sehen kann. Apple meldet Punkte, Android rechnet Bildschirmpixel in dp um, Windows rechnet Rechtecke aus UI Automation anhand der Fenster-DPI in effektive Pixel um, und der Browser liest CSS-Pixel. Beschneidung, Transformationen und Ränder der Bedienungshilfen können das Ergebnis beeinflussen. Eine rein dekorative View fehlt eventuell im Accessibility-Baum. Nimm für den Test ein sichtbares Steuerelement.

Die Toleranz beträgt standardmäßig eine logische Einheit pro Messung. `title.within(0).expect_width(96)` verlangt für diese Prüfung die exakte Breite. Das [Layout-Beispiel](../scripts/layout/README.md) lässt mit `app.target()` explizit Spielraum für den Accessibility-Rahmen von AppKit. Das Testprogramm läuft auf dem Build-Rechner. Sein eigenes `cfg(target_os)` kann also von dem der App abweichen.

Im JSON-Bericht steht jeder gemessene Schritt unter `ui.measurements`, mit erwartetem und tatsächlichem Abstand und Toleranz. Bleibt eine Abweichung bestehen, kommt `LAYOUT` mit dem letzten Wert. Fehlt ein Element, kommt `MISSING`. Bevor der Runner einen Erfolg meldet, prüft er die Messungen selbst noch einmal.

## Messungen zwischen Hosts vergleichen

Heb von jedem Host das JSON eines benannten Szenarios auf. Der Vergleich läuft lokal, ohne Manifest, Gerät oder weiteren Build. Du kannst zwei Geräte einer Plattform vergleichen oder eine Grenze für alle zusammen setzen.

%%code 5%%

Für die Prüfung eines Release sammelst du Berichte **desselben Stands**, mindestens einen pro Ziel. Nimm einheitliche Dateinamen, wenn du sie von den anderen Build-Rechnern holst.

%%code 6%%

* Jede Eingabe muss ein bestandener Bericht im Schema 1 mit Messungen sein. Szenarioname, Schrittzahl, Release-Einstellung, Nummern der gemessenen Schritte, Arten der Messung und erwartete Werte müssen übereinstimmen. Jedes Ergebnis wird mit seiner ursprünglichen Toleranz geprüft. Die Toleranzen dürfen sich je nach Plattform unterscheiden. Quellstand und Selektoren stehen nicht im Bericht.
* Die Spanne eines Schritts ist der größte beobachtete Wert minus der kleinste, in logischen Einheiten. `--max-spread` ist eine zusätzliche Grenze, die selbst noch erlaubt ist. So erfüllen 6 und 10 beide die Erwartung 8 ± 2. Ihre Spanne ist 4, bei einer Grenze von 2 fällt das Paar durch. Ohne Grenze bekommst du eine Zusammenfassung.
* `--require-all` verlangt iOS, Android, macOS, Windows und Web. Mehrere Berichte für dasselbe Ziel sind erlaubt. Die Reihenfolge der Eingaben bestimmt die Reihenfolge der Werte in jedem `actual`-Array. Pfade, Gerätekennungen und Textwerte lässt der Vergleich weg. Er nimmt 2–64 Dateien mit je höchstens 4 MiB.
* Eine Spanne über der Grenze endet mit Fehler und dem Code `LAYOUT_SPREAD`. Unvollständige oder unpassende Eingaben ergeben `LAYOUT_REPORT`. Der Befehl schickt nie Berichte an einen Server.

Diese Werte beschreiben Accessibility-Rahmen oder DOM-Grenzen. Ein Systemsteuerelement kann innerhalb dieser Grenzen kleiner zeichnen. Beschneidung, Farben und Glyphenformen prüfst du getrennt anhand von Screenshots.

Die Ausrichtungsprüfung für macOS startest du zum Beispiel so aus einem Quellcode-Checkout.

%%code 7%%

Sie benutzt dieselben Testseiten für Seite und Insets wie die UI-Tests. Mit `alignmentRectForFrame:` liest sie das native Ausrichtungsrechteck und gibt zusätzlich View-Rahmen und Accessibility-Rahmen aus. In einem Lauf hatte ein Label von 284 × 40 ein Ausrichtungsrechteck von 284 × 40, einen View-Rahmen von 288 × 40 und einen Accessibility-Rahmen von 286 × 42. Benachbarte Labels mit einem Layout-Abstand von null meldeten einen Accessibility-Abstand von −2. Android rundet logische Positionen außerdem auf Hardwarepixel. Bei Seite und Insets lagen die größten Spannen zwischen den Hosts bei 2,38 und 2,19. Beide fallen bei einer Grenze von 2 weiterhin durch. Sieh dir das betroffene Steuerelement und die einzelnen Messungen an, bevor du eine Toleranz änderst.

Die Ausrichtungsprobe drückt dieselben Buttons in derselben Reihenfolge und stellt auch die volle Breite wieder her, während der zweite Tab ausgewählt ist. Beim Suchen der Labels überspringt sie verborgene Seiten und meldet jeden Accessibility-Abstand neben dem Ausrichtungsabstand. In einem getrennten Abgleich aller 71 Abstände und Maße stimmten ihre Accessibility-Werte mit dem AppKit-Treiber überein. Nimmt man zur Diagnose die Ausrichtungsrechtecke von AppKit zusammen mit den Werten der anderen Treiber, beträgt die größte Spanne 0,381 logische Einheiten. Die ursprünglichen Accessibility-Berichte behalten ihre Ergebnisse.

## Einen bestimmten Viewport scrollen

Gib dem Scroll-Container mit `.test_id("page")` eine stabile ID. Fordere eine einzelne Bewegung an und beobachte danach eine Änderung in der App. Die Richtung meint den Inhalt, den du sehen willst. Scrollst du nach unten, bewegt sich der Finger unter iOS nach oben.

%%code 8%%

Für einen horizontalen Viewport gibt es `scroll_right()` und `scroll_left()`. Bei jeder Aktion sucht der Treiber die ID neu. UIKit benutzt ein Wischen, Android die gerichtete Accessibility-Aktion, Windows das Scroll-Muster von UI Automation, AppKit die Seitentasten des Scrollers, und der Browser scrollt um die sichtbare Breite oder Höhe. Ein Steuerelement ohne unterstützte Schnittstelle zum Scrollen kann `UNSUPPORTED` liefern. Lass unter macOS den nativen Scroller eingeschaltet.

Strecke und Nachlauf hängen vom Host ab. Auch nach einer erfolgreichen Anfrage kann der Viewport an einem Rand stehen. Prüf deshalb ein sichtbares Ergebnis, etwa eine Anzeige, die `.on_scroll(...)` aktualisiert, oder den Abstand zweier Elemente. Ein Szenario, das nur scrollt, ist ungültig. Siehe die [Testseite zum Scrollen](../scripts/layout/README.md#scroll-on-both-axes).

## Eine Notiz bearbeiten

Ein Textfeld oder einen Textbereich findest du über die ID aus `.test_id("note.title")`. Sie ist unabhängig vom aktuellen Wert und vom Platzhalter.

%%code 9%%

`fill` fokussiert das Steuerelement und ersetzt seinen Inhalt. `clear()` ist die Kurzform von `fill("")`. Prüf danach den Wert des Feldes oder eine andere Änderung in der UI, vor allem, wenn die App Eingaben ablehnen kann. `expect_focused()` beobachtet den Tastaturfokus, ohne ihn anzufordern. Nach einem Fokuswechsel oder einem Tipp auf den Hintergrund nimmst du `expect_unfocused()`. Das Feld muss dafür noch da sein und darf keinen Tastaturfokus haben. Ob die Bildschirmtastatur sichtbar ist, prüft keines von beiden. Jeder Schritt sucht das Feld neu. Eingaben dürfen bis zu 4.096 UTF-8-Bytes lang sein. Zeilenumbrüche in einem Textbereich schreibst du als `\n`. Andere Steuerzeichen werden schon beim Aufzeichnen abgelehnt.

Mit `field.submit()` schickst du einem fokussierten Feld einmal die native Eingabetaste. Lass eine Erwartung an den Zustand der App folgen. Im Beispiel oben ergänzt du vor dem Aufzeichnen einen Submit-Handler am Titelfeld.

%%code 10%%

Browsertests drücken Enter im ausgewählten Eingabefeld. AppKit wendet sich nur an den gestarteten Prozess. Windows wendet sich an das fokussierte native Kind des neuen Fensters und prüft dessen Prozess und Thread. XCTest tippt einen Zeilenumbruch in das fokussierte Steuerelement. Android benutzt ab API 30 die IME-Aktion der Bedienungshilfen. Gibt es eine Aktion nicht, wird `UNSUPPORTED` gemeldet. Hardwaretastaturen und die Auswahl von IME-Kandidaten gehören in den Testplan für echte Geräte.

Die [Notiz-Testseite](../scripts/fields/README.md) prüft beide Arten von Eingabefeldern und den gebundenen Rust-Zustand. Die Treiber benutzen Textersetzung über die AppKit-Bedienungshilfen, Alles-Auswählen und Tippen in XCTest, Accessibility-Aktionen unter Android, das Value-Muster von UI Automation unter Windows oder Playwright. Geprüft werden so übernommene Änderungen. IME-Komposition, echte Tastaturen und Kandidatenauswahl testest du getrennt auf der jeweiligen Plattform.

* XCTest kann für ein leeres Feld denselben Wert liefern wie für ein Feld, in dem wörtlich der Platzhalter steht. Lässt sich das nicht unterscheiden, liefert eine direkte Prüfung beider Werte `UNSUPPORTED`. Prüf stattdessen einen gebundenen Zähler oder einen abhängigen Button. Der externe XCTest-Runner fragt zur Laufzeit das optionale Prädikat `hasKeyboardFocus` ab. Fehlt es, kommt ebenfalls `UNSUPPORTED`. Die App selbst enthält keine XCTest-Abfragen.
* Android baut mit der Gradle-Toolchain des Hosts ein temporäres Instrumentierungs-APK nur für Tests. Bei Szenarien ohne Bilder instrumentiert es sein eigenes Paket und beobachtet die App über [UiAutomation](https://developer.android.com/reference/android/app/UiAutomation). Die CLI nimmt einen frischen Paketnamen, ersetzt keinen vorhandenen Runner und versucht nach jedem Test, ihn zu entfernen, auch wenn der Treiber scheitert. Das Szenario liegt als privates Test-Asset im Runner. Nimm auf Testgeräten künstliche Eingaben. Das APK der App enthält weder Runner noch Szenario.

## Auf einem Host ausführen

Starte die CLI auf einem Rechner, der das gewählte Ziel bauen kann. Nimm eine eigene App-ID und Testdaten. Auf Mobilgeräten ersetzt die Installation eine vorhandene App mit dieser ID, deren lokale Daten erhalten bleiben können. Desktop-Tests starten eine neue Instanz. Im Browser gibt es einen frischen Kontext und eine temporäre lokale Website. Die CLI steuert die normal gebaute App über diese Schnittstellen.

| Ziel | Treiber | Zusätzlich nötig |
| --- | --- | --- |
| macOS | Accessibility API | Interaktiver Mac-Desktop, Xcode-Werkzeuge und die Berechtigung Bedienungshilfen für den aufrufenden Prozess |
| Windows | UI Automation | Interaktiver Desktop des aktuellen Nutzers und das .NET 8 SDK. Ein Runner in Sitzung null oder ohne Interaktion meldet `INTERACTIVE_DESKTOP_REQUIRED`, bevor die App startet. |
| iOS | XCUITest | Xcode und ein gestarteter iPhone- oder iPad-Simulator oder ein explizites `--device` |
| Android | UiAutomation in einem eigenen Test-APK | Entsperrter Emulator oder autorisiertes Gerät. Das APK muss sich installieren lassen. Nimm einen Debug-Build, dein signiertes Release oder eine [temporäre Release-Kopie](#test-an-android-release-apk). |
| Web | Playwright | Node.js, das Paket `playwright`, von der App aus auffindbar, und die gewählten Browser-Programme |

%%code 11%%

Auf Desktop und Mobilgeräten darf während des Laufs niemand sonst den Desktop oder das Gerät benutzen. Führ pro Gerät nur einen Test gleichzeitig aus. Der Standardbrowser ist Chromium. Mit `--browser webkit` und `--browser firefox` wählst du die entsprechenden Engines von Playwright. `--release` gilt für Testplan und App-Build. Testbefehle sind nie Teil der ausgelieferten App.

### Eine Sitzung über Starts hinweg wiederherstellen

Nimm ein Testkonto und ein getrenntes Backend. Öffne ein zweites Szenario mit derselben Paket-ID, demselben Endpunkt, Profil, denselben Features und derselben Signaturidentität. Prüf, ob es das erwartete Konto und den erwarteten Inhalt öffnet, bevor du etwas bedienst. Starte auch einmal offline. Ein anderes Backend kann mit Absicht eine andere Datenbank auf dem Gerät auswählen.

Unter macOS kann sich eine Ad-hoc-Signatur zwischen `rnkit dev` und `rnkit test` ändern. Wartet der Host auf die Abfrage des Schlüsselbunds, bleibt er auf dem Startbildschirm stehen, und die erste UI-Erwartung läuft eventuell ab. Sieh nach, ob eine Systemabfrage offen ist, und lies [Signieren beim Entwickeln](./native/apple.md#development-signing). Testest du über native Rebuilds hinweg, nimm für beide Befehle dieselbe Entwicklungsidentität. Behalte die Datenbank und ihren vorhandenen Schlüssel.

Unter iOS kann ein Textfeld schon während des Sheet-Übergangs im Accessibility-Baum erscheinen. Fordert ein Formular beim Erscheinen den Fokus an, warte vor dem Ausfüllen auf `field.expect_focused()`, prüf den Wert vor dem Absenden und danach auch den folgenden Screen.

## Ein Android-Release-APK testen

Bei einem benannten Szenario legt `--android-test-key` eine temporäre Kopie des Release-APK an. Der unabhängige Runner signiert sie mit seinem Android-Debug-Schlüssel und prüft sie vor der Installation mit [apksigner](https://developer.android.com/tools/apksigner). Das bereitgestellte APK und die Signaturkonfiguration deines Hosts bleiben unverändert. Im Ergebnis steht `ui.androidTestKey = true`. Runner und temporäre Dateien werden nach dem Test entfernt, die installierte App bleibt auf dem Gerät. Nimm ein eigenes Testgerät mit passender Signaturidentität. Bei einem Konflikt scheitert die Installation, ohne App-Daten zu löschen.

%%code 12%%

Läuft in einem unabhängigen Android-Runner die Zeit für einen Selektor ab, sieht die CLI nach dem Standardprozess des Pakets, bevor sie die App stoppt. Ist er nachweislich weg, meldet sie `APP_EXITED`. Lebt er noch oder ist die Abfrage unklar, bleibt es bei `MISSING`. Hat ein eigener Launcher einen anderen Prozessnamen, prüf diesen Prozess selbst.

Ist das APK schon von deinem Host signiert, lass das Flag weg. Snapshots brauchen weiterhin einen Debug-Build. Ein Beispiel mit virtueller Liste, Bildern aus dem Netz, Tabs und Texteingabe ist die [Prüfung der Unterhaltung](../scripts/inbox/README.md). Die [App mit vier Tabs](../scripts/layout/README.md#switch-between-retained-pages) verbindet Layout-Prüfungen, native Scroll-Aktionen und Änderungen an 100.000 Zeilen. Über die öffentliche CLI laufen auf jedem Host dieselben Schritte.

## Gerenderte Pixel vergleichen

Für Layout-Prüfungen über Plattformen hinweg nimmst du logische Abstände. Screenshots nimmst du, wenn sich ein Fehler in einem richtig großen Steuerelement verstecken kann, etwa abgeschnittener Text. Halte für jede Kombination aus OS, Renderer, Fenster- oder Gerätegröße, Pixeldichte, Theme, Locale, Schrifteinstellungen und Treiberversion eine eigene Referenz.

Warte im [Layout-Beispiel](../scripts/layout/README.md), bis der Inhalt erscheint, und nimm dann nur die benannten Steuerelemente auf. Ein ganzes Fenster kann Titelleiste, Systemuhr, Fokusringe oder andere wechselnde Inhalte enthalten.

%%code 13%%

%%code 14%%

1. Beginn mit einer eigenen Test-App und künstlichen Daten. Gib jedem Schritt einen eigenen Namen. Für eine Aufnahme brauchst du einen Schritt `expect_snapshot` und `--snapshots PROFILE`. Ein Profil trennt Referenzdateien und ändert keine Geräteeinstellungen. Namen und Profile haben 1–64 ASCII-Kleinbuchstaben, Ziffern, Unterstriche und Bindestriche. Ein Szenario kann 16 Bilder aufnehmen.
2. Beim ersten Lauf sind ein Exit-Status ungleich null und `NO_BASELINE` normal. Sieh dir jedes `actual`-PNG in `ui.snapshots` an, bevor du es an den aufgeführten Pfad `baseline` kopierst. Für die Kopfzeile oben ist das `tests/snapshots/web/chromium/profile-wide-light/case-note_details/shot-header.png`. Pfade gelten relativ zum Ordner des App-Manifests. Committe geprüfte Referenzen zusammen mit dem Test. In den Referenzordner schreibt die CLI nie.
3. Führ denselben Befehl noch einmal aus. Bei exakter Übereinstimmung kommt `matched` mit null geänderten Pixeln, bei einer Abweichung `SNAPSHOT_MISMATCH`. Öffne dann die Bilder `expected`, `actual` und `diff` unter `target/rnkit/test-results/`. Jeder Lauf bekommt einen frischen Ordner, frühere Fehler bleiben also erhalten. Die Dateien können Text aus der App enthalten. Sieh sie dir lokal an, bevor du sie weitergibst.

`app.expect_snapshot("expanded")` nimmt das Testfenster oder den Viewport des Browsers auf. `app.element("note.title").expect_snapshot("title")` braucht eine eindeutige ID. Warte nach jeder Interaktion mit einer Text-, Zustands- oder Geometrieprüfung auf stabilen Inhalt, und schalte bewegten Inhalt in der Testseite ab. Auf das Ende einer beliebigen Animation, einer Uhr oder eines Downloads wartet ein Snapshot nicht.

| Treiber | Was aufgenommen wird und was dazu nötig ist |
| --- | --- |
| macOS | ScreenCaptureKit, macOS 14 oder neuer, ein einzelnes sichtbares App-Fenster und eine vorhandene Berechtigung für Bildschirmaufnahmen |
| Windows | Windows Graphics Capture am gestarteten Fenster, Windows 10 ab Build 19041, .NET 8 und ein kompatibles Grafikgerät |
| iOS | XCTest in einem Simulator, ein einzelnes App-Fenster im Vordergrund ohne Tastatur oder Hinweis |
| Android | PixelCopy der fokussierten Activity ab API 28. Nimm ein APK, das sich debuggen lässt, und für den temporären Runner denselben Debug-Schlüssel. Geschützte Fenster sind ausgeschlossen. |
| Web | Playwright-Viewport oder ein sichtbares Element auf der temporären Website. Die Einfügemarke ist während der Aufnahme verborgen. |

Der Runner für Android-Bilder instrumentiert die Debug-App, damit sie ihr eigenes Fenster liest. Gewöhnliche Android-Schritte ohne Bilder benutzen ein unabhängiges Runner-Paket. Release-Builds für Android mit Snapshots liefern `SNAPSHOTS_REQUIRE_DEBUG`. Auf einen Screenshot des ganzen Desktops oder Geräts weichen die Treiber nicht aus.

Verglichen werden dekodierte RGBA-Pixel. RGB-Werte vollständig transparenter Pixel zählen nicht. Hat sich die Größe geändert, zählen alle Pixel außerhalb der gemeinsamen Fläche. Bilder müssen PNG-Dateien bis 48 MiB sein, mit 1 bis 8192 Pixeln pro Seite und höchstens 16.777.216 Pixeln insgesamt. Eine ungültige Aufnahme oder Referenz meldet `SNAPSHOT_UNAVAILABLE`. Geänderte Pixel sind rosa markiert. Bei sehr unterschiedlichen Seitenverhältnissen kann das Differenzbild allein auf halbe Größe verkleinert werden. `changedPixels` zählt immer die ursprünglichen Pixel.

Verglichen wird nach dem Abspielen. Scheitert der Treiber, bleibt das das Hauptergebnis, auch wenn ein früheres Bild abweicht. Sonst steht in `ui.observed` die Zahl der abgespielten Schritte, `ui.completed` endet vor dem ersten Bildfehler, und `ui.snapshots` führt jede abgeschlossene Aufnahme auf.

## Ein Ergebnis lesen

`--json` schreibt ein Ergebnis auf stdout. Logs von Build und Treiber gehen nach stderr. Prüf Exit-Status, `ok`, `ui.status` und die Zahl der abgeschlossenen Schritte. Ein Build kann gelingen, bevor ein Treiber scheitert. Bei einer gescheiterten Aktion zählt `ui.failedStep.number` ab eins, `ui.completed` zählt nur die erfolgreichen Schritte davor. `MISSING`, `AMBIGUOUS` und `STATE` unterscheiden ein fehlendes Element, mehrere Treffer und ein Steuerelement, das den verlangten Zustand nie erreicht hat. Fehlt ein Gerät, ein Treiber oder eine Berechtigung, oder wird der Host nicht unterstützt, gilt das nicht als bestanden.

Um die ID-Suche und mehrdeutige Treffer mit einer Wegwerf-App zu testen, führst du im Quellcode des SDK `RNKIT_CHECK_UI=1 sh tools/rnkit/check-build.sh macos` aus. Nimm bei Bedarf eine andere Plattform. `RNKIT_DEVICE` und `RNKIT_BROWSER` wählen für dieses Skript das Testgerät oder den Browser.
