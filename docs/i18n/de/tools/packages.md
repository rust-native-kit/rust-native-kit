<!-- english: 2afb3a43e8b6 -->
# Native Pakete

Quellcode in Swift, Kotlin, C# oder JavaScript in einem Rust-Paket mitliefern.

Geht es um HTTP, gemeinsame Abfragen, WebSocket, gRPC oder Debug-Daten zum Netzwerkverkehr, fang mit den [Netzwerkpaketen von RNKit](../guide/networking.md) an. In einer erzeugten RNKit-App schaltest du so einen Client mit einem einzigen Cargo-Feature ein.

Ein Baustein aus Views des Kits braucht nichts davon: Wie du ihn schreibst, testest und veröffentlichst, zeigt [Eigene Bausteine](../guide/parts.md). Für eine gewöhnliche Rust-Abhängigkeit genügt Cargo. Ein Paket mit Bildern listet sie unter `[package.metadata.rnkit] images` auf und spricht sie mit `asset!("assets/...")` an. Apps nehmen sie automatisch auf, siehe [Bilder in einem Paket](../guide/images.md#images-inside-a-package). Ein Paket mit nativen Quelldateien ist der [Observer für fünf Plattformen](../../tools/rnkit-build/tests/fixtures/observer). Um ihn in einer erzeugten App auszuprobieren, ergänzt du diese Abschnitte in ihrem Manifest und passt den relativen Pfad an deinen SDK-Checkout an.

%%code 1%%

%%code 2%%

Im Browser prüfst du das Attribut `data-extension` von `main#app`. Um die Erweiterung zu entfernen, stoppst du den Server und startest ohne `--features observer`. Unter macOS und iOS achtest du im Log der App auf `RnkitObserver attached`. Android benutzt das Log-Tag `RnkitObserver`. Unter Windows hängt die Erweiterung „· Observer“ an den Fenstertitel an.

`check` führt die Typprüfung von Cargo für den gewählten Host aus. Es gleicht die [Cargo-Metadaten](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) mit den kompilierten Artefakten ab und folgt normalen Abhängigkeiten, zuerst den untersten. Eine gemeinsame Abhängigkeit mit verschiedenen Aliasnamen wird einmal registriert. Der Plan enthält zu jedem ausgewählten Paket den Weg dorthin. `build`, `run`, `dev` und der Host-Teil von `test` kompilieren auch den Plattform-Quellcode. Eine erfolgreiche Prüfung allein sagt nichts über die Signatur eines nativen Einstiegspunkts oder darüber, ob das SDK zur Laufzeit verfügbar ist.

Der **Autor des Pakets** deklariert ein einzelnes `[package.metadata.rnkit.extension]` oder ein Array aus Tabellen. Das ist der Android-Teil eines Pakets, das nur läuft, wenn die App sein Kamera-Feature wählt.

%%code 3%%

- Jede Plattformtabelle nimmt `sources` relativ zum Paket und optional `entry`. Web-Module brauchen einen Einstieg aus dieser Liste. Darf eine Plattform fehlen, setz `optional = true` auf der Ebene der Erweiterung. Übersprungene IDs stehen im Plan. Nicht unterstützte Pflichtziele, doppelte IDs, widersprüchliche Einstiege, ungültige Pfade und uneinheitliche Versionen scheitern schon vor dem nativen Linken.
- Android-Erweiterungen, die JVM-Klassen aus Rust mit Namen aufrufen, können `keep_classes = ["org.example.CameraBridge", "org.example.Camera$Listener"]` deklarieren. Nimm möglichst genaue JVM-Namen und einen Teilbaum wie `org.example.camera.**` nur für generierte Bindings, die ihn brauchen. Ist die Erweiterung aktiv, behält RNKit diese Klassen samt Membern.
- Android-Pakete können im Manifest Einträge zur Anwendung hinzufügen. `services = [{ name = "org.example.Messages", action = "org.example.EVENT" }]` deklariert einen Service, den nur die App selbst starten kann. Eine Tabelle `meta_data` enthält einfache Werte. `providers = [{ name = "org.example.Files", authority = "example.files" }]` deklariert einen Content Provider, den andere Apps nur über eine Adresse erreichen, die deine App herausgibt. Seine Authority besteht aus der Kennung der App, einem Punkt und deiner Angabe. So können zwei Apps mit demselben Paket auf einem Gerät sein. Ein Wert unter `android.meta_data` in der Cargo.toml der App hat Vorrang vor dem eines Pakets.
- `artifacts` nimmt unter Android festgelegte Maven-Koordinaten und unter Windows Paare aus NuGet-Paket und Version. Die [Android-Bibliotheksbindungen](../../platforms/android/rnkit-android-libraries/Cargo.toml) wählen ihre Maven-Eingaben nach aktiven Cargo-Features aus. Swift-Pakete können Apple-`frameworks` auflisten. Für aufwendigere Builds legst du native SDK-Adapter in den Quellcode der Erweiterung oder in den bearbeitbaren Host.
- Die Berechtigungen nennt die App in ihrer [Cargo.toml](../guide/permissions.md) oder im Host-Manifest. Abfragen und der Umgang mit Berechtigungen zur Laufzeit bleiben in der Hand der App.
- `rnkit dev` beobachtet die Manifeste ausgewählter lokaler Erweiterungen und deren nativen Quellcode, auch außerhalb des App-Ordners. Andere lokale Eingaben nimmst du mit `--watch` dazu. Der Build-Bericht liegt in `target/rnkit/<target>/<profile>/extensions.json`, also außerhalb der veröffentlichten Website. Erzeugte Host-Eingaben gehören diesem Build und ersetzen nie Projektdateien, die du bearbeitest.

| Ziel | Vertrag für Einstieg und Aufräumen |
| --- | --- |
| iOS, macOS | Ein Swift-Typ hat ein statisches `install` auf dem Main Actor, das die Wurzel-UIView oder -NSView nimmt und eine Main-Actor-Closure zum Aufräumen zurückgibt |
| Android | Ein Kotlin-Objekt oder ein statisches Java-`install(Activity)` liefert für jede Launcher-Activity ein `AutoCloseable` |
| Windows | Ein statisches `Install(Window)` liefert für das jeweilige WinUI-Fenster ein `IDisposable` |
| Web | Der benannte Export `install(root)` liefert eine Funktion zum Aufräumen. Eine Seite im Vor-/Zurück-Cache behält ihre Registrierung |

Der Host ruft die typisierten Einstiege direkt auf und gibt aktive Registrierungen beim normalen Abbau in umgekehrter Reihenfolge frei. Wird der Prozess abrupt beendet, ist das Aufräumen nicht garantiert. Code einer Erweiterung hat dieselben Rechte wie die App. Sieh dir nativen Code und Abhängigkeiten an, bevor du ein fremdes Paket baust.
