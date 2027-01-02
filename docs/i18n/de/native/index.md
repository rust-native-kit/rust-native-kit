<!-- english: d3473b6d72a6 -->
# Plattform-APIs

Setz eine beliebige View-Klasse einer Plattform in einen Screen, oder leih dir das Objekt hinter einem Steuerelement des Kits.

Der [Schalter-Screen](../../examples/counter/src/lib.rs) des Beispiels stellt einen Schalter der Plattform neben ein Label des Kits: `NSSwitch`, `UISwitch`, `android.widget.Switch`, einen WinUI-`ToggleSwitch` oder ein `<input>`-Element. [Der Plattformteil](../../examples/counter/src/platform.rs) hat ein Modul pro Ziel. Das ist die Android-Implementierung.

%%code 1%%

- `native(create)` setzt eine beliebige View-Klasse der Plattform wie ein eingebautes Steuerelement ein. Die Größe bestimmt die Plattform, `min_width` und `min_height` gelten zusätzlich. Die Funktion gibt es in `rust_native::macos`, `ios`, `web`, `android` und `windows`.
- `.with_native(|object: &T| ...)` leiht dir das Objekt, das das Kit für eine View erzeugt hat. Die deklarierten Eigenschaften sind dann schon gesetzt, die Kinder gibt es noch nicht. Ist das Objekt kein `T`, gibt es beim Einhängen eine Panic.
- `.bind_native(value, apply)` macht dasselbe jedes Mal, wenn sich `value` ändert. So folgt eine Plattform-View dem Zustand.
- `updater()` ist der Rückweg für Änderungen, die nicht im Kit begonnen haben, etwa bei einem Listener an einer Plattform-View. `update.run(change)` führt die Änderung aus und zeigt sie an. Der Updater gehört zu dem Screen oder der Komponente, die ihn angefordert hat. Gibt es sie nicht mehr, liefert `run` nur `None` und führt nichts aus.
- `macos::on_action` und `ios::on_event` verbinden eine Rust-Closure mit Target und Action eines Steuerelements. `web::listen` tut das für ein DOM-Event und `windows::on_event` für ein Event eines WinUI-Objekts. Die Closure gehört dem Plattformobjekt. Nimm das Objekt aus ihrem Argument, statt es einzufangen, sonst halten sich beide gegenseitig am Leben.
- Unter Android ersetzt eine Drehung die Activity. `create` und `with_native` laufen dann für die neue View noch einmal, und `bind_native` wendet den aktuellen Wert einmal an.
- Unter Windows liefert ein Aufruf in WinUI ein `Result`. Deshalb geben auch die Closures von `native`, `with_native` und `bind_native` eines zurück. Ein Fehler beendet `windows::open` mit der Antwort von Windows.

Das Windows-Modul desselben Screens; das Event des Schalters wird hier über seine Methode benannt:

%%code 2%%

Setz `#[cfg]` um die Imports und Aufrufe einer einzelnen Plattform. Die Typen kommen aus `objc2-app-kit`, `objc2-ui-kit`, `web-sys`, `rnkit-android-sdk` und `rnkit-windows-sdk`. Im Browser enthält `rnkit-web-sdk`, das eine App [aus Git bezieht](./web.md), was in `web-sys` fehlt. Die Checkbox des Beispiels bekommt ihre `role` von dort. Unter macOS und iOS enthalten `rust_native::macos::sdk` und `rust_native::ios::sdk`, was den Crates von objc2 fehlt. Nichts in diesem Beispiel braucht `unsafe` oder eine Datei in einer anderen Sprache. Für ein Delegate-Protokoll von Apple brauchst du weiterhin das Makro `define_class!` von objc2.


## Hot Reload für eine Plattform-View

Screens aus den Steuerelementen des Kits lassen sich ohnehin neu laden. Für eine neue Art von Plattform-View, etwa eine Karte aus einem nativen SDK, nimmst du eine Factory. Der Autor der Komponente deklariert sie einmal außerhalb der Module für einzelne Ziele und liefert für jede unterstützte Plattform die Implementierung. Danach kann jeder Screen die Komponente benutzen. Gib jeder Instanz einen stabilen Schlüssel.

Die Plattformobjekte und ihre Callbacks bleiben im Host. Eine unterstützte Änderung an einer Eigenschaft aktualisiert die vorhandene View, eine Änderung an der Struktur ersetzt den Screen. Unter macOS, iOS und Android kann der Host eine unveränderte native View in den neuen Baum verschieben, auch wenn ein neues Geschwister ihre Position ändert. Bearbeitest du die Plattform-Implementierung selbst, ist ein nativer Build nötig.

%%code 3%%

