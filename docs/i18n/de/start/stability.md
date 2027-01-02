<!-- english: b4798b1bc65a -->
# Was kompatibel bleibt

Worauf sich eine App verlassen kann, wenn sie auf ein neueres Release umsteigt.

Rust Native Kit ist noch vor 1.0. Releases einer Linie, etwa 0.4.0 und 0.4.7, passen zusammen: Eine App dieser Linie kompiliert mit jedem späteren Release daraus. Eine neue Linie wie 0.5 kann die API ändern. Jede Änderung steht dann in der [Umstiegsanleitung](./upgrade). Ab 1.0 ist die erste Zahl die Linie.

## Was dazugehört

- Alle dokumentierten Elemente von `rust-native-kit`, seine Features und die Namen in seinem Prelude. Neue Namen kommen nur mit einer neuen Linie ins Prelude, weil sie ein Modul deiner App verdecken könnten.
- Die dokumentierten Elemente von `rnkit-test` und der Pakete, die du selbst hinzufügst, etwa `rnkit-media`.
- Einstellungen in `Cargo.toml` unter `[package.metadata.rnkit]`.
- Befehle und Optionen von `rnkit` und die Felder ihrer JSON-Ausgabe. Neue Felder können dazukommen.
- Die Funktionen, die die Dateien in `hosts` aufrufen. Änderungen an diesen Dateien führt [`rnkit upgrade`](./upgrade#native-projects) zusammen.
- Die Brücke zwischen einer veröffentlichten App und ihren [Updates](../ota).

## Was nicht dazugehört

- Elemente, die nicht in der Dokumentation stehen, `__private` und Pakete, die nur das Kit selbst benutzt.
- Die erzeugten Bindings der Plattformen. Sie folgen den SDKs von Apple, Google, Microsoft und dem Web.
- Das Aussehen nativer Steuerelemente. Darüber entscheidet das System, und es ändert sich.
- Der Wortlaut von Meldungen und Logs.

## Typen, die wachsen können

Typen wie `Permission` sind `non_exhaustive`: Ein späteres Release kann einen Wert ergänzen. Gib einem `match` darauf deshalb einen `_`-Zweig.

%%code 1%%

## Wenn etwas entfernt wird

Was verschwinden soll, ist vorher mindestens eine Linie lang als veraltet markiert, und der Compiler nennt den Ersatz.

## Wie das geprüft wird

Bei jedem Push wird die öffentliche API mit dem letzten Release verglichen. Die Beispiel-Apps jenes Releases werden mit dem neuen Code gebaut und getestet, und auch der Rust-Code dieser Dokumentation wird kompiliert. Sieh dir die [Prüfungen](../../.github/workflows/checks.yml) an.
