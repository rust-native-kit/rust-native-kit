<!-- english: 54981f272333 -->
# Befehle

Alle Befehle beginnen mit `rnkit game`. In einem Projektordner gelten sie für dieses Projekt, sonst gibst du es mit `--project PATH` an. Alle Optionen zeigt `--help`.

| Befehl | Was er tut |
| --- | --- |
| `init NAME` | Legt ein Projekt an. `--dimension 3d`, `--player`, `--touch`, `--tiles`, `--landscape`, `--multiplayer`, `--hz 120` |
| `add` | Fügt die Engine zu einer App hinzu |
| `run` | Spielt die gespeicherte Szene. `--pair` startet zwei Spieler und einen Server. |
| `studio` | Öffnet den Editor. `--with-game` bindet deinen Rust-Code ein, `--check` prüft die Szene ohne Fenster. |
| `level NAME` | Fügt eine Szene hinzu. `--from main` kopiert eine vorhandene, ohne Namen werden alle aufgelistet. |
| `test` | Führt die Tests aus. `--input-script FILE` spielt aufgezeichnete Eingaben ab. |
| `doctor` | Findet, was fehlt oder falsch ist. `--target android`, `--json` |
| `build` | Baut eine App. `--target macos`, `windows`, `ios`, `ios-sim`, `android` |
| `profile` | Misst die Frames |
| `report` | Zeigt und vergleicht Messungen |
| `server` | Startet den Server eines Mehrspieler-Projekts |
| `sync` | Aktualisiert `Cargo.lock` nach einer Änderung in `Cargo.toml` |
| `import` | Liest eine Karte aus Tiled oder LDtk ein |
| `tiles` | Schreibt eine große Kachelebene als Datei, die stückweise geladen wird |

## Die Werkzeuge

Editor und Packager sind eigene Programme. Der erste Befehl, der eines davon braucht, installiert es von crates.io nach `~/.rnkit/tools`. Jede Version von `rnkit` hat dort ihre eigenen, alte Projekte funktionieren also weiter. Einen anderen Ort legst du mit `RNKIT_HOME` fest.

## Aktualisieren

%%code 1%%

Trag danach in `Cargo.toml` für `rnkit-game` dieselbe Version ein und führ `rnkit game sync` und `rnkit game test` aus.
