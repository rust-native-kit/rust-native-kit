<!-- english: ea08d587e29b -->
# Deine erste App

Du baust einen Zähler und änderst ihn, während er läuft. Als Grundlage dient das Projekt aus dem [Schnellstart](quick-start.md).

## Einen Screen schreiben

Die Tabs der App stehen in `src/app.rs`, und jeder Screen hat einen eigenen Ordner in `src/screens`. Ersetze den Inhalt von `src/screens/home/mod.rs` durch diesen Code:

%%code 1%%

Starte `rnkit dev web` und probier die Buttons aus. Die mitgelieferten Tests suchen noch nach dem alten Screen. Pass sie an deinen eigenen an oder lösch sie.

- `#[screen]` kennzeichnet eine Funktion, die einen Screen zurückgibt. Sie läuft einmal, wenn der Screen geöffnet wird.
- `state(|| 0)` legt einen Wert an, der zum Screen gehört. Du kannst `count` in beliebig viele Closures kopieren.
- `col!` und `row!` ordnen ihre Kinder in einer Spalte und einer Zeile an.
- `text(move || ...)` liest `count`. Ein Klick aktualisiert deshalb nur diesen einen Text, die Buttons bleiben, wie sie sind.

## Im laufenden Betrieb ändern

Lass `rnkit dev` weiterlaufen. Füg in `row!` einen dritten Button hinzu und speichere:

%%code 2%%

Der Button erscheint in der offenen App. Kompiliert der Code nicht, bleibt der letzte funktionierende Screen stehen, und der Fehler steht im Terminal. Behebe ihn und speichere noch einmal.

## Wiederverwenden

Mach aus der Zeile eine Komponente mit einstellbarer Schrittweite:

%%code 3%%

Im Screen rufst du sie mit `stepper(count, 1)` und `stepper(count, 10)` auf. Beide ändern dieselbe Zahl.

## Auf dem Telefon starten

%%code 4%%

Derselbe Code nutzt jetzt Steuerelemente von UIKit oder Android. Ein echtes iPhone braucht den Entwicklermodus und ein Apple-Development-Zertifikat. Mehr über Geräte steht unter [App starten und bearbeiten](run.md).

## Weiter geht’s

- Mit [Zustand](../guide/state.md) teilst du Daten zwischen Screens.
- Mit [Navigation](../guide/navigation.md) kommen Tabs und Detail-Screens dazu.
- Mit [Testen](../testing.md) prüfst du die App auf jeder Plattform.
