<!-- english: c99d192d0b79 -->
# API-Funktionen, Dateien und Datenbanken

Kennzeichne eine Funktion mit `#[api]`, wenn sie das Netzwerk, eine Datei, eine Datenbank, einen Thread oder eine Rust-Bibliothek benutzt, die das tut. Deine Screens rufen sie wie jede andere Funktion auf, und Hot Reload funktioniert weiter.

Für HTTP ergänzt du `"http"` bei den Features von `rust-native-kit`. Welche Features es gibt und wie Wiederholungen, erneuerte Sitzungen, Übertragungen, Caches, Sockets, gRPC und Diagnose funktionieren, steht unter [Netzwerk](./networking.md).

%%code 1%%

Ein Screen ruft sie ganz normal auf:

%%code 2%%

## Warum die Kennzeichnung nötig ist

Während `rnkit dev` läuft und nach einem [Over-the-Air-Update](/ota) laufen deine Screens in einem Interpreter innerhalb der App. Nur so ist eine gespeicherte Änderung nach einer Sekunde zu sehen. Der Interpreter hat keine Sockets, keine Dateien und keine C-Bibliotheken.

Eine Funktion mit `#[api]` bleibt Maschinencode in der App. Die Screens schicken ihr die Argumente, sie läuft in der App, und das Ergebnis kommt zurück.

In einer App aus `rnkit build` bewirkt die Kennzeichnung nichts. Die Funktion wird direkt und ohne Kosten aufgerufen.

## Was eine `#[api]`-Funktion annehmen und liefern kann

| | |
| --- | --- |
| Die Funktion | Eine einfache `fn` oder `async fn`, außerhalb eines `impl` |
| Argumente | Werte oder `&`-Referenzen darauf. Kein `&mut` |
| Ergebnis | Jeder Wert, auch ein `Result` |
| Typen | Alles, was serde schreiben und lesen kann: leite `Serialize` und `Deserialize` ab |

Nimm serde einmal in deine App auf:

%%code 3%%

Zustand, Views und Closures bleiben auf der Seite der Screens. Übergib die Werte, die sie enthalten.

## Einen nativen Dienst einmal öffnen

Eine native App kann eine Datenbank, einen SDK-Client oder einen Verbindungspool in einem `Service<T, E>` halten. Definiere ihn neben den `#[api]`-Funktionen in `src/api.rs`. Der erste Aufruf öffnet ihn in einem blockierenden Worker. Ist das gelungen, teilen sich alle Fenster und neu geladenen Screens das Ergebnis, solange der Prozess lebt. Scheitert es, darf der nächste Aufrufer es noch einmal versuchen.

%%code 4%%

Dieses Beispiel ist für die vier nativen Hosts. Für den Browser schreibst du eine eigene Implementierung der Funktion. Die Screen-VM benutzt den ursprünglichen Rumpf im Host und braucht nur die serialisierbaren Argument- und Rückgabetypen.

Implementiert dein Fehlertyp `From<ComputeError>`, nimm `Service::new(open)`. Für den Fehlertyp einer Bibliothek übergibst du `with_error` eine Umwandlungsfunktion. `get().await` liefert eine gemeinsame Referenz für kurze Aufrufe, die nicht blockieren. `run` verlegt die Operation in die asynchrone Runtime. Eingaben, Future, Ergebnis und Fehler müssen dafür `Send` sein. Droppst du das wartende Future, wird der Abbruch an der nächsten Abgabestelle angefordert. Beim Abmelden setzt du kontobezogene Daten zurück, denn der Dienst lebt unabhängig davon, wer gerade angemeldet ist.

