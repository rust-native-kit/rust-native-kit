<!-- english: d2f213615e54 -->
# Video, Ton und Aufnahme

Das Paket `rnkit-media` spielt Videos und Audio ab und nimmt über das Mikrofon auf, mit dem Player der jeweiligen Plattform.

| Plattform | Player | Bild | Aufnahme |
| --- | --- | --- | --- |
| iOS | `AVPlayer` | `AVPlayerViewController` | `AVAudioRecorder` |
| macOS | `AVPlayer` | `AVPlayerView` | `AVAudioRecorder` |
| Android | Media3 `ExoPlayer` | `PlayerView` | `MediaRecorder` |
| Windows | `MediaPlayer` | `MediaPlayerElement` | `MediaCapture` |
| Web | `<video>` | `<video>` | `MediaRecorder` |

%%code 1%%

## Ein Video abspielen

%%code 2%%

`player()` gehört zu dem Screen, der ihn angelegt hat, und hält an, wenn der Screen schließt. `load` öffnet die Datei und wartet. Für eine Datei auf dem Gerät nimmst du `Media::file(path)`.

| Aufruf | |
| --- | --- |
| `play`, `pause`, `toggle` | Nach dem Ende beginnt `play` von vorn |
| `seek(seconds)` | |
| `volume(0.0..=1.0)` | Browser auf dem iPhone ignorieren es |
| `rate(0.25..=4.0)` | Die Tonhöhe einer Stimme bleibt |
| `repeat(true)` | Beginnt am Ende wieder von vorn |

Das Bild bringt die Bedienelemente des Systems mit. Willst du eigene, blendest du sie mit `.controls(false)` aus. `bind_controls` und `bind_fit` folgen einem Zustand. Zeig einen Player immer nur an einer Stelle gleichzeitig.

## Audio abspielen

Für reines Audio nimmst du einen Player ohne `video`:

%%code 3%%

## Dem Player folgen

`status()` hält eine View während der Wiedergabe etwa viermal pro Sekunde aktuell:

- `state`: `Idle`, `Loading`, `Playing`, `Paused`, `Ended` oder `Failed`
- `position`, `duration` und `buffered` in Sekunden. `duration` ist `None`, solange die Datei noch nicht offen ist, und bei einem Livestream
- `error`: was das System gemeldet hat, gedacht für die Fehlersuche, nicht für die Anzeige in der App

Browser starten keinen Ton, bevor jemand etwas gedrückt hat. Der Grund steht dann in `error`, und der Player bleibt pausiert.

## Aufnehmen

%%code 4%%

%%code 5%%

`start` fragt bei Bedarf nach dem Mikrofon und liefert `MediaError::Denied`, wenn der Nutzer ablehnt. `status().level` geht für eine Pegelanzeige von 0 bis 1, etwa zehnmal pro Sekunde. `cancel` verwirft die Aufnahme, ebenso das Schließen des Screens.

Die Datei ist AAC in einem M4A und liegt bei den temporären Dateien der App. Verschieb sie oder lade sie hoch, wenn du sie behalten willst. Im Browser ist `path` eine `blob:`-Adresse, und `mime` nennt das Format, das auch WebM sein kann.

Unter Windows entscheiden die Datenschutzeinstellungen des Systems über das Mikrofon. Verweigern sie es, liefert `start` `MediaError::Denied`. `level` zeigt das Standardmikrofon.

## Im Hintergrund

- **iOS**: Der Player pausiert. Eine Aufnahme wächst nicht weiter, wenn das System die App anhält.
- **Android**: Der Player pausiert, auch bei einem Anruf, einem anderen Player und wenn Kopfhörer abgezogen werden. Bleibt eine App im Hintergrund, schaltet Android ihr Mikrofon stumm.
- **macOS, Windows, Web**: Der Ton läuft weiter.

Um Samples des Mikrofons, selbst erzeugten Ton und Videos aus Pixeln geht es bei [`rnkit-av`](./av.md).

Wiedergabe im Hintergrund, Bedienelemente auf dem Sperrbildschirm, Untertitel, eigenes Bild-im-Bild und geschützte Videos gehören nicht zu diesem Paket. Welche Dateien laufen, hängt vom System ab. Mit MP4, H.264 und AAC bist du auf der sicheren Seite. HLS läuft unter iOS, macOS und Android. Unter Windows und im Browser testest du deinen Stream besser vorher.