- Die Imports der Plattform gehören in das Modul des Ziels. Für Browser-APIs nimmst du `#[cfg(all(target_arch = "wasm32", not(rnkit_vm_guest)))]`, denn sowohl der Web-Host als auch die Screens im Interpreter kompilieren zu WebAssembly.
- Das erste Argument ist ein `NativeProp<T>`. Der Schlüssel muss für diese Factory im Fenster eindeutig und 1 bis 160 Byte lang sein. Mehrere reaktive Felder packst du in ein Struct. Der Wert muss klonbar sein und serde unterstützen. Andere Argumente werden nur einmal beim Erzeugen übertragen. Enthält ein neuer Screen einen doppelten Schlüssel, läuft der aktuelle weiter. Korrigier den Schlüssel und speichere noch einmal.
- Ruf `changed.send(value)` auf dem UI-Thread auf. Ist der Screen verschwunden, kommt false zurück. In einem normalen nativen Build wirkt die Änderung synchron. Manche Schalter benachrichtigen ihre Listener auch, wenn eine Bindung den Wert setzt. Die Beispiele für Android und Windows merken sich deshalb den angezeigten Wert, damit eine Zustandsänderung kein zweites Event auslöst.
- In der Factory benutzt du `native`, `.with_native` und `.bind_native`. Layout, Gesten und Gestaltung kommen im Screen an das Ergebnis. Plattformobjekte erzeugst du nur in der Closure, die du an `native` übergibst. Das Kit kann deine Factory nämlich auch für einen Screen auswerten, den es nur prüft und nie anzeigt.
- Ein neuer Wert konfiguriert das vorhandene Steuerelement um. Der Schalter oben nimmt ein `NativeEvent`, ein neuer Screen erzeugt also auch einen neuen Schalter und Handler. Änderst du die Factory, wird die App neu gebaut. Ändert sich die Bedeutung der Eingaben, erhöh die Version. Ein OTA-Update braucht die passende Factory in der installierten App, auch für einen Screen, der erst später kommt. Heb den [Eintrag des Store-Builds](/ota#check-a-store-build) auf, damit du vor dem Signieren Factory-Versionen und Implementierungsschlüssel prüfen kannst.

Eine Closure, die direkt an einem beliebigen Steuerelement des Kits hängt, lässt sich nicht an den Interpreter schicken. Das Beispiel setzt seine optionale Plattformmarkierung am Label deshalb nur in nativen Builds.

## Wann dieselbe View am Leben bleibt

Fügst du zum Beispiel über einer Karte einen Toolbar-Button ein, können die ursprüngliche Karte und ihre Kamera erhalten bleiben. Der Host vergleicht dafür Fenster, Factory samt Version, Schlüssel, serialisierte Argumente, aktuellen Wert und Layout. Gib jedem Dokument einen eigenen Schlüssel oder übergib seine Kennung als Argument. Einen Dokumentwechsel, der in einer globalen Variable steckt, kann der Host nicht erkennen.

An einer wiederverwendeten View bleiben die Closures vom Erzeugen und Konfigurieren hängen. Neue Werte erreichen weiterhin ihre Bindungen. Die View kann ihre Eltern-View kurz verlassen, eine Zeichenfläche der Plattform muss also eventuell mit einer neuen Größe oder einem neuen Drawable umgehen.

Eine neue View entsteht, wenn ein Callback wie `NativeEvent` zum vorherigen Screen gehört, wenn der Screen Effekte wie Farbe oder Gesten direkt an die View hängt oder wenn der Renderer sie nicht verschieben kann. Eine neue Android-Activity erzeugt immer ihre eigene View. Soll Bearbeitungszustand auch das überstehen, nimm `NativeProp::session`.

## Bearbeitungszustand über einen neuen Screen hinweg behalten

Klon das `NativeProp`, bevor du es in die Closure `native` der Plattform verschiebst. Darin bekommst du mit `input.session(&document_id, || std::cell::Cell::new(1.0_f32))` einen gemeinsamen Zoomwert. Die Besitzer-ID darf nicht leer sein und muss jedes Dokument oder jede Screen-Instanz unterscheiden. Zusammengehörige Werte packst du in ein Struct.

Der Host verwendet ein `Rc<T>` weiter, wenn Fenster, Factory, Version, Instanzschlüssel, Besitzer und Rust-Typ übereinstimmen. Ein abgelehnter Screen lässt die aktuelle Sitzung in Ruhe. Plattformobjekte und Event-Handler gehören nicht in die Sitzung, damit das neue Steuerelement seine eigenen anhängen kann. Die Sitzung endet, wenn das Steuerelement verschwindet oder die App neu startet. Über einen OTA-Neustart hinweg bleiben Daten so nicht erhalten.

## Eine Zeichenfläche unter macOS, iOS und Android lösen

Besitzt die View eine Zeichenfläche oder einen Beobachter, nimm `native_with_cleanup` aus `macos`, `ios` oder `android`. Gib ein Paar aus der View und einer Closure zurück, die die Verbindung löst. Der Renderer ruft sie einmal auf dem UI-Thread auf, solange er die View noch hält. Wird dieselbe View nur verschoben, bleibt die Verbindung bestehen. Braucht der Host eine neue View, räumt er vor dem Einhängen auf, auch wenn das OS das alte Objekt noch am Leben hält.

So kann ein Editor Dokument, Zoom, Verlauf und GPU-Gerät besitzen. Jeder Aufruf von `attach` liefert eine Fläche, die nur zu einer View gehört.

%%code 4%%

Zeichne das aktuelle Dokument, sobald die Fläche bereit ist, und noch einmal, wenn sich die Größe des Drawables ändert. Beim Aufräumen hältst du Frame-Callbacks an. Plattform-View, Fläche und Callbacks gehören nicht in die Sitzung.

Unter Android bekommt die Erzeugungs-Closure `env` und `context`. Eine lokale JNI-Referenz verfällt, sobald dieser Aufruf zurückkehrt. Fang für das Aufräumen eine globale Referenz ein und greif mit `android::sdk::attach` darauf zu. Eine `TextureView` kann ihre Fläche verlieren, obwohl die View eingehängt bleibt. Gib die Fläche deshalb sowohl im Zerstörungs-Callback als auch beim Aufräumen frei, und nimm sie aus einer `Option`, damit der zweite Aufruf harmlos ist. Löse Listener, bevor die Activity verschwindet. Siehe das [Android-Beispiel](../../vm/fixtures/native/android.rs).

Bei einer Karte liest du beim Aufräumen Kamera und Koordinaten der Markierungen aus der alten View, speicherst sie in der Dokumentsitzung und wendest sie an, wenn die nächste View eingehängt wird. Das [MapKit-Beispiel](../../vm/fixtures/native/map.rs) beginnt mit einem festen Rahmen, damit das Seitenverhältnis des Ausschnitts bekannt ist.

## Einen Strich vor dem Hot Reload beenden

Ruf bei einer registrierten View im nativen Handler für das Aufsetzen `input.hold_reload()` auf. Bewahr den zurückgegebenen `rust_native::ReloadGuard` beim Kontakt auf und droppe ihn beim Loslassen, Abbrechen oder Lösen. Jeder Kontakt kann seinen eigenen Guard haben. Bei einem einzelnen Stift kann der Kontakt Punkte und Guard gemeinsam besitzen.

%%code 5%%

Der native Entwicklungs-Host behält die aktuelle View samt Eingabeerkennung, bis alle Guards an eingehängten Views des Fensters weg sind. `rnkit dev` versucht es mit dem neuesten wartenden Screen erneut und nimmt den Zustand auf, wenn die Geste beendet ist. Speicherst du noch einmal, ersetzt das die wartende Änderung. Halte den Guard nur, solange Eingabe läuft. Ein vergessener Guard verzögert den Austausch, bis die View verschwindet. Direkte Änderungen an Eigenschaften gehen trotzdem durch. All das gilt für eine laufende native VM-Vorschau, nicht für native Rebuilds, App-Neustarts, Browser-Vorschauen und OTA-Starts.

Unter macOS und iOS schickt `watch_pointer(&view, true, receive)` Batches lokaler Messpunkte an den Host, einschließlich der zusammengefassten Positionen von UIKit. `watch_size(&view, changed)` meldet die Grenzen der View in Punkten und die Skalierung des Displays. Beide Funktionen gibt es in `macos` und `ios`. Halte ihre Rückgabewerte in der Closure zum Aufräumen und droppe sie, bevor du die Fläche löst. Überspring Grenzen mit Größe null während des Layouts. Ändert sich Größe oder Skalierung, aktualisier die Ebene, stell das Drawable in Pixeln ein und zeichne das Dokument neu. Ein vollständiges Beispiel ist der [Metal-Integrationstest](../../vm/fixtures/gpu/metal.rs); er nimmt ein Texel pro Punkt, damit die Pixelzahlen reproduzierbar sind.

Unter Android liefert `android::watch_pointer(view, true, receive)` Motion-Events in dichteunabhängigen Einheiten, auch frühere Positionen. Mit `true` bittest du die Eltern-View, die Geste dieser View zu überlassen. Die Bindung belegt die Plätze für Touch- und Hover-Listener. Behalte sie bis zum Aufräumen und droppe sie, bevor du die Fläche freigibst. Größenänderungen des Drawables erfährst du über die Surface-Callbacks der Plattform.
