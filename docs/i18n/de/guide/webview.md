<!-- english: c25815b49d5c -->
# Webseiten in der App

Das Paket `rnkit-webview` zeigt eine Webseite oder dein eigenes HTML als Teil eines Screens, mit der Web-View der jeweiligen Plattform.

| Plattform | View |
| --- | --- |
| iOS, macOS | `WKWebView` |
| Android | `android.webkit.WebView` |
| Windows | `WebView2` |
| Web | Ein `<iframe>`, das weniger kann. Siehe [Im Browser](#in-a-browser) |

Willst du nur auf eine Website verweisen, genügt `device::open_link` ganz ohne Paket. Die Google-Anmeldung ist in einer Web-View nicht erlaubt.

%%code 1%%

## Eine Seite zeigen

%%code 2%%

Eine Seite hat keine eigene Größe, gib der View also eine. Die Quelle ist eine Funktion: Ändert sich darin ein Zustand, lädt die View die neue Seite. `WebSource::html(html)` zeigt HTML aus der App, und mit `.base(url)` legst du fest, wo dessen relative Links beginnen.

`page` ist ein kleiner Wert, den du in Handler kopierst. Er bietet `back`, `forward`, `reload` und `stop`. Solange die View nicht auf dem Bildschirm ist, liefern sie `WebError::NotShown`.

## Der Seite folgen

| `WebEvent` | Wann |
| --- | --- |
| `Started { url }` | Eine Seite beginnt zu laden |
| `Finished { url, back, forward }` | Sie ist geladen. Die beiden Flags sagen, ob es ein Zurück oder Vorwärts gibt |
| `Failed { url, message }` | Die Seite selbst wurde nicht geladen. Ein fehlendes Bild wird nicht gemeldet |
| `Title(text)` | Der Titel hat sich geändert |
| `Message { text, origin }` | Die Seite hat eine Nachricht geschickt |
| `Outside(url)` | Ein Link, den die Regel nicht in der View hält |

## Welche Links in der View bleiben

- `Links::all()` hält jede Webadresse in der View. Das ist der Standard.
- `Links::only(["example.com", "*.example.com"])` hält nur diese Hosts darin. `*.` umfasst die Subdomains, aber nicht den Host selbst.
- `.report_only()` gibt dir die übrigen Links als `WebEvent::Outside`, ohne sie zu öffnen.

Ein Link außerhalb der Regel öffnet sich im Browser, wenn er mit `http`, `https`, `mailto`, `tel` oder `sms` beginnt. Andere Adressen werden nur gemeldet, denn sonst könnte eine Seite damit jede beliebige App starten. Ein Link, der ein neues Fenster verlangt, öffnet sich in derselben View.

## Mit der Seite sprechen

`evaluate` führt JavaScript aus und liefert den letzten Wert als JSON:

%%code 3%%

Die Seite schickt mit `rnkit.postMessage("saved")` einen Text, und du bekommst `WebEvent::Message`. Das kann jede Seite aufrufen, die in der View geöffnet wird. Prüf also `origin`, bevor du auf eine Nachricht reagierst.

Wirft ein Skript einen Fehler, bekommst du unter iOS, macOS, Windows und bei eigenem HTML im Browser `WebError::Script`. Android antwortet mit `null`. Nachrichten brauchen unter Android eine Android System WebView, die Listener für Webnachrichten unterstützt. Bei einer älteren hat die Seite kein `rnkit`-Objekt.

## Im Browser

Ein Browser lässt eine Website nicht in eine andere hineingreifen. Bei einer Adresse auf einer fremden Website liefern `back`, `forward`, `stop` und `evaluate` deshalb `WebError::Unsupported`. `Title`, `Failed` und die Linkregel funktionieren nicht, und `reload` kehrt zur ersten Adresse zurück. So eine Seite schickt Nachrichten mit `parent.postMessage("saved", "https://your-app.example")`. Eine Website kann sich auch weigern, in einem Frame angezeigt zu werden.

Dein eigenes HTML läuft in einer Sandbox ohne Zugriff auf deine Website. `evaluate`, Titel, Nachrichten und die Linkregel funktionieren dort.

## Wenn der Screen schließt

Die View hält die Seite an und gibt ihren Speicher frei. Unter Android pausiert die Seite auch, solange die App im Hintergrund ist. Die anderen Systeme pausieren sie von selbst.

Cookies bleiben im Speicher der App, getrennt von denen des Browsers. Unter Windows liegen sie in `%LOCALAPPDATA%\rnkit`. Windows 11 bringt die WebView2-Runtime mit. Ein älteres Windows braucht eventuell den [Installer von Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/).
