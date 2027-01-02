<!-- english: 6c07e18700e8 -->
# Absturzberichte

Finde heraus, was in einer App schiefgegangen ist, die schon benutzt wird. Ergänze dafür `"crash"` bei den Features von `rust-native-kit`.

%%code 1%%

`send_report` ist deine eigene [API-Funktion](api-functions.md). Von selbst verlässt nichts das Gerät, und die Berichte bleiben dort bis `forget`. Aufbewahrt werden die neuesten 20.

| | Panic in Rust | Absturz außerhalb von Rust | App antwortet nicht |
| --- | --- | --- | --- |
| iOS, macOS | ja | ja, von MetricKit | ja |
| Android | ja | ja, ab Android 11 | ja, ab Android 11 |
| Windows | ja | nein | nein |
| Web | ja | Skriptfehler | nein |

- `kind` ist `Panic`, `Native`, `Hang` oder `Script`. Gemeldet wird auch eine Panic, die die App überlebt hat, etwa in einem gescheiterten Task.
- Einen nativen Absturz meldet das System erst bei einem späteren Start, und bei Apple kann der Bericht noch einen Moment auf sich warten lassen. Frag `pending` später oder beim nächsten Start noch einmal.
- Unter Android kann eine Panic, die die App beendet hat, zweimal ankommen: einmal von Rust und einmal vom System.
- In der Meldung einer Panic kann stehen, was deine App hineingeschrieben hat. Sieh dir deine eigenen Panics an, bevor du personenbezogene Daten an einen Server schickst, und gib Absturzdaten in den Datenschutzangaben der Stores an.

## Einen Stacktrace lesen

In einer veröffentlichten App stehen keine Namen. Jede Zeile nennt die Datei und die Adresse darin:

%%code 2%%

Schlag die Adresse in den Symbolen desselben Builds nach. Auf Apple-Systemen nimmst du `atos -o App.app.dSYM/Contents/Resources/DWARF/App -arch arm64 -offset 0x1a2b3c`, unter Android `llvm-symbolizer --obj=<unstripped library> 0x1a2b3c`.
