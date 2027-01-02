<!-- english: 0b9e1954b2e7 -->
# Gerätefunktionen

Zwischenablage, Teilen, Speicher und andere Systemfunktionen aus gemeinsamem Code.

Ruf diese Funktionen aus einem Button oder einem anderen Event auf. Die Antwort kommt in dem Screen an, der gefragt hat. Ist er inzwischen geschlossen, wird sie verworfen.

%%code 1%%

| Funktion | iOS | Android | macOS | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `clipboard`, `storage`, `open_link`, `toast`, `choose`, `pick_date`, `pick_time` | ja | ja | ja | ja | ja |
| `share` | ja | ja | ja | nein | wenn der Browser es kann |
| `platform`, `development`, `today` | ja | ja | ja | ja | ja |
| `secrets` | ja | ja | ja | ja | nein |
| `data_dir`, `SecretStore` (nativer Code) | ja | ja | ja | ja | nein |
| `pick_file`, `files().read` | ja | ja | ja | nein | ja |
| `files().copy` | ja | ja | ja | nein | nein |
| `take_photo` | ja | ja | nein | nein | wenn der Browser es kann |
| `notify` | ja | ja | ja | nein | wenn der Browser es kann |
| `Notice` sofort | ja | ja | ja | nein | wenn der Browser es kann |
| `Notice` später | ja | ja | ja | nein | nein |
| `permission` | ja | ja | ja | nein | wenn der Browser es kann |
| `open_settings` | ja | ja | ja | ja | nein |
| `connection` | ja | ja | ja | ja | online oder nicht |
| `keep_awake` | ja | ja | ja | ja | wenn der Browser es kann |
| `locate` | ja | ja | ja | ja | ja |
| `authenticate` | ja | ja | ja | ja | nein |
| `Haptic` | ja | ja | nein | nein | nein |
| `StatusBar` | ja | ja | nein | nein | nein |

`Answer::Unsupported` bedeutet, dass das Gerät oder die Plattform die Funktion nicht hat. `Answer::Denied` bedeutet, dass der Nutzer abgelehnt hat.

## Eine Datei beliebiger Größe auswählen

`pick_file` und `files().read` liefern Namen und Bytes. Eine Größengrenze gibt es nicht, und der Screen läuft weiter, während die Datei gelesen wird. Die Bytes brauchen aber entsprechend viel Speicher. Für ein Video oder ein großes Dokument nimmst du besser einen Pfad:

%%code 2%%

Ein Typ ist eine Dateiendung oder ein MIME-Typ. Wo die Plattform es unterstützt, lässt sich nichts anderes auswählen. Prüf also, was du bekommen hast.

Die Kopie liegt im Ordner für temporäre Dateien und gehört deiner App. Verschieb sie, wenn du sie behalten willst. Kopien, die älter als ein Tag sind, entfernt das Kit.

## Der aktuelle Host

Hängt die Darstellung vom Host ab, nimm `device::platform()`. So umfasst `device::platform().mobile()` iOS und Android. Ein Screen in der Hot-Reload-VM sieht seinen tatsächlichen Host, ein normaler Browser-Build liefert `device::Platform::Web`. Das Enum ist non-exhaustive.

`device::today()` liefert das lokale Kalenderdatum. `date.weekday()` ist am Sonntag null und am Samstag sechs. Kann ein Screen über Nacht offen bleiben, lies das Datum nach dem Fortsetzen neu. `device::development()` meldet, ob der Host mit Debug-Assertions gebaut ist. Zugriffskontrolle gehört in nativen Code und auf den Server.

## Nativer Speicher

