<!-- english: 62cf0fdf916c -->
# Übersetzungen

Zeig eine App in der Sprache des Nutzers. Das Feature schaltest du in `Cargo.toml` ein:

%%code 1%%

Leg für jede Sprache eine Datei in `locales` ab:

%%code 2%%

%%code 3%%

Aus jedem Eintrag wird eine Funktion:

%%code 4%%

- Ruf `words()` im Screen auf und die Einträge in Closures. Dann ändert sich der Text mit der Sprache.
- Ein unbekannter Eintrag oder ein fehlendes Argument kompiliert nicht. Dasselbe gilt für eine Sprachdatei mit einem Eintrag oder einem Namen in geschweiften Klammern, den die Basis nicht hat.
- Fehlt ein Text, springt die Basis ein. Das ist `en` oder die Sprache, die du angibst: `translations!("locales", base = "ko")`.
- Eine Tabelle mit `other` ist ein Plural. Seine Formen sind `zero`, `one`, `two`, `few`, `many` und `other`. Welche gilt, bestimmt `count` nach den Regeln der Sprache.
- Die Argumente stehen in alphabetischer Reihenfolge, nach `count`. Für geschweifte Klammern schreibst du <span v-pre>`{{`</span> und <span v-pre>`}}`</span>.
- `pt-BR` benutzt `pt-BR.toml`, dann `pt.toml`, dann eine andere Region des Portugiesischen und zuletzt die Basis.

## Die Sprache wählen lassen

%%code 5%%

Die App merkt sich die Auswahl. Ein zweites Fenster, das schon offen ist, übernimmt sie beim nächsten Start.

Steht `languages` in `Cargo.toml`, bieten die Einstellungen von iOS und von Android ab Version 13 eine eigene Sprache nur für diese App an. Die App folgt dieser Auswahl von selbst.