Zugangsdaten der Plattform bleiben im Host. Um Systempfade und Schlüsselspeicher kümmert sich der [native Speicher](device.md#native-storage). Im Simulator baut `rust_native::dev::local_server(8080)` die Entwicklungs-URL. Auf echten Geräten gibst du den Endpunkt explizit an.

## Einem Screen Bescheid geben

Liefert ein nativer Client einen asynchronen Stream, gib dem Host einen `Callback<T>`. RNKit reicht die Werte der Reihe nach auf dem UI-Thread weiter und beendet das Abonnement, wenn der Besitzer schließt. Das folgende Beispiel benutzt einen vorhandenen Dienst `CLIENT`, dessen Methode `unread_counts()` einen `Send + 'static`-Stream aus `u64`-Werten liefert.

%%code 5%%

Den Callback legst du in dem Screen an, der die Meldungen bekommen soll.

%%code 6%%

Für eine eigene asynchrone Empfangsschleife nimmst du `changed.listen(move |sender| async move { ... })`. Beide Hilfen laufen auf der nativen Runtime. Schließt der Besitzer, endet auch ein ruhendes Abonnement, das gerade auf das nächste Event wartet. Damit eine Empfangsschleife abbrechen kann, muss sie zwischendurch abgeben.

Liefert ein SDK seine Events schon auf einem eigenen Thread, übergib ihm einen Klon des Callbacks und ruf dort `changed.call(value)` auf. Kommt `false` zurück oder ist `changed.is_closed()` true, beende den Sender. Alle Klone eines Callbacks teilen sich eine Warteschlange.

Startet ein neuer Screen nicht, bekommt der aktuelle weiter seine Events. Gelingt das Neuladen, werden die alten Callbacks geschlossen und unfertige `#[api]`-Futures der alten Screens verworfen. Schreibzugriffe und Anfragen, die die App schon verlassen haben, macht das nicht rückgängig.

## Ein Paket aus den Screens heraushalten

Lässt sich ein Paket nicht für den Interpreter kompilieren, fällt Hot Reload für die ganze App aus. `rnkit dev` nennt dir das Paket:

%%code 7%%

Folge der Anweisung und benutz das Paket nur in `#[api]`-Funktionen:

%%code 8%%

%%code 9%%

Schreib den Namen des Pakets wie oben in die Funktion oder setz die `use`-Zeilen dorthin. Ein `use` am Anfang der Datei wird auch für die Screens kompiliert.

Auch ein ganzes Modul kann draußen bleiben. Dann dürfen es nur `#[api]`-Funktionen aufrufen:

%%code 10%%

## Die Ortszeit des Geräts anzeigen

Für einen Zeitstempel nimmst du `SystemTime::now()`, für verstrichene Zeit `Instant::now()`. Willst du die Ortszeit anzeigen, lass die App den Versatz für das betreffende Datum nachschlagen. Damit stimmt auch die Sommerzeit.

%%code 11%%

%%code 12%%

Der Screen übergibt `local_label` Unix-Sekunden. Das heutige Kalenderdatum liefert `device::today()`. Lass `chrono::Local` in einer Host-Funktion. Im Interpreter kann es Browserfunktionen wie `getTimezoneOffset` verlangen, und schaltest du diese Features ab, bekommst du womöglich unbemerkt UTC.

## Was beim Speichern passiert

| Du änderst | `rnkit dev` |
| --- | --- |
| Einen Screen oder eine Komponente | Aktualisiert den laufenden Screen, wenn sich die Änderung neu laden lässt |
| Den Rumpf einer gewöhnlichen Modellmethode, die nur die UI benutzt | Kann im selben nativen Prozess neu laden |
| Tests in einer Datei, die nur durch `#[cfg(test)] mod tests;` deklariert ist | Lässt die laufende App beim üblichen Modulaufbau in Ruhe |
| Eine `#[api]`-Funktion | Baut die App neu und startet sie |
| Eine Hilfsfunktion, die auch eine `#[api]`-Funktion benutzt, selbst in einer anderen Datei | Baut die App neu und startet sie |
| Ein Modul, das nicht für die Screens kompiliert wird | Baut die App neu und startet sie |

Achte im Entwicklungslog auf `Native rebuild required by`. Erkennt der Watcher die Deklaration, nennt die Meldung auch Namen und Stelle, etwa `#[api] fn load_profile at src/api.rs:83`.

Mit [`dev::state`](/start/hot-reload#keep-a-value-for-sure) behältst du einen kleinen, unkritischen Wert über solche automatischen Neustarts hinweg.

Bei einem `#[model]` mit eindeutigem Namen gleicht das Kit einfache inhärente Methoden mit dem nativen Code im ganzen Paket ab, auch bei indirekten Aufrufen. Änderst du nur einen Rumpf, den die UI benutzt, kann der native Prozess weiterlaufen. Änderungen an Modellfeldern, Signaturen, Trait-Implementierungen, Imports, gewöhnlichen Hilfsfunktionen oder an einer Methode, die nativer Code benutzt, können einen Rebuild auslösen. Bei mehrdeutigen Namen und indirekten Quelldateien bleibt es bei der vorsichtigen Prüfung. Leg einen wiederverwendbaren Abschnitt eines Screens in eine `#[component]`, die `impl View` zurückgibt. Dann kannst du Layout und Handler ohne Neustart bearbeiten.

Bei Tests prüft das Kit die Deklaration im übergeordneten Modul. Auch eine Datei namens `tests.rs` kann ja Produktivcode enthalten. Benutzt ein Paket `#[path]` oder die Rust-Makros `include!`, `include_str!` oder `include_bytes!`, bleibt es bei der vorsichtigen Prüfung, weil ein anderes Modul dieselbe Datei verwenden könnte. Änderungen an der Deklaration selbst können weiterhin einen Build erfordern.

Abhängigkeiten in anderen Paketen und erzeugte Dateien außerhalb von `src/` verfolgt die Prüfung nicht. Drück nach solchen Änderungen `R`.

## Over-the-Air-Updates

Ein Update ändert Screens. Eine `#[api]`-Funktion kann es nicht ändern, denn sie ist Maschinencode der App im Store.

`rnkit ota pack` listet die `#[api]`-Funktionen auf, die das Update aufruft. Gibst du den [Eintrag eines Store-Builds](/ota#check-a-store-build) an, vergleicht der Befehl vor dem Signieren auch ihre vollständigen Schlüssel. Die App prüft noch einmal, bevor sie das Update zeigt. Fehlt eine Funktion oder hat sie sich geändert, bleibt der vorherige Screen, und im Log steht `api functions changed` mit dem Namen der Funktion.

In den Schlüssel jeder Funktion fließt derselbe gemeinsame Code ein, den `rnkit dev` prüft. Enthält ein älterer Store-Build auch Testcode in seinen Schlüsseln, vergleich das neue Update vor dem Veröffentlichen mit dem Eintrag dieses Store-Builds. Ändert sich der Code, lieferst du einen neuen Store-Build aus. Auch Apps mit den älteren Schlüsseln, die nur die Funktion selbst erfassen, brauchen einen neuen Build, um Updates mit Aufrufen dieser Funktionen anzunehmen.

## Was du dir merken solltest

- Eine `#[api]`-Funktion läuft wie ein Handler auf dem UI-Thread. Lange Arbeit gehört in eine `async fn`, die wartet, oder in [`compute`](/guide/background).
- Eine `async fn` läuft in der Tokio-Runtime des Kits. Tokio-Typen funktionieren darin also.
- Eine Panic in einer `#[api]`-Funktion beendet diesen Aufruf. Der aufrufende Screen hält an, wie bei einer eigenen Panic.
