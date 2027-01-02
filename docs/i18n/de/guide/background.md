<!-- english: 4dd2d2ebbcfc -->
# Arbeit im Hintergrund

Asynchrone Tasks, die einem Screen gehören, und Berechnungen abseits des UI-Threads.

Die [Palettenvorschau](../../examples/counter/src/work.rs) kommt auf allen fünf Hosts mit einer Deklaration aus. Probier `--work` unter macOS, `--rust --work` unter Windows oder `/#work` im Web. Wähl schnell hintereinander mehrere Vorschauen: Die letzte gewinnt.

%%code 1%%

- `task(async move { ... })` rufst du in einem Builder, einem Hook beim Erscheinen, einem Event oder einem Updater auf. Zum ersten Mal gepollt wird nach dem aktuellen Event. Das Future läuft immer auf seinem ursprünglichen UI-Thread weiter und darf UI-Zustand halten. Jeder synchrone Abschnitt muss kurz sein. Gib `()` oder `Result<(), E>` mit einem anzeigbaren Fehler zurück. Ein Task, den ein anderer Task startet, erbt dessen Geltungsbereich.
- Droppst du ein Handle, läuft die Operation weiter. Eine einzelne verwaltest du mit `cancel()`, `status()`, `is_finished()` und `error()`. `latest()` ersetzt die vorherige Anfrage derselben Gruppe. Wird eine Komponente entfernt, brechen ihre offenen Futures ab, bevor die Hooks zum Aufräumen laufen. Ein eingehängter, verborgener Tab behält seinen Besitzer. Was schon an einen anderen Dienst geschrieben wurde, macht ein Abbruch nicht rückgängig.
- Native Builds teilen sich bei Bedarf eine Tokio-Runtime mit mehreren Threads. Vor dem ersten Task kann ein Host mit `rust_native::install_runtime(handle)` eine laufende eigene übergeben, bei der Zeit und I/O eingeschaltet sind. Unabhängige CPU-Arbeit läuft über `spawn_blocking`. Ein prozessweites Limit von einem bis vier Jobs und 64 wartenden Anfragen lässt normale asynchrone Dateioperationen unberührt. Ein laufender Job behält seinen Platz, bis er endet. Lange Schleifen können `worker_cancelled()` prüfen. Diese Limits sind vorläufig.
- Für Arbeit, die überall läuft, setzt du `#[worker]` an eine sichere, synchrone Funktion mit einem Argument und eigenen Werten. Mehrere Eingaben packst du in ein Tupel oder Struct. Ein- und Ausgaben müssen auf nativen Hosts `Send` sein und im Web Serde unterstützen. Für Unit-Tests bietet die erzeugte Konstante auch `.call(input)`. Rein nativer Code kann `compute` eine einfache Funktion oder eine `Send`-Closure übergeben.
- Der Web-Build erzeugt `rnkit-worker.js`. Liefere die Datei neben dem erzeugten HTML und dem Verzeichnis `pkg/` aus. Ein Worker bekommt ein kompiliertes Wasm-Modul, einen Exportnamen und einen übertragbaren Puffer. Rohe Byte-Vektoren werden nicht serialisiert, andere Typen laufen über Postcard. Eine Seite hat höchstens zwei Worker. Brichst du laufende Arbeit ab, wird ihr Worker beendet. Ein blockierter Worker oder eine volle Warteschlange meldet einen Fehler. Der UI-Thread übernimmt nie die Berechnung eines Workers.
- Die Dispatcher der Plattformen fassen Weckrufe zusammen, pollen pro Durchlauf höchstens 32 anfangs bereite Signale, prüfen zwischen den Polls ein Budget von 2 ms und bündeln das Rendern pro Fenster. Einen einzelnen langsamen Poll kann das Budget nicht unterbrechen. Eigene Test-Renderer treiben einen Durchlauf mit `rust_native::dispatch::drain()` an und rufen dann `Runtime::flush()` auf. Eine eigene Event-Schleife installiert mit `dispatch::install` eine threadsichere Benachrichtigung, die `drain` auf dem ursprünglichen UI-Thread einreiht.

## Kinder am Rand

Ein Radius rundet die Box, nicht das, was darin liegt. Mit `.clip()` schneidest du die Kinder an der runden Kante ab.

%%code 2%%

Auf Apple-Plattformen schneidet das auch den Schatten derselben Box ab. Setz `.elevation(...)` dann an eine Box darum herum.
