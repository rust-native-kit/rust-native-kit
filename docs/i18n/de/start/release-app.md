<!-- english: 81c4fc80910a -->
# App veröffentlichen

So signierst du eine App für einen Store oder für andere Computer und prüfst sie vor dem Upload.

## Erst prüfen

%%code 1%%

Der Befehl nennt alles, was ein Store ablehnen oder Nutzern auffallen würde: die Kennung aus der Vorlage, das Icon des Kits, einen fehlenden Schlüssel oder eine Variable, die auf deinen eigenen Computer zeigt. Zeilen mit `!` sind Hinweise, Zeilen mit `✗` verhindern das Release. Solange es davon noch eine gibt, endet der Befehl mit einem Fehler.

Gib die Umgebung an, die du veröffentlichst: `rnkit doctor ios --release --env staging`.

## Die Version erhöhen

%%code 2%%

`version` ist die Nummer, die Nutzer sehen. `build` zählt die Uploads, und jeder Store nimmt eine Nummer nur einmal an. Siehe [App-Einstellungen](settings.md#identifier-and-version).

## Signieren

%%code 3%%

Ohne `--signed` bleibt die Ausgabe wie bisher unsigniert.

### iOS

%%code 4%%

Xcode signiert die App und legt fehlende Zertifikate oder Profile an. Melde dich dafür einmal in Xcode unter Settings, Accounts an. Auf einem Server gibst du stattdessen einen Schlüssel von App Store Connect an:

| Variable | Wert |
| --- | --- |
| `RNKIT_APPLE_KEY` | Pfad der `.p8`-Datei |
| `RNKIT_APPLE_KEY_ID` | ID des Schlüssels |
| `RNKIT_APPLE_KEY_ISSUER` | Aussteller des Schlüssels |

Die `.ipa` schickst du mit [Transporter](https://apps.apple.com/app/transporter/id1450874784) ab. RNKit lädt nichts hoch.

Jeder iOS-Build enthält ein [Privacy Manifest](https://developer.apple.com/documentation/bundleresources/privacy-manifest-files) mit den Systemfunktionen, die das Kit benutzt. Was deine App erhebt, ergänzt du unter den Namen, die Apple dafür vorgibt:

%%code 5%%

Liegt im Xcode-Projekt des Hosts eine `PrivacyInfo.xcprivacy`, ersetzt sie die erzeugte.

### Android

Den Upload-Schlüssel legst du einmal an. Bewahr eine Kopie auf, denn Google Play nimmt spätere Uploads nur mit demselben Schlüssel an.

%%code 6%%

%%code 7%%

Das Passwort gehört nie in eine Datei. Setz `RNKIT_ANDROID_STORE_PASSWORD` und, falls der Schlüssel ein eigenes hat, `RNKIT_ANDROID_KEY_PASSWORD`. Dein Host kann `signingConfig` auch selbst setzen, dann lässt du die Tabelle weg. In beiden Fällen prüft RNKit am Ende die Signatur.

### macOS

Für eine App außerhalb des App Store gibst du ein Developer-ID-Zertifikat aus `security find-identity -v -p codesigning` an:

%%code 8%%

Außerdem muss Apple die App prüfen, sonst warnt macOS die Nutzer davor. Speichere den Account mit `xcrun notarytool store-credentials notes` und baue dann mit `RNKIT_NOTARY_PROFILE=notes`. RNKit wartet auf die Antwort und heftet sie an die App.

### Windows

%%code 9%%

Alle drei Angaben stehen im Partner Center. Der Microsoft Store signiert das Paket selbst, dort reicht also ein unsigniertes MSIX. Für andere Downloads setzt du `RNKIT_WINDOWS_CERTIFICATE` auf eine `.pfx`-Datei, deren Antragsteller dem `publisher` entspricht, und `RNKIT_WINDOWS_CERTIFICATE_PASSWORD` auf ihr Passwort.

## Symbole aufbewahren

Heb für jedes Release die dSYM von iOS, die `mapping.txt` von Android und die Bibliothek mit Symbolen auf. Ohne sie ist ein [Absturzbericht](../guide/crashes.md) kaum zu lesen.
