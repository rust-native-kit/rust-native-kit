<!-- english: 5382d01878a7 -->
# Bestenlisten und Erfolge

Das Paket `rnkit-scores` schickt Punktestände und Erfolge unter iOS und macOS an Game Center und unter Android an Google Play Games. Windows, Linux und das Web haben keinen solchen Dienst, dort antwortet jeder Aufruf mit `ScoresError::Unsupported`. Das gilt auch vor macOS 12.

## Einrichten

%%code 1%%

- **iOS, macOS**: Schalte Game Center für die Kennung ein und leg Bestenlisten und Erfolge in App Store Connect an.
- **Android**: Leg das Spiel in der Play Console unter Play Games Services an und hinterleg dort die Signatur des Builds. Meldest du einen Erfolg in Teilen, mach ihn inkrementell mit 100 Schritten.

## Benutzen

%%code 2%%

Ruf `sign_in` einmal beim Start des Spiels auf. Ist niemand angemeldet, antwortet jeder andere Aufruf mit `ScoresError::SignedOut`, und das Spiel läuft weiter. `show_board` und `show_achievements` öffnen die Seiten, die das System zeichnet.

Ein Punktestand kommt vom Gerät des Spielers und lässt sich deshalb fälschen. Prüf alles, was einen Wert hat, auf deinem eigenen Server.
