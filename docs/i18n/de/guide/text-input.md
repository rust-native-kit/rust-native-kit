<!-- english: 8a1a2fbd1341 -->
# Texteingabe

Einzeilige Felder, die Eingabetaste, Fokus und Auswahl.

Das [Feld-Beispiel](../../examples/counter/src/lib.rs) zeigt zwei native Textfelder. Das erste übernimmt Änderungen automatisch nach Rust. Beim zweiten kann die App einen neuen Wert annehmen oder ablehnen.

%%code 1%%

Sind `.value` und `.on_change` gesetzt, schreibt der Handler den angenommenen Wert. Lässt du den Zustand unverändert, kehrt der vorherige Wert zurück. Ohne `.value` behält das Feld seinen eigenen Text. Fokus, Auswahl und markierter Text gehören der Plattform. Während einer IME-Komposition schiebt die Runtime Schreibzugriffe auf das Feld auf, und angenommenen Text schickt sie nicht noch einmal zurück.

Den Laufzeitvertrag prüfst du mit `cargo test --locked -p rust-native-kit --test input`, AppKit in einer grafischen macOS-Sitzung mit `cargo run --locked -p counter-native --example appkit_input`. In Xcode nimmst du das Startargument `-fields` oder führst `CounterUITests/testFields` aus. Unter Android startest du `dev.rnkit.CounterActivity` mit `--es screen fields --es mode rust`. Das Debug-APK unterstützt die drei Eingabeproben in `check.py --fields`; die Seriennummer des Emulators steht dabei vor dem Flag. Unter Windows nimmst du bei beiden Hosts `--fields`. Für das Web öffnest du nach dem Build [das Browserformular](http://127.0.0.1:4173/#fields).

Die Geometrieprüfungen benutzen die Standardschrift. Sie messen die beiden logischen Rahmen von 220 × 48 und den Abstand ihrer Oberkanten (94 logische Einheiten, mit zwei Einheiten Toleranz für Rundung und native Zeilenhöhen). Typografie und Verzierung der Steuerelemente unterscheiden sich je nach System.

## Eingabetaste im einzeiligen Feld

%%code 2%%

`on_submit` bekommt den übernommenen Text als geliehenes `&str`, sobald im nativen einzeiligen Feld die Eingabetaste ausgelöst wird. Das geht auch ohne gebundenen Zustand. Bestätigt jemand bei markiertem Text nur einen Kandidaten, sendet die Runtime nichts ab. Ein gebundenes Feld benutzt den Wert, den sein Änderungs-Handler angenommen hat. Weder `set` noch ein Fokuswechsel sendet ab. Ob der Entwurf danach geleert wird, entscheidet dein Callback. In einer `text_area` erzeugt die Eingabetaste wie gewohnt eine neue Zeile. Die [Unterhaltung](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) zeigt, wie sich Senden-Button und Tastatur dieselbe Prüfung teilen.

## Passwörter

`text_field().secret()` verbirgt die Eingabe und sagt der Plattform, dass es ein Passwort ist. Wert, `on_change`, `on_submit` und das Handle funktionieren wie bei jedem anderen Feld.

%%code 3%%

Das ist für eine einzelne Zeile gedacht. Speichere den Wert mit `device::secrets` oder in einem [nativen Dienst](api-functions.md#open-a-native-service-once), nicht in `device::storage`.

## Fokus und Auswahl

[Der Fokus-Screen](../../examples/counter/src/focus.rs) wechselt zwischen einem einzeiligen Feld und einer Notiz. Kopier das Handle eines Feldes, bevor du die Deklaration in einen Container legst.

%%code 4%%

`text_area()` bietet dasselbe Handle. `select_all()` fordert den Fokus an und wählt den übernommenen Wert aus, außer es läuft gerade eine IME-Komposition. `blur()` gibt das Feld nur frei, wenn es den Fokus hat. Ob die Tastatur sichtbar ist, entscheidet der Host. Den anfänglichen Fokus forderst du in `on_appear` an. Ein Handle hält sein Steuerelement nicht am Leben, und Aufrufe vor dem Einhängen oder nach dem Entfernen verfallen. `is_attached()` zählt auch Seiten mit, die im Hintergrund erhalten bleiben. Ist eine Seite beim Zustellen verborgen, verwirft die Runtime den Befehl.

Ein Tipp oder Klick auf den Hintergrund eines RNKit-Fensters oder Sheets nimmt dem aktiven Feld den Fokus, ganz ohne eigenen Handler. Ein Tipp in das Feld lässt ihn dort. Ein Tipp in ein anderes Feld gibt ihn weiter, und ein Button reagiert schon auf den ersten Tipp. Auf Mobilgeräten zählt Ziehen zum Scrollen nicht als Tipp. Im Web regelt der Browser den Fokus.

`selection(answer)` sagt, welcher Teil des Textes ausgewählt ist, und `select(range)` setzt die Auswahl. Beide zählen in Bytes des übernommenen Textes, wie ein Bereich eines `String`. Ein leerer Bereich ist die Position der Einfügemarke, und `None` bedeutet, dass noch niemand im Feld war. Das Feld schließt zuerst eine laufende Komposition ab und meldet, was getippt wurde. So passt der Bereich immer zum Wert in deinem Zustand.

%%code 5%%

In einem Batch kommen Inhaltsänderungen zuerst. Danach laufen die Aktionen aller Felder in der Reihenfolge ihrer Aufrufe, auch mehrere für dasselbe Feld. Wird ein Host neu verbunden, kehrt der Inhalt zurück, die Aktionen werden aber nicht wiederholt. Für ein eigenes Steuerelement nimmst du `rust_native::command_handle::<ActionType>()`, hängst den Empfänger an dessen Attribute und implementierst die Aktion im nativen Renderer. Der Byte-Transport unterstützt die eingebauten Feldbefehle. Eigene Rust-Nutzdaten brauchen einen Host, den Rust selbst verwaltet. Lebensdauer und Zustellung prüft `cargo test --locked -p rust-native-kit --test commands`.

Öffnet das Absenden eines Sheets eine Seite mit einem Eingabefeld, fordere den Fokus in `on_appear` des neuen Feldes an. Rufst du vorher `blur()` auf, kann die Tastatur schon anfangen zu verschwinden. Unter iOS kann RNKit den Fokus weitergeben, bevor das Sheet freigegeben wird, wenn beide Änderungen im selben Update ankommen und UIKit den neuen Responder annimmt. Eine spätere Netzwerkantwort, ein anderer Tastaturtyp oder das Wegwischen von Hand kann trotzdem einen eigenen Tastaturübergang auslösen. Prüf neben dem endgültigen Fokus auch die [Frames dazwischen](../transition-testing.md).

## Die Tastatur auf dem Telefon

Normalerweise schrumpft die Wurzel unter iOS 17 und neuer und in der Android-Activity auf den Bereich über der Tastatur. Ein Button am unteren Rand rückt dann mit nach oben. Mit `.safe_bottom()` oder eigenem Padding unten kann zwischen Button und Tastatur trotzdem Platz bleiben. Ein langes Formular legst du bei Bedarf in eine `scroll_view`.

Soll die Wurzel beim Tippen ihre volle Höhe behalten, setz `.keyboard_overlay` an das äußerste `stack!`. Die Tastatur kann den unteren Button dann verdecken. Sorg dafür, dass man vom Feld aus absenden oder die Tastatur schließen kann.

%%code 6%%

Die Closure darf reaktiven Zustand lesen und so für jede Seite anders entscheiden. Auf die Tastatur in einem gezeigten Sheet wirkt sich die Einstellung nicht aus. Ältere iOS-Hosts benutzen ohnehin die volle Höhe, Desktop und Web ignorieren sie.