Für UI-Einstellungen bietet `device::storage` asynchrones Speichern, Laden und Entfernen. Kleine Geheimnisse bekommt ein Screen auf unterstützten Geräten über `device::secrets`. Datenbankschlüssel und andere Zugangsdaten, die nur den Host etwas angehen, bleiben in einem [nativen Dienst](api-functions.md#open-a-native-service-once). Die folgenden synchronen APIs können auf die Festplatte oder eine Freigabe des OS warten.

%%code 3%%

Nimm eine stabile App-Kennung und für jede Datenbank einen eigenen Namen. `data_dir` legt auf Apple-Plattformen ein Unterverzeichnis von Application Support an, unter Android eines im Verzeichnis der App ohne Backup und unter Windows eines in Local AppData. `SecretStore` benutzt auf Apple-Plattformen den Schlüsselbund, unter Android den Android Keystore mit verschlüsselten, privaten Einträgen der App und unter Windows den Credential Manager. Browser-Apps brauchen eine eigene Strategie für den Browserspeicher.

- `get` liefert `Ok(None)`, wenn ein Eintrag fehlt. Ein unzugänglicher Speicher ergibt einen Fehler. `StorageError::NoAccess` heißt, dass das OS den Zugriff in der aktuellen Sitzung verweigert hat. Prüf unter Windows, ob der Prozess in der Desktop-Sitzung des angemeldeten Nutzers läuft.
- `set` ersetzt einen Wert, und `remove` gelingt auch, wenn der Eintrag fehlt.
- `database_key` erzeugt nur für eine neue Datenbank einen zufälligen Schlüssel von 32 Byte, kodiert als Hex in Kleinbuchstaben. Fehlt der Schlüssel zu vorhandenen Daten, kommt `StorageError::Missing` zurück. Zeig den Fehler an und stell den ursprünglichen Schlüssel wieder her, bevor du die Datenbank erneut öffnest.
- Bestehende Android-Apps können kompatible verschlüsselte Einstellungen über eine [Migration alter Schlüssel](../native/android.md#native-dependencies-and-storage) übernehmen.
- `get_or_create_key` ist für die erste Einrichtung gedacht. Konkurrierende Aufrufe innerhalb eines Prozesses laufen nacheinander. Mehrere unabhängige Prozesse musst du selbst abstimmen.

Im Simulator braucht der Schlüsselbund eine Signatur durch Xcode. Unter macOS erspart dir eine Entwicklungsidentität wiederholte Zugriffsfragen nach nativen Rebuilds. Siehe [Signieren beim Entwickeln](../native/apple.md#development-signing).

## Mitteilungen des Geräts

%%code 4%%

Eine zweite Mitteilung mit demselben Namen ersetzt die erste. Ein Tipp öffnet die App, und der Link kommt bei [`on_open_url`](navigation.md#opening-a-linked-screen) an. Damit das auch klappt, wenn der Tipp die App erst startet, braucht ein iOS-Host aus der Zeit vor diesem Release den Aufruf von `rnkit_device_ready` aus der [aktuellen App.swift](../../tools/rnkit-build/templates/hosts/ios/App.swift) und die zugehörige Zeile in `App.h`. Trag unter [Berechtigungen](permissions.md) `notifications` ein, oder `scheduled_notifications`, wenn du `after` benutzt. Android stellt eine spätere Mitteilung innerhalb einiger Minuten um die gewünschte Zeit zu, um Akku zu sparen, und behält sie über einen Neustart des Telefons hinweg.

## Bevor du um Erlaubnis fragst

%%code 5%%

Ein System zeigt seine Frage nur einmal. Nach einer Ablehnung lässt sich die Antwort nur noch in den Systemeinstellungen ändern.

## Netzwerk und Bildschirm

`device::connection()` liefert einen Zustand, der dem Netzzugang des Geräts folgt: `Offline`, `Wifi`, `Cellular`, `Wired` oder `Other`. Bis das System geantwortet hat, ist er `None`. Android braucht `connection = true` unter den Berechtigungen. Eine Verbindung heißt noch nicht, dass dein Server antwortet.

`device::keep_awake(true)` lässt den Bildschirm an, etwa bei einem Rezept. In `on_dispose` rufst du es mit `false` auf.

## Haptisches Feedback

Ruf im Handler eines Tipps `Haptic::Light.play()` auf. Unter iOS fordert das einen leichten Impuls an, unter Android `KEYBOARD_TAP`. Ändert sich der ausgewählte Wert, passt `Haptic::Selection.play()`. Ein Feedback pro Interaktion reicht. Ein Drawer oder eine Tab-Leiste mit `.haptics(true)` kümmert sich schon selbst darum.

%%code 6%%

Ob der Impuls zu spüren ist, hängt von der Hardware und den Einstellungen des Geräts ab. Prüf die Stärke auf einem echten Telefon.

## Statusleiste

Die Systemleiste oben auf dem Telefon zeigt Uhrzeit, Empfang und Akku. Ihre Schrift folgt dem hellen oder dunklen Modus. Leg sie selbst fest, wenn der Screen dahinter eine andere Farbe hat, oder verbirg die Leiste für ein Bild oder Video im Vollbild.

%%code 7%%

| Aufruf | Die Leiste |
| --- | --- |
| `StatusBar::new().apply()` | folgt dem Erscheinungsbild |
| `StatusBar::new().light().apply()` | helle Schrift, für einen dunklen Screen |
| `StatusBar::new().dark().apply()` | dunkle Schrift, für einen hellen Screen |
| `StatusBar::new().hidden().apply()` | verborgen |

Was zuletzt gesetzt wurde, gilt auf jedem Screen weiter. Unter Android holt ein Wischen vom oberen Rand eine verborgene Leiste kurz hervor. Desktop und Browser haben keine solche Leiste und ignorieren den Aufruf.

## Eigene Toasts

`device::toast` zeigt eine Zeile im Look des Systems. Ein `toaster()` zeigt jede beliebige View, und du bestimmst, woher sie kommt.

%%code 8%%

## Berechtigungen

Trag in `Cargo.toml` ein, was die App benutzt. Alle Namen und wie du andere Einträge ergänzt, stehen in der [Anleitung zu Berechtigungen](permissions.md).

%%code 9%%

Fehlt die Zeile, antworten `take_photo`, `locate` und `authenticate` auf Apple-Plattformen mit `Answer::Unsupported`, und ihr Code ist gar nicht in der App.
