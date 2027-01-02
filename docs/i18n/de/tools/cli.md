<!-- english: 775bf9117d23 -->
# Kommandozeile

| Befehl | Was er tut |
| --- | --- |
| `rnkit init my-app` | Legt eine App an |
| `rnkit doctor` | Zeigt, was jede Plattform braucht, und bietet die Installation an |
| `rnkit devices` | Listet Telefone, Simulatoren und Emulatoren auf |
| `rnkit dev ios` | Startet die App und lädt sie beim Speichern neu. Siehe die [Tasten](../start/run.md#keys-while-rnkit-dev-runs) |
| `rnkit run ios` | Startet die App einmal |
| `rnkit build ios` | Baut ein Release |
| `rnkit build ios --ios-device --signed` | Baut und signiert für einen Store. Siehe [App veröffentlichen](../start/release-app.md) |
| `rnkit doctor ios --release` | Prüft, was ein Store verlangt |
| `rnkit dev ios --env dev` | Benutzt eine [Umgebung](../start/settings.md#environments). Geht mit jedem Befehl |
| `rnkit test` | Führt Tests aus |
| `rnkit devtools` | Öffnet die [DevTools](../devtools.md) für die laufende App |
| `rnkit look` | Listet auf, was die laufende App zeigt. `--picture screen.jpg` speichert ein Bild |
| `rnkit press "Save"` | Drückt einen Button der laufenden App und meldet, was sich geändert hat |
| `rnkit logs` | Zeigt, was die laufende App ausgegeben hat |
| `rnkit ai` | Bereitet die App für [KI-Assistenten](../start/ai.md) vor |
| `rnkit target add web` | Fügt einer App eine Plattform hinzu |
| `rnkit upgrade` | Aktualisiert CLI, App, die Crates ihres Repositorys und ihre nativen Projekte zusammen. Mit `--check` siehst du, was veraltet ist. Siehe [Umstieg auf 0.4](../start/upgrade). |
| `rnkit clean` | Zeigt, wie viel Platz Build-Ausgaben belegen, und löscht sie nach einer Rückfrage |

Alle Optionen eines Befehls zeigt `--help`.

## Für Editoren, Skripte und CI

Aus einem Editor, einem Skript oder der CI kannst du die API durchsuchen und Projektdaten lesen.

%%code 1%%

Die nativen Kataloge überprüfst du mit `rnkit api --summary`. Ein Bericht für ein einzelnes Ziel nennt die häufigsten Gründe, warum ein Rust-Pfad fehlt. Das JSON enthält `byKind`, `unboundReasons` mit einer Beispielzeile und getrennt davon `calls` für Methoden, Konstruktoren, Funktionen, Setter, indizierten oder benannten Zugriff, Operatoren und Subscripts. Typen, allgemeine Eigenschaften, Felder und Vererbungsregeln bleiben in `rows`. So kann eine finale Klasse einen öffentlichen Konstruktor haben, obwohl man sie nicht ableiten kann. Eine Zuordnung nennt nur einen Rust-Pfad. Ob der Aufruf auf dem gewünschten OS funktioniert, zeigt erst ein Build für das Ziel. Die Ebenen überschneiden sich, vor allem Swift und Apple-Header oder Web-Member und ihre Überladungen. Zähl ihre Summen deshalb nicht zusammen.

Den gemeinsamen Index baut die CLI aus der öffentlichen Rust-Fassade. Ein Ergebnis kann die Rust-Signatur, Bedingungen für das Kompilieren, passende Beispiele und die Zeile enthalten, in der der gewählte Host ein Steuerelement erzeugt. Bei überladenen Namen prüfst du Besitzer und Deklaration. Die Links zu Beispielen suchen nur die Schreibweise und lösen keine Empfängertypen auf.

Die native Suche liest die eingecheckten Tabellen für ein Ziel. Hast du den Checkout, mit dem die CLI gebaut wurde, verschoben, gib mit `--kit-path` einen vertrauenswürdigen Checkout des Kits an. `--simulator` wendet die Swift-Abweichungen für iOS an. Bei einer zugeordneten Deklaration steht eine Bindung in der Tabelle. Bei einem Ergebnis zur Prüfung gibt es einen Kandidaten, dessen Überladung du prüfen musst. Eine ungebundene Deklaration nennt den Grund des Generators. Ob etwas zur Laufzeit verfügbar ist, hängt weiterhin von Gerät, OS und eingeschalteten Features ab. Das JSON hält diesen Status getrennt. Mit `--limit` und dem gelieferten Versatz `next` blätterst du durch eine Suche.

Ist eine RNKit-App ausgewählt, sieh in `rnkit api --json` und `rnkit context --json` nach `lock.status`. Bei einer abweichenden oder mehrdeutigen Version im Lockfile warnt auch das Terminal. Die CLI beschreibt die gemeinsame API in ihrer eigenen Version. Unterschiede zwischen lokalen Checkouts erkennst du an einer gleichen Versionsnummer nicht.

Findet die erste Seite einer Suche nichts, kommen bis zu drei Schreibvorschläge mit Quellstelle. Probier `rnkit api Button.on_perss` und schlag dann `Button::on_press` nach. Die Zahl der Treffer bleibt bei Vorschlägen null. Hinweise zu nativen Namen benutzen ein eingegrenztes Präfix und enthalten nur zugeordnete Kandidaten.

## Netzwerkaufrufe finden

%%code 2%%

Ergebnisse zum Netzwerk enthalten `features`, einen Link zur Anleitung in `guide` sowie Signatur und Bedingungen. Häufige Einstiegspunkte haben außerdem einen Ausdruck `usage`. Sieh ins Cargo-Manifest der App, bevor du eine optionale API benutzt. Die [Netzwerkansicht](../devtools.md#network) liest die Metadaten des Debug-Hosts, eine Profiler-Sitzung ist dafür nicht nötig.

## Ein Projekt aus Editor oder CI abfragen

%%code 3%%

- `context` listet die eingerichteten Ziele, die gewählten Host-Pfade und die in Cargo.lock gefundenen Versionen von `rust-native-kit` auf. Mehrere Versionen werden zusammen gemeldet. Gelesen werden App-Metadaten und Dateinamen, ohne symbolische Links und Build-Ausgaben, höchstens 128 Dateien. Kompiliert wird nie etwas. Prüf `truncated` und `source` beim Lockfile, bevor du dich auf das Ergebnis verlässt.
- `doctor` prüft die Projekteinstellungen und meldet die Werkzeuge jedes Ziels. Jeder Eintrag in `checks` hat `name`, `suggestion` und `required`. Braucht eine Plattform ein anderes Betriebssystem, ist `buildsHere` false. Der Bericht scheitert daran nur, wenn du sie explizit auswählst. Mit `--tools` führen fehlende Werkzeuge zu einem Fehler, mit `--install` werden sie ohne Rückfrage installiert. Für das Geräte-SDK nimmst du `--target ios --ios-device`. Dass ein Werkzeug da ist, sagt noch nicht, ob der Compiler passt oder das Signieren klappt.
- Scheitert die Typprüfung, meldet `check --json` bis zu 32 Compiler-Codes mit relativer Quellstelle und Link zur Erklärung. Der normale Befehl zeigt die vollständige Meldung des Compilers.
- `build --json` meldet Ziel, Rust-Triple, Phase, Dauer und den relativen Pfad des Artefakts. `check --release` und `build --release` lehnen aktive Entwicklungsabhängigkeiten von RNKit ab, auch indirekte. Builds, die in denselben Plattform-Host schreiben, laufen nacheinander.
- `test --json` meldet die Zahlen des normalen Rust-Testrahmens und getrennt davon das Ergebnis des Host-Builds. Für eigene Testrahmen fehlen die Zahlen manchmal. Passt ein Filter auf keinen normalen Test, kommt der Fehler `NO_MATCHING_TESTS`.

Diese JSON-Befehle geben genau ein Ergebnis auf stdout aus. Prüf den Exit-Status des Prozesses. Fortschritt und Diagnosen der Build-Werkzeuge können auf stderr landen.
