<!-- english: 1396217d5fab -->
# Over-the-Air-Updates

Reparier eine veröffentlichte App ohne neuen Store-Build. Die App lädt das Update im Hintergrund und benutzt es ab dem nächsten Start.

Updates sind ausgeschaltet, bis du sie einschaltest. Sie sind experimentell. Probier vor dem Ausliefern auf jeder Plattform ein vollständiges und ein gescheitertes Update aus.

Heb das `Cargo.lock` des Store-Builds zusammen mit seinem Quellcode auf. Die ersten Releases bis 0.1.3 benutzten das Screen-Format 4, 0.1.4 und 0.1.5 das Format 5. Mit 0.1.6 und 0.1.7 kam Format 6 für Drawer, konfigurierte Sheets und Schriften in Eingabefeldern. 0.2 und 0.3 benutzen Format 7 für native Grenzen, Animationskurven, Tastatur-Overlay und schwebende Sheet-Griffe. Liefere einen [neuen Store-Build](./start/upgrade#store-builds-and-ota) aus, bevor du Updates mit Format 7 schickst, denn ein Host mit Format 6 lehnt sie ab. Bei einem älteren Build stellst du vor dem Packen eines Fixes sein Lockfile wieder her. Löst du die Abhängigkeiten neu auf, kann eine neuere Brücke dabei sein, auch wenn die App ein älteres Kit nennt. Vergleich das tatsächliche Format mit dem Eintrag des Store-Builds.

## Was ein Update ändern kann

| Per Update | Per neuem Store-Build |
| --- | --- |
| Screens, Texte, Farben und Layout | Bilder und andere gepackte Dateien |
| Handler und dein übriger Rust-Code | Berechtigungen, Entitlements und das native Projekt |
| Navigation zwischen Screens | Nativer Code, native Pakete und eine neue Kit-Version |

Eine Funktion mit [`#[api]`](/guide/api-functions) gehört zum Store-Build. Ein Update kann die vorhandenen aufrufen. Braucht es eine, die fehlt oder sich geändert hat, lehnt die App es ab.

Auch Layout, Eingaben und Event-Handler einer [registrierten Plattform-View](/native/#hot-reload-for-a-platform-view) kann ein Update ändern. `rnkit ota pack` listet die nötigen `#[native_view]`-Factories mit ihren Versionen auf und kann sie [mit einem Store-Build abgleichen](#check-a-store-build). Bevor der erste Screen erscheint, prüft die App jede importierte Factory, auch die für spätere Screens. Eine neue oder geänderte native Factory braucht einen neuen Store-Build.

Updates gibt es für iOS, Android, macOS und Windows. Eine Website braucht keine, die veröffentlichst du einfach neu.

Die App aus dem Store läuft als Maschinencode. Nach einem Update laufen die neuen Screens in einem Interpreter, der bei schweren Berechnungen langsamer ist. Nimm denselben Fix deshalb in den nächsten Store-Build auf.

Halte dich an die Regeln der Stores. Apple und Google schränken beide ein, was eine App nach der Prüfung noch ändern darf.

## So funktioniert es

1. Du baust und signierst das Update mit `rnkit ota pack` auf deinem Rechner.
2. Du legst die Dateien auf deinen eigenen HTTPS-Server. RNKit betreibt keinen Dienst.
3. Nach einem Start fragt die App deinen Server nach einer neueren Version, prüft deren Signatur und speichert sie.
4. Der nächste Start benutzt sie. Ein neues Update ist auf Probe, bis es zehn Sekunden gelaufen ist. Scheitert die App in dieser Zeit, kehrt sie zum letzten funktionierenden Update oder zur Version aus dem Store zurück.

Nach der Probezeit bleibt das Update. Wer die App früh schließt, verliert es dadurch nicht.

Mit einem Rollout-Prozentsatz schickst du ein Update erst einmal nur an einen Teil deiner Nutzer.

## Updates für ein natives Release einschalten

Ergänze die folgenden Tabellen in der Cargo.toml der App. Trag die Kennung deiner App ein und die 64 Hex-Zeichen, die `rnkit ota public` für den Offline-Root-Schlüssel ausgibt. Nimm nur Ziele auf, die für diese App eingerichtet sind. Jede URL zeigt auf ein Verzeichnis deines HTTPS-Servers. Dort müssen `latest.json` und `patches/` direkt liegen, ohne Weiterleitungen, Zugangsdaten oder Query-String.

%%code 1%%

Mit `rnkit doctor --target ios` prüfst du die Konfiguration, mit `rnkit build ios` baust du das Release. Interpreter und Update-Client kommen nur bei konfigurierten Release-Zielen in den Build. Android bekommt im erzeugten Manifest-Overlay bei Bedarf die Berechtigung INTERNET. Entwicklungssitzungen benutzen ihren lokalen VM-Transport, Web-Deployments ihre normalen Website-Dateien. Ohne die OTA-Tabellen bleiben automatische Prüfungen aus.

Der native Host öffnet seinen privaten Speicher offline. Nach dem Einhängen der Wurzel plant er nach 32 ms einen UI-Callback ein. Das nähert die erste Anzeige nur an und beweist nicht, dass wirklich ein Frame auf dem Display war. Ab diesem Callback muss ein neuer Patch zehn Sekunden fehlerfrei laufen. Damit ist er bestätigt und muss keine weitere Probezeit bestehen. Endet die App vorher, lässt sich das nicht von einem Absturz unterscheiden, auch wenn sie nur schnell geschlossen wurde. Deshalb versucht es der nächste Start noch einmal mit dem Patch. Endet sie wieder vor der Bestätigung, wird er abgelehnt. Scheitert eine Eingabe in der VM, hängt der Host sofort die mitgelieferte Wurzel ein und zieht die fehlerhafte Version zurück, auch wenn sie schon bestätigt war. Der nächste Start kann den zuletzt bestätigten Patch benutzen. Änderungen an der Datenbank der App macht ein Rollback nicht rückgängig.

Nach dem nativen Start oder einer erfolgreichen Bestätigung sieht ein Worker einmal im Feed nach. Jede Installation behält eine zufällige Zahl von 0 bis 99. Ein Rollout von 20 umfasst die Werte 0 bis 19, ein Rollout von null hält neue Downloads an. Schon bereitgelegte oder aktive Versionen bleiben. Veröffentliche das signierte Artefakt vor seinem Index. Ein schlechtes Release ersetzt du durch eine höhere Code-Version. Die Signatur-Seeds gehören weder in die App noch in den Feed.

## Mit einem Store-Build abgleichen

Baust du mit `rnkit build` ein natives Release mit OTA, entsteht ein lokaler Eintrag mit den registrierten Funktionen und Plattform-Views der App. Bei einem iOS-Build für Geräte mit Code-Version 100 ist das `target/rnkit/ota/hosts/ios/100.json`. Ein Build für den iOS-Simulator lässt diese Datei in Ruhe. Bei Android enthält der Eintrag nur, was in jeder eingerichteten ABI vorhanden ist.

**Archivier das JSON zusammen mit der Binärdatei, die du beim Store einreichst.** Räumst du das Projekt auf, ist die lokale Kopie weg. Baust du dasselbe Ziel mit derselben Code-Version neu, kann sie ersetzt werden. Die Datei enthält den öffentlichen Root-Schlüssel und die vollständigen Registrierungsschlüssel. Bewahr sie in einem vertrauenswürdigen Build-Speicher außerhalb des Feeds auf.

`rnkit ota pack` sucht automatisch den Eintrag, der zum Ziel und zur mitgelieferten `code_version` in Cargo.toml passt. Das kompilierte Update wird geprüft, bevor der Signatur-Seed gelesen oder das Release-Verzeichnis angelegt wird. `rnkit ota verify` prüft die Echtheit des angegebenen Patches und gleicht seine Imports mit demselben Eintrag ab. Verglichen werden App-ID, öffentlicher Root-Schlüssel, Plattform, Host-API, Code-Version, die Versionen von Brücke und Bytecode sowie jeder importierte Schlüssel von `#[api]` und `#[native_view]`. Dazu gehört auch gemeinsamer Rust-Code, den [der Paketschlüssel](/guide/api-functions#updates-over-the-air) erfasst. Im Eintrag dürfen zusätzliche Funktionen stehen, die das Update nie aufruft.

Um archivierte Releases in der CI zu prüfen, übergibst du beiden Befehlen `--store-build`. Explizite Pfade ersetzen die automatische Suche. Wiederhol die Option für jeden Build, der das Update annehmen muss. Mit den Signaturdateien aus dem [lokalen Beispiel](#make-a-local-release-candidate) führst du das hier aus:

%%code 2%%

Fehlt eine explizit angegebene Datei, ist ein Eintrag nicht lesbar oder ein Build inkompatibel, scheitert der Befehl. Gibt es weder einen automatischen Eintrag noch einen expliziten Pfad, warnt die CLI und macht mit den bisherigen Signatur- und Echtheitsprüfungen weiter. So funktionieren auch ältere SDKs und eigene Hosts. Eine gültige Signatur allein sagt nicht, welche nativen Funktionen eine installierte App hat. Auf dem Gerät prüft die App das Update trotzdem noch einmal.

## Einen lokalen Release-Kandidaten bauen

Bewahr zwei getrennte Ed25519-Seeds außerhalb des App-Verzeichnisses auf. Jede Datei enthält genau 32 zufällige Bytes. Unter Unix darf nur der Eigentümer Zugriff haben. Der Root-Seed bleibt offline. Zwischen der ausstellenden Umgebung und der Release-Umgebung tauschst du nur öffentliche Schlüssel und das Zertifikat aus. Die folgenden Befehle zeigen den ganzen Ablauf für einen lokalen Test. Setz `ROOT_FILE` und `SIGNER_FILE` auf die Pfade der Seeds und nimm ein frisches Ausgabeverzeichnis.

%%code 3%%

Der öffentliche Root-Schlüssel bleibt fest in der nativen Binärdatei. Zum Schlüsselwechsel erhöhst du die Epoche des Signierers. Code-Versionen müssen über native Releases und Patches hinweg steigen. Die Nummer der Host-API steht für die nativen Funktionen, die der Gast braucht. Änderst du nativen Code, Entitlements, Assets oder die Host-API, ist ein neuer nativer Build nötig.

Sind die Metadaten eingerichtet, lesen `pack` und `verify` App-ID, Host-API und öffentlichen Root-Schlüssel aus Cargo.toml. Widersprüchliche Angaben werden abgelehnt. Geprüft wird standardmäßig gegen die mitgelieferte Version. Für eine andere Installation gibst du deren Version mit `--installed` an.

## Ablauf in einem eigenen Host

Erzeugte Hosts erledigen diese Schritte automatisch. In einem eigenen Host baust du dasselbe Verhalten so ein.


1. Füg dem nativen Host-Crate `rnkit-ota` mit dem Feature `host` hinzu, für den optionalen blockierenden Client auch `https`. Werkzeuge zum Signieren gehören nicht in den Host.
2. Erzeug `Host` mit App-ID, Ziel, Host-API, mitgelieferter Code-Version und dem festen öffentlichen Root-Schlüssel aus 32 Byte. Ruf `Store::open` mit einem eigenen privaten, dauerhaften Verzeichnis pro App und Ziel auf. Der Speicher verwaltet seine Dateien selbst und entfernt auch veraltete, nummerierte Patches.
3. Ruf auf dem UI-Thread einmal `Store::activate()` auf, bevor du die erste Wurzel einhängst. Behalte das gelieferte `Launch` so lange wie die Wurzel. Häng die mitgelieferte App wie gewohnt ein. Lässt sich der Speicher nicht öffnen, mach mit der mitgelieferten Wurzel weiter. Startet ein Patch nicht, kann der Host auf ein früher bestätigtes Abbild oder die mitgelieferte App zurückfallen.
4. Ruf nach dem ersten sichtbaren Frame `Launch::first_frame_presented()` auf und nach zehn fehlerfreien Sekunden auf demselben UI-Thread `Launch::confirm()`. Das braucht nur ein neuer Patch: `Launch::on_trial()` sagt es dir, und bei einem früher bestätigten Patch bewirkt `confirm()` nichts. Endet der Prozess vor der Bestätigung, versucht es der nächste Start noch einmal mit dem Patch. Beim zweiten Mal wird er abgelehnt.
5. Scheitert ein eingebettetes Event, hältst du den Fehler mit `Launch::reject_failed()` dauerhaft fest, auch wenn das Update schon bestätigt war. Wende die Renderer-Befehle für den Rückfall an, bevor du weitere Eingaben annimmst.
6. Führ nach dem Start `store.check_https(base_url, bucket)` in einem Worker aus, oder gib mit `check_with` einen eigenen Downloader an. Nimm pro Installation eine stabile Zahl von 0 bis 99. Der Client prüft signierten Index, Rollout, Ziel, Version und Format, bevor er ein Artefakt mit begrenzter Größe holt. Beim Start prüft der Speicher Signatur und Hash des Abbilds noch einmal. Ein Ablaufdatum gilt nur für neue Downloads, eine vorhandene Installation kann also offline starten.

Benutz nur vertrauenswürdigen App-Code. Der Update-Weg teilt Gast-ABI und Einschränkungen mit der VM. Jedes Release musst du auf seinem tatsächlichen nativen Ziel testen. Ein Verteilungsdienst oder Rollout ist von Haus aus nicht eingerichtet.

Um einen Kandidaten im Test-Renderer des SDK laufen zu lassen, nimmst du eine iOS-Testvorlage mit Code-Version 101, Host-API 1 und eingeschaltetem Rollout. Führ den Befehl im SDK-Checkout mit dem absoluten Verzeichnis des Kandidaten und seinem öffentlichen Schlüssel aus.

%%code 4%%


Liegt OpenSSL im PATH, kannst du die lokalen HTTPS-Tests mit einem temporären Zertifikat ausführen. Die Vertrauenseinstellungen des Systems bleiben unverändert. Im Test-Renderer werden eine volle Probezeit von zehn Sekunden, ein abgebrochener Download, ein gescheitertes Event und ein Offline-Neustart des zuletzt bestätigten Screens geprüft.

%%code 5%%
