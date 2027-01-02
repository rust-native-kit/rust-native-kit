<!-- english: d77e4cacef45 -->
# In-App-Käufe

Das Paket `rnkit-store` verkauft Produkte und Abos über den Store der Plattform: StoreKit 2 unter iOS und macOS, Google Play Billing unter Android und den Microsoft Store unter Windows. Im Web gibt es keinen solchen Store, dort antwortet jeder Aufruf mit `StoreError::Unsupported`. Das gilt auch vor macOS 12.

## Einrichten

%%code 1%%

Leg die Produkte in App Store Connect, der Play Console und dem Partner Center an. Schließ dort vorher die Verträge für kostenpflichtige Apps ab, sonst liefern die Stores keine Produkte.

- **iOS, macOS**: Schalte In-App Purchase für die Kennung ein. Teste mit einem Sandbox-Account oder TestFlight.
- **Android**: Lade einmal einen signierten Build in einen Test-Track hoch und trag dich selbst als Lizenztester ein. Die Berechtigung für die Abrechnung bringt das Paket mit.
- **Windows**: Die App muss als MSIX aus dem Store kommen. Produkte sprichst du mit ihrer Store-ID an.

## Produkte zeigen und kaufen

%%code 2%%

Zeig `product.price` unverändert an, die Währung hat der Store schon gewählt. Bei Google Play kann ein Abo mehrere Basis-Abos haben, sie stehen in `product.offers`. Übergib das Token eines davon an `Order::offer`.

`account` verknüpft den Kauf mit einem Konto deines Dienstes. Nimm eine zufällige UUID, die dein Server zum Konto speichert. Etwas anderes nimmt Apple nicht an.

## Von anderen Käufen erfahren

Verlängerungen, Käufe auf einem anderen Gerät und Zahlungen, die noch offen waren, kommen später an. Hör deshalb ab dem ersten Screen der App zu:

%%code 3%%

Derselbe Kauf kann mehrmals ankommen, auch wenn `purchase` ihn schon geliefert hat. Dein Server sollte das zweite Mal nicht als neuen Kauf behandeln.

## Jeden Kauf abschließen

Ruf `finish` auf, sobald der Kunde hat, wofür er bezahlt hat, und `consume` bei Dingen, die aufgebraucht werden, etwa Münzen. Ohne einen der beiden erstattet Google Play das Geld nach drei Tagen. Bis dahin kommt der Kauf bei jedem Start über `listen` und `purchases` zurück. Ein Absturz dazwischen kostet also nichts.

`purchases` liefert, was der Kunde gerade besitzt. Bau in die App einen Button „Käufe wiederherstellen“ ein, der `restore` aufruft. Apple verlangt ihn und zeigt dabei eine Anmeldung.

## Den Nachweis auf deinem Server prüfen

Wer eine App auf dem eigenen Gerät hat, kann sie verändern. Die Antwort des Stores in der App reicht, um einen Screen zu zeichnen, aber nicht, um etwas herauszugeben, das dich Geld kostet. Schick `purchase.proof` an deinen Server und lass ihn entscheiden:

| `store` | Was der Server tut |
| --- | --- |
| `app_store` | Mit der App Store Server Library von Apple die Signatur von `jws` bis zum Root-Zertifikat von Apple prüfen. Bundle-Kennung, Produkt und `appAccountToken` vergleichen |
| `google_play` | Die Google Play Developer API nach `token` fragen und Produkt und Konto vergleichen. `signature` signiert `purchase` mit dem Schlüssel deiner App |
| Microsoft | Der Kauf enthält keinen Nachweis. Übergib ein Ticket deines Servers an `microsoft_store_key` und frag mit dem zurückgegebenen Schlüssel den Microsoft Store |

Merk dir jede Transaktion, damit ein Nachweis nicht zwei Konten freischaltet. Abos enden, werden erstattet oder gehen in eine Kulanzfrist über, auch während die App geschlossen ist. Abonnier mit deinem Server die App Store Server Notifications und die Echtzeitbenachrichtigungen von Google Play.

## Nicht enthalten

Der Wechsel zwischen Abos bei Google Play, Werbeangebote, die ein Server signiert, Erstattungsanfragen und Zahlungen außerhalb der Stores.
