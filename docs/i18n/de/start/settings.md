<!-- english: 73d4237673f4 -->
# App-Einstellungen

Name, Icon, URL-Schemata, Bilder, Schriften und Fenstergröße stehen in der Cargo.toml der App.

Die gemeinsamen Anzeigeeinstellungen liegen im [Manifest des Zählers](../../examples/counter/Cargo.toml). Der Host-Build ruft [rnkit](../../tools/rnkit) automatisch auf, und [rnkit-build](../../tools/rnkit-build) liest das Manifest der App auf dem Build-Rechner. Keines der beiden Werkzeuge gehört zu den Laufzeitabhängigkeiten.

%%code 1%%

In iOS-Builds setzt RNKit standardmäßig [`CADisableMinimumFrameDurationOnPhone`](https://developer.apple.com/documentation/bundleresources/information-property-list/cadisableminimumframedurationonphone). Damit können Apps auf unterstützten iPhones den vollen ProMotion-Bereich anfordern. Die tatsächliche Bildwiederholrate bestimmt iOS. Willst du das nicht, setz `high_refresh_rate = false` unter `[package.metadata.rnkit.ios]` und bau die App neu.

Liegen auf dem Mac Zertifikate mehrerer Teams, setz `team` auf die zehnstellige ID deines Apple-Entwicklerteams. Die Umgebungsvariable `RNKIT_IOS_TEAM` hat Vorrang.

Bei `rnkit run` und `rnkit dev` nimmt das Gerät die erste kompatible CPU aus seiner Rangliste. Eigenständige Builds sind standardmäßig für ARM64. APKs für mehrere ABIs, App Bundles und die Prüfung auf 16-KB-Seiten sind unter [Android-CPU-Ziele](../release.md#android-cpu-targets) beschrieben.

Neue Android-Hosts schalten für Release-APKs und App Bundles die [R8-Optimierung](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization) ein. Für einen Vergleich ohne Optimierung setzt du `shrink = false`. Fehlt die Einstellung, gilt, was im Gradle-Host steht. Debug-Builds ändern sich nicht. Zu Symbol-Maps und JNI steht mehr in der [Release-Anleitung](../release.md).

Der Anzeigename darf nicht leer sein. URL-Schemata sind optional, müssen eindeutig und kleingeschrieben sein und werden ohne `://` angegeben. Das optionale Icon ist ein quadratisches PNG mit höchstens 4096 Pixeln Kantenlänge, der Pfad gilt relativ zur Cargo.toml der App. Für iOS nimmst du ein deckendes Bild mit mindestens 1024 × 1024 Pixeln. Ohne diese Einstellung bekommt die App das [RNKit-Icon](../../tools/rnkit-build/assets/icon.png). Gibt ein Host in seinen eigenen Dateien ein Icon an, bleibt es dabei.

%%code 2%%

`config` gibt JSON aus. `doctor` prüft Metadaten, Icons, die gewählten Host-Verzeichnisse, die Launcher-Deklarationen von Android und die Webvorlage. Außerdem meldet es die Build-Werkzeuge, das Signaturzertifikat und die gekoppelten Telefone dieses Computers. Die Host-Adapter rufen `config --target <name> --out-dir <build-directory>` auf, um Dateien in einem eigenen, erzeugten Verzeichnis vorzubereiten. Gib dort kein Quellverzeichnis an. Ein nicht leeres Verzeichnis ohne Markierung lehnt die CLI ab.

| Host | Einbindung in den Build |
| --- | --- |
| iOS und iPadOS | [build.sh](../../examples/counter/hosts/ios/build.sh) gibt die gewünschte Gerätefamilie an Xcode weiter, bevor der Build geplant wird. Die Rust-Build-Phase des Projekts erzeugt die Daten für die plist und kompiliert auf Wunsch den Icon-Katalog des Beispiels. Öffnest du Xcode direkt, muss Targeted Device Family zu `supports_tablet` passen, sonst bricht der Build ab. |
| Android | Gradle übernimmt das erzeugte Label, das optionale Launcher-Icon, die Ausrichtung und die URI-Filter in den Host. Schemata und Ausrichtung gelten für die einzige MAIN/LAUNCHER-Activity. Widersprüchliche Angaben im Host lassen den Build scheitern. |
| macOS | Das Bundle-Skript führt Anzeigename, Icon und Schemata mit den Bundle-Informationen der App zusammen. Das Hauptfenster liest seinen Titel aus dem Bundle. |
| Windows | MSBuild kompiliert den erzeugten Titel und die Schemaliste und nimmt das optionale ICO auf. Die Protokolle auf einem fremden Computer zu registrieren, bleibt Aufgabe des Installers, denn dieser Host ist nicht paketiert. |
| Web | Das Build-Skript setzt Titel, Manifest-Link und optionales Icon bei `<!-- rnkit:head -->` in eine Kopie der Host-Vorlage ein. Ausgeliefert wird `target/counter-web`. Die Registrierung nativer Schemata betrifft dieses Beispiel nicht. |

Die Dateien der Plattform-Hosts gehören dir. Der Build legt die Werte aus `Cargo.toml` darüber, schreibt aber nie in die Dateien hinein. Neue Projekte können [eine eingehende URL](../guide/navigation.md#opening-a-linked-screen) an einen erhaltenen Tab weiterleiten. Das Konfigurationsbeispiel des Zählers registriert sein Schema unabhängig von der Routing-Demo. Andere Host-Projekte müssen ihre Build-Phasen selbst anbinden.

## Kennung und Version

%%code 3%%

Unter der `id` kennen alle Stores die App. Nach dem ersten Upload lässt sie sich nicht mehr ändern. Ihre Teile bestehen nur aus Buchstaben und Ziffern, weil kein anderes Zeichen überall funktioniert. `ios.id`, `macos.id` und `android.id` ersetzen sie auf einer einzelnen Plattform. Windows bekommt seine [Identität](release-app.md#windows) aus dem Partner Center.

Ist `build` gesetzt, landen die Version des Pakets und diese Nummer auf jeder Plattform in der App. Ohne die beiden Einstellungen gelten weiter die Werte in `hosts`, an einer bestehenden App ändert sich also nichts.

Mit einer neuen Kennung entsteht eine andere App: Sie wird neben der alten installiert und sieht deren Daten nicht.

## Startbildschirm

%%code 4%%

`background` kann eine einzelne Farbe sein. Das Bild ist ein quadratisches PNG, `size` seine Breite in Punkten. Es ist unter iOS, Android und im Browser zu sehen, bis der erste Screen da ist. macOS und Windows haben keinen Startbildschirm.

So bleibt er stehen, bis der erste Screen seine Daten geladen hat:

%%code 5%%

Jeder Codepfad muss bei `splash::hide()` ankommen. Im Browser bewirkt `keep` nichts.

## Android-Icon in Ebenen

Android schneidet ein Icon in die Form, die das Telefon benutzt, und färbt es in den Farben, die der Nutzer gewählt hat.

%%code 6%%

`background` ist eine Farbe oder ein PNG. Der wichtige Teil jedes Bildes gehört in die mittleren zwei Drittel. Bei `monochrome` zählt nur die Transparenz. Es dient auch als kleines Icon für Mitteilungen.

## Umgebungen

Installiere eine Testversion mit eigenem Server neben der echten App.

%%code 7%%

%%code 8%%

`RNKIT_ENV=dev` bewirkt dasselbe. Die Werte liest du mit `rust_native::app`:

%%code 9%%

Den Rest verraten `app::id()` und `app::environment()`. Diese Variablen kann jeder lesen, der die App hat. Geheimnisse gehören also nicht hinein. Bei Hot Reload gelten weiter die Werte der installierten App.

## Push-Dienste

`google_services` unter `[package.metadata.rnkit.android]` ist der Pfad der `google-services.json` von Firebase. `profile` unter `[package.metadata.rnkit.macos]` ist das Provisioning-Profil einer signierten Mac-App. Beides erklärt die Seite [Push-Mitteilungen](../guide/push.md).

## Weblinks

%%code 10%%

Ein Link wie `https://example.com/note/7` öffnet dann die App, und `on_open_url` empfängt ihn. Die Website muss dem zustimmen, mit je einer Datei pro System.

`https://example.com/.well-known/apple-app-site-association`, als JSON und ohne Weiterleitung ausgeliefert:

%%code 11%%

`https://example.com/.well-known/assetlinks.json`:

%%code 12%%

Den Fingerabdruck des Schlüssels, mit dem Google signiert, zeigt die Play Console. Eine Umgebung mit `id_suffix` braucht einen eigenen Eintrag.

Stammt dein iOS-Host aus der Zeit vor diesem Release, braucht er die beiden Funktionen mit `NSUserActivity` aus der [aktuellen App.swift](../../tools/rnkit-build/templates/hosts/ios/App.swift). Der Build weist dich darauf hin. Unter macOS erfordert das Entitlement für Weblinks ein Developer-ID- oder App-Store-Profil, deshalb trägst du es selbst unter `macos.entitlements` ein. Windows braucht ein MSIX und eine [Datei auf der Website](https://learn.microsoft.com/en-us/windows/apps/develop/launch/web-to-app-linking).

## Fenstergröße beim Start

Die optionale Tabelle `[package.metadata.rnkit.window]` gilt für das erste Fenster der erzeugten macOS- und Windows-Apps.

%%code 13%%

Erlaubt sind positive Paare aus Breite und Höhe bis 65.535, die Grenzwerte eingeschlossen. Jedes Feld ist optional. Alle Maße beschreiben den Inhalt in Punkten oder DIPs, ohne nativen Rahmen und Titelleiste. Das Betriebssystem kann eigene Grenzen durchsetzen. Die tatsächlichen Maße liest du mit `environment().size()`. Unter Windows lässt sich ein festes Fenster auch nicht maximieren.

Eine neue App beginnt mit `size = [960, 640]` und `min_size = [360, 480]`. Ohne explizite Größe misst AppKit die Wurzel einmal vor dem Anzeigen und vergrößert den anfänglichen Inhaltsbereich von 400 × 280 innerhalb des sichtbaren Displays. Danach bleibt die Fenstergröße, die der Nutzer einstellt. WinUI beginnt mit seiner nativen Größe, außer eine Vorgabe oder Grenze verlangt etwas anderes. Grenzen werden für den aktuellen Monitor umgerechnet. Mobile Hosts und Browser ignorieren diese Tabelle.

Damit die Einstellungen wirken, baust du mit der CLI. `rnkit init` schreibt die Einstiegspunkte nur einmal. In einer älteren App übernimmst du deshalb die Änderungen aus [dem macOS-Einstieg](../../tools/rnkit-build/templates/hosts/macos/entry.rs) oder aus [dem Rust-Einstieg für Windows](../../tools/rnkit-build/templates/hosts/windows/entry.rs) und [seinem C#-Host](../../tools/rnkit-build/templates/hosts/windows/Program.cs). Eigene Start- und Aktivierungslogik lässt du dabei bestehen. Für eigene Hosts gibt es die früheren Funktionen `macos::run` und `windows::mount_window` weiterhin.
