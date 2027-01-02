<!-- english: 77bd63934e30 -->
# Schriften

Eigene Schriften der App sowie Schriftart, Zeilenhöhe und Zeichenabstand eines Textes.

Trag die Schriftdateien unter `[package.metadata.rnkit.app]` in der Cargo.toml der App ein. Die Pfade gelten relativ zum Wurzelordner der App.

%%code 1%%

Eine Schrift sprichst du mit ihrer Familie an. Welche Datei benutzt wird, ergibt sich aus der Stärke des Textes.

%%code 2%%

Der Build liest Familie und Stärke aus jeder Datei und gibt sie aus:

%%code 3%%

Nimm die Familie, die in dieser Zeile steht. Gemeint ist die typografische Familie der Schrift, die für leichtere und fettere Dateien dieselbe ist. Der Dateiname spielt keine Rolle.

Eine Familie, die die App nicht aufführt, ist eine Systemschrift, zum Beispiel `Georgia`. Kennt auch das System sie nicht, erscheint der Text in der Standardschrift der Plattform.

## Zeilenhöhe und Zeichenabstand

%%code 4%%

Beide Angaben sind in Punkten und funktionieren mit jeder Schrift, auch ohne `.font(...)`. Ein negativer Zeichenabstand rückt die Buchstaben enger zusammen.

## Unterstreichen und Durchstreichen

`.underline()` zieht eine Linie unter die Buchstaben, `.strikethrough()` eine hindurch. Ein Screenreader erwähnt beides nicht. Bedeutet durchgestrichener Text, dass etwas wegfällt, sag das auch im Text daneben.

## Regeln für die Dateien

- TrueType- und OpenType-Dateien mit einem Schnitt: `.ttf` und `.otf`. Sammlungen (`.ttc`) und Webfonts (`.woff2`) werden abgelehnt.
- Die Pfade liegen unter `assets/`. Eine Datei darf höchstens 32 MiB groß sein.
- Für jede Stärke und Neigung einer Familie gibt es eine Datei. Eine zweite mit derselben Familie, Stärke und Neigung lehnt der Build ab.
- Fehlt der Familie eine Stärke, nimmt der Text die nächstliegende.

## Wo der Build sie ablegt

RNKit kopiert die Dateien nach `rnkit-fonts/`, mit Namen, aus denen Familie und Stärke hervorgehen.

| Plattform | So findet die App eine Schrift |
| --- | --- |
| iOS | `UIAppFonts` in der Info.plist |
| macOS | `ATSApplicationFontsPath` in der Info.plist |
| Android | `assets/rnkit-fonts/` |
| Windows | `rnkit-fonts/` neben dem Programm |
| Web | `rnkit-fonts.css` mit einem `@font-face` pro Datei |

Schreib `UIAppFonts` und `ATSApplicationFontsPath` nicht selbst in die plist-Tabelle der Cargo.toml, das übernimmt der Build.

Im Web lieferst du `rnkit-fonts/` und `rnkit-fonts.css` mit dem Rest der Website aus. Bis die Datei geladen ist, erscheint der Text in der Ersatzschrift.

## Schriften in einem Paket

Ein Bibliothekspaket trägt seine Schriften unter `[package.metadata.rnkit]` ein. Jede App, die davon abhängt, bekommt sie.

%%code 5%%

Im Code des Pakets und in dem der App sprichst du die Familie gleich an.

## Lizenzen

Eine Schriftdatei in einer App ist eine Kopie, die du weitergibst. Prüf, ob die Lizenz das Einbetten in eine Anwendung erlaubt.
