<!-- english: 8094855fa242 -->
# Netzwerk

Schalte die Clients ein, die deine App braucht. Anfragen stehen in `src/api.rs`, gemeinsame Daten in einem `#[model]`, und das Ergebnis liest du in einem Screen. In Debug-Hosts melden HTTP, WebSocket und gRPC ihre Aktivität an die [DevTools](../devtools.md).

| Aufgabe | Cargo-Feature | Paket | Erster Aufruf |
| --- | --- | --- | --- |
| JSON, Binärdaten, Upload oder Download | `http` | [rnkit-http](https://crates.io/crates/rnkit-http) | `ApiClient::new` |
| Geladene Daten in mehreren Screens benutzen oder seitenweise laden | `query` | [rnkit-query](https://crates.io/crates/rnkit-query) | `QueryCache::new` oder `pager` |
| Text-, Binär- oder JSON-Frames in beide Richtungen | `websocket` | [rnkit-websocket](https://crates.io/crates/rnkit-websocket) | `Socket::new` |
| Ein vorhandener Protobuf-Dienst | `grpc` | [rnkit-grpc](https://crates.io/crates/rnkit-grpc) | `GrpcClient::new` |
| Begrenzte Diagnosedaten in Rust lesen | `network` | [rnkit-network](https://crates.io/crates/rnkit-network) | `rust_native::network_events` |

Für einen einzelnen Screen reicht [resource](./state.md) ohne Cache. Eine Kernbibliothek kann direkt von einem einzelnen Crate abhängen und importiert dann `rnkit_http::ApiClient` oder `rnkit_grpc::GrpcClient`. In einer RNKit-App kommen die Client-Namen aus `rust_native::prelude::*`.

## Features einschalten

Behalte die Version und vorhandene Features aus `rnkit init`. Für die ersten beiden Beispiele änderst du den vorhandenen Eintrag in der Wurzel des Workspace. Das `rust-native-kit.workspace = true` der App bleibt stehen.

%%code 1%%

Führ einmal `cargo check` aus, damit das Lockfile aktuell wird. Nimm danach `rnkit check --target macos
--locked --json` oder ein anderes eingerichtetes Ziel. Eine neue Abhängigkeit, geänderte Features oder eine geänderte native Funktion brauchen einen neuen Host-Build. Ist die App schon ausgeliefert, müssen diese Änderungen erst in einer neuen Binärdatei stecken, bevor du ihre Screens mit einem [OTA-Update](../ota.md) ansprichst. Beim Ersetzen eines Screens können flüchtige Abfragen verloren gehen. Was bleiben soll, gehört in den Host.

### Host und Screen

- Clients, Zugangsdaten, generierte Clients und Handles nativer Dienste gehören in den Host. Setz `#[api]` an freie Funktionen und gib eigene Daten und kleine, serialisierbare Fehler zurück. Serde und Callbacks erklärt die [API-Anleitung](./api-functions.md).
- Imports, Statics und Hilfsfunktionen, die nur der Host braucht, schützt du mit `#[cfg(not(rnkit_vm_guest))]`. Um den Rumpf der markierten Funktion kümmert sich das Makro. Ihre Argument- und Rückgabetypen müssen auf beiden Seiten existieren. Auch Browser-Builds kompilieren zu WebAssembly.
- Native asynchrone Methoden rufst du in `task`, `resource`, `query`, einer Aktion oder einem Dienst auf. Dort tritt der RNKit-Host in eine Tokio-Runtime ein. Ein eigenständiger Rust-Client braucht selbst eine Tokio-Runtime mit I/O und Zeit. Im Browser laufen Clients auf dessen Event-Loop.
- Nimm im Produktivbetrieb HTTPS und WSS. Im Simulator und im normalen Android-Emulator finden `rust_native::dev::local_server(8080)` und `rust_native::dev::local_socket(8080)` deinen Entwicklungsrechner. Ein echtes Gerät braucht einen Endpunkt, den es erreichen kann. Prüf auch den [Internetzugang unter Android](./permissions.md), die Regeln für lokale Verbindungen und die [CORS-Regeln](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS) des Browsers.

## HTTP

Definiere in `src/api.rs` einen Client pro Ursprung. Das Beispiel erwartet einen JSON-String wie `"North"`. Ersetz Ursprung und Route durch deinen eigenen Dienst.

%%code 2%%

`ApiClient::from_url` nimmt einen String zur Laufzeit. Relative Pfade bleiben unter dem Basispfad, auch mit einem einzelnen Schrägstrich am Anfang. Einen Parameter kodierst du mit `.query("q", term)`. Absolute Pfade zu anderen Ursprüngen, Zugangsdaten in URLs, Fragmente und Pfade, die aus dem Präfix hinausführen, lehnt der Client ab. Kennungen vom Server solltest du nicht roh in Pfade einsetzen.

| Aufruf | Verhalten |
| --- | --- |
| `get`, `head`, `post`, `put`, `patch`, `delete` | Beginnt einen eigenen Anfrage-Builder, der den Client ausleiht |
| `header`, `bearer`, `auth` | Setzt einen expliziten Header, ein Bearer-Token oder eine erneuerbare Sitzung |
| `body(value)` | Serialisiert einen JSON-Body. Ein String wird zum JSON-String in Anführungszeichen |
| `upload(bytes)` | Sendet genau diese Bytes. Den Content-Type, den der Endpunkt verlangt, setzt du selbst |
| `json::<T>().await` | Verlangt Erfolg, deserialisiert JSON und meldet ungültige Daten als `ApiError::Decode` |
| `bytes().await` | Liefert ein `Vec<u8>` |
| `send().await` | Nimmt jeden Erfolg an, auch eine leere 204-Antwort, und verwirft den Body |
| `response().await` | Liest im Host Erfolgsstatus, Header und Bytes. Wandle sie vor der Rückgabe in ein DTO um |

Standardmäßig gelten 30 Sekunden pro Versuch, 10 Sekunden für eine native Verbindung, 16 MiB pro Antwort und keine Wiederholung. `retry(n)` erlaubt bei GET und HEAD bis zu fünf weitere Versuche, wenn der Transport scheitert, die Zeit abläuft oder HTTP 502–504 kommt. Trotz Zeitüberschreitung kann ein Schreibvorgang auf dem Server angekommen sein. Gleich das mit dem Server ab, bevor du ihn noch einmal sendest. Native Anfragen folgen keinen Weiterleitungen. Anfragen im Browser verhalten sich wie dessen [Fetch](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API). Der Browser bestimmt auch das Zeitverhalten der Verbindung und den Zugriff auf Antwort-Header.

Überleg dir für `ApiError::Status(code)`, was es für dein Produkt bedeutet. Behandle Zeitüberschreitung, Offline-Zustand, Dekodierung und `ResponseTooLarge` getrennt. Das Enum ist non-exhaustive. Übersetzte Texte zeigst du im Screen an. Auch wenn der Transport klappt, kann das Dekodieren scheitern.

### Sitzung erneuern

Leg pro angemeldetem Konto eine `BearerSession::new(&token, refresh)` an. `refresh` ist eine asynchrone Factory, die `Result<String, ApiError>` liefert. Nimm zum Erneuern einen unabhängigen Client oder eine Anfrage ohne diese Sitzung. Im Host rufst du dann `BOOKS.get("me").auth(&session).json::<Profile>().await` auf. Ein 401 bei GET oder HEAD erlaubt eine Erneuerung und eine Wiederholung. Gleichzeitige Lesezugriffe mit demselben Token teilen sich eine erfolgreiche Erneuerung. Schreibzugriffe werden nie automatisch wiederholt. Beim Abmelden rufst du `session.clear()` auf und verwirfst die Kontodaten. Eine verspätete Erneuerung kann eine geleerte Sitzung nicht wiederbeleben. Tokens gehören weder in den Zustand eines Screens noch in URLs, Diagnose-Labels oder Logs.

### Übertragungen

Für eine vertrauenswürdige signierte Speicher-URL legst du einen eigenen `ApiClient::signed_urls()` an. Dieser Client nimmt absolute HTTP(S)-URLs an und lehnt `bearer` und `auth` ab. Gib nur die Header an, die der Signierer verlangt.

%%code 3%%

Dieses Beispiel für kleine Dateien bewegt die Bytes über die Grenze zum Screen. Bei einer privaten signierten URL oder einer großen Übertragung übergibst du stattdessen eine Datei-ID und holst URL und Bytes im Host. Die Clients puffern den Body im Arbeitsspeicher. Der Fortschritt enthält Richtung, Bytes, die Gesamtgröße, falls bekannt, und die Nummer des Versuchs. Rechne mit einer unbekannten Gesamtgröße, und setz die Anzeige beim nächsten Versuch zurück. Beim Upload im Browser zählt der Fortschritt, was an den Puffer übergeben wurde. Ob es geklappt hat, sagt erst die Antwort.

## Abfragen

Das folgende Modell benutzt die beiden HTTP-Funktionen von oben. Ergänze `mod api;` und importier das Modell, wo du es brauchst. Halte den reaktiven Schlüssel des Screens klein.

%%code 4%%

Ein Screen liest `let title = model::<Library>().title(selected_id);` und bindet an `title.with(...)` oder `title.get()`. Behandle `AsyncState::Idle`, `Pending`, `Ready(value)` und `Failed(error)`. Leg `switch_view` nur um den Teil, der sich ändert. Bleiben Scroll-Container und Eingabefelder eingehängt, gehen Position und Fokus nicht verloren, wenn sich der Verbindungsstatus ändert.

- Das Standard-Handle im Modell hält 64 Einträge für 30 Sekunden. Einen eigenen Cache legst du mit `QueryCache::new(ttl)` oder `QueryCache::bounded(ttl, capacity)` in einem gemeinsamen Besitzer an. Schnappschüsse in Seitengröße dürfen innerhalb der UI `Rc` benutzen.
- In den Schlüssel gehört **jede** Dimension des Lesezugriffs. Bei einem privaten Buch können das Konto, Bereich, Buch, Filter, Datum und Sprache sein. Nimm für jeden Schlüsselraum einen Loader. Eine einzelne Zahl als ID reicht nur für das öffentliche Beispiel.
- Gleiche Schlüssel teilen sich eine laufende Anfrage, aber jeder Screen besitzt seinen Ergebniszustand selbst. Verschwindet der letzte Wartende, wird die Arbeit verworfen. Fehler landen nie im Cache. `fetch(key, loader)` ist die einmalige Form. `peek(&key)` liest einen frischen Wert ohne Abonnement.
- Das Ablaufen wirkt sich erst auf spätere Lesezugriffe aus. `refresh_on_focus` prüft auf veraltete Daten, wenn die App von inaktiv zu aktiv wechselt. Ein regelmäßiger Timer läuft nicht. `query.reload()` und `cache.invalidate(&key)` laden für eingehängte Leser neu. `set(key, value)` veröffentlicht einen bestätigten Wert. Beim Abmelden leerst du den Cache und wechselst gleichzeitig das aktive Konto oder hängst dessen Screens aus.
- `optimistic` zeigt den neuen Wert sofort. Bei Fehler oder Abbruch kehrt der letzte bestätigte Wert zurück, sofern ihn keine neuere Operation abgelöst hat. Schreibzugriffe, die aufeinander aufbauen, reihst du in einer `task_queue` ein. Hat der Server eine Änderung schon angenommen, macht eine verworfene Anfrage sie nicht rückgängig.

### Seiten über einen Cursor laden

Ein Loader nimmt `Option<Cursor>` und liefert `Result<QueryPage<Item, Cursor>, E>`. Leg `let pages = pager(api::load_page);` an und ruf `pages.load_more()` beim ersten Erscheinen und am Ende der Liste auf. Gelesen wird mit `pages.rows()`, `pages.status()` und `pages.has_more()`. Ein laufender Aufruf verhindert doppelte. Scheitert eine Seite, bleiben die bisherigen Elemente und der Cursor für einen neuen Versuch erhalten. Am Ende gibst du `next: None` zurück. Wiederholt sich ein Cursor, wird nicht weitergeladen. Ändern sich Filter oder Konto, ruf `pages.reset()` auf und lade die erste Seite neu.

## WebSocket

Schalte `websocket` ein. Das folgende native Abonnement nimmt pro Frame einen JSON-String an. Den Callback liefert der Screen; er gehört dem Screen oder der Komponente des Abonnements.

%%code 5%%

Starte es einmal im Besitzer, etwa mit `task(api::watch_titles(callback(move |event| latest.set(Some(event)))));`. `Callback::forward` ist eine native Hilfe und verwirft den Stream, wenn der Besitzer geht oder der Gast ersetzt wird. Im Browser liest du den Stream mit `futures_util::StreamExt` in einem asynchronen Task, der dem Screen gehört, und pinnst ihn vor `next().await`. Für reinen Text oder Binärdaten nimmst du `socket.frames()`. Solange ein Stream lebt, bleibt auch sein Socket bestehen.

- `connect().await` wartet auf den ersten Handshake und liefert dessen Fehler. `start()` gibt sofort ein Handle zurück. Ein geklontes Handle teilt die Verbindung, zweimaliges Starten öffnet zwei.
- `states()` liefert den aktuellen Zustand und alle weiteren Änderungen. Schnelle Änderungen können zusammengefasst werden. `state()` liest einen einzelnen Schnappschuss. Mit `set_active(false)` pausierst du, mit `set_active(true)` geht es weiter. `close()` ist endgültig.
- Automatisches Wiederverbinden musst du einschalten. Vorübergehende Fehler erfahren Abonnenten vor dem neuen Versuch. Bau nach dem Wiederverbinden die Abonnements der App neu auf und gleich den Stand ab. Ein normales Schließen mit Code 1000 ist endgültig.
- `send(&message)` kodiert JSON, `send_text` und `send_bytes` senden Frames. Ein erfolgreicher Schreibvorgang heißt nur, dass der Transport ihn angenommen hat. Empfangsbestätigungen regelt der Server. Ohne Verbindung scheitert das Schreiben und wird später nicht nachgeholt.
- Standardmäßig gelten 10 Sekunden für Handshake und Schreiben, 1 MiB pro Nachricht und eine Warteschlange mit 32 Plätzen. `timeout`, `max_message_bytes` und `capacity` stellst du vor dem Start ein. Behandle `QueueFull`, `Lagged(n)`, `Decode` und `TooLarge`. Ein Empfänger, der zurückfällt, muss sich neu abgleichen.

## gRPC

Schalte `grpc` ein und lass den generierten Code für tonic 0.14 in deinem Protokoll-Crate. RNKit liefert den Transport. Dienstdefinitionen, Anmeldung, Metadaten, Kompression und das Fortsetzen von Streams bleiben Sache der App. Mit dem generierten Health-Dienst aus `tonic-health = "0.14"` in den Host-Abhängigkeiten sieht eine einfache Anfrage zum Beispiel so aus.

%%code 6%%

In echten Apps nimmst du einen konfigurierten Ursprung. Benutz für wiederholte Aufrufe denselben `GrpcClient`, seine Klone teilen sich den nativen Kanal. Sprechen mehrere Fenster mit demselben Server, leg ihn in einem Dienst an. Vor `connect_lazy()` ergänzt `GrpcEndpoint::new(origin)` bei Bedarf `connect_timeout(seconds)`, `keep_alive(interval_seconds, timeout_seconds)` und `keep_alive_while_idle(bool)`. Verbunden wird erst bei Bedarf. Ein Ursprung muss HTTP(S) sein, ohne Pfad, Query und Zugangsdaten.

Auf nativen Hosts benutzen generierte Clients HTTP/2. Die Hilfe für einfache Aufrufe hängt eine gRPC-Deadline an. Für einen langen Stream legst du selbst fest, wann er abgebrochen wird. Wandle generierte Nachrichten in serialisierbare Werte der App um, bevor du sie an einen Screen schickst, und beende das Lesen, wenn der Besitzer geht. Ein Status, der die API-Grenze überquert, wird zu `GrpcError::Status(code)`.

Im Web zeigt der Client auf einen [gRPC-Web-Endpunkt oder -Proxy](https://github.com/grpc/grpc-web). Erlaube die nötigen Anfrage- und Antwort-Header in CORS. Benutz einfache Aufrufe oder Server-Streaming, soweit der Endpunkt es unterstützt. Keepalive über natives HTTP/2 und direkter Zugriff auf `channel()` gibt es nur nativ. Teste, wie der Server tatsächlich streamt und ob ein Proxy puffert.

## DevTools

In einem Debug-Host zeichnen die Clients automatisch auf. Starte `rnkit dev` und öffne **Network** in den [DevTools](../devtools.md). Das zusätzliche Feature `network` brauchst du nur, wenn du Einträge direkt über die Fassade lesen oder löschen willst.

%%code 7%%

Aufbewahrt werden höchstens die letzten 256 Ereignisse pro Prozess, mit Operation, Protokoll, Dauer, beobachteten Bytes, Ergebnis und, falls vorhanden, Status. HTTP-Operationen unterscheidest du mit einem statischen `label`. Nimm kurze Namen ohne Kontodaten. gRPC meldet den Methodennamen. URLs, Header, Bodys, Gründe für das Schließen und freie Fehlertexte werden nicht aufgezeichnet. Was deine App sonst noch protokolliert, ist davon unabhängig.

Für eigene Werkzeuge rufst du `rust_native::network_events(after, limit)` auf und beginnst bei null. Mit `next` blätterst du weiter, danach fragst du ab `cursor` nach Neuem. `dropped` zählt überschriebene Einträge. `clear_network_events()` leert den Puffer des Prozesses. Release-Profile ohne Debug-Assertions behalten keine Einträge. Die Screen-VM selbst zeichnet den Verkehr des Hosts nie auf. Das MCP-Werkzeug `rnkit_network` liefert die letzten 32 Ereignisse.

## Vor dem Ausliefern

Teste eine gescheiterte Anfrage, das Ablaufen, den Abbruch beim Navigieren, gleichzeitige Lesezugriffe, das Wiederverbinden und das Abmelden während einer Erneuerung. Prüf, dass beim Wiederverbinden keine unbeteiligten Views ersetzt werden. Teste die nativen und die Web-Endpunkte, die du auslieferst. Sieh nach, ob im Release-Profil Debug-Assertions ausgeschaltet sind. CLI, installierte App und Lockfile müssen in derselben [Release-Linie](../start/upgrade.md) bleiben.
