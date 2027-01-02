<!-- english: 58308258d2c6 -->
# Schnellstart

Ein paar Befehle, und deine erste App läuft. Am schnellsten geht es im Web, denn dafür brauchst du die wenigsten Werkzeuge.

## 1. Installieren

Du brauchst [Rust](https://rustup.rs) und für das Web [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/).

%%code 1%%

`rnkit doctor` zeigt dir, welche Werkzeuge für welche Plattform schon installiert sind. Fehlt etwas, nennt es dir den passenden Befehl und führt ihn auf Wunsch gleich aus.

Du hast schon eine App? Lies erst [Umstieg auf 0.4](./upgrade), bevor du ein Projekt umstellst oder ein OTA-Update veröffentlichst.

## 2. App anlegen

%%code 2%%

Mit Pfeiltasten und Leertaste wählst du deine Plattformen aus. Die neue App hat schon zwei Tabs und einen Detail-Screen.

## 3. Starten

%%code 3%%

Statt `web` geht auch `ios`, `android`, `macos` oder `windows`. Bei iOS und Android fragt dich die CLI, auf welchem Telefon, Tablet oder Simulator die App laufen soll. Lass den Befehl laufen, ändere etwas und speichere: Die Änderung siehst du direkt in der App.

## Werkzeuge je Plattform

| Plattform | Du brauchst |
| --- | --- |
| Web | wasm-pack und das Rust-Target `wasm32-unknown-unknown` |
| iOS | Einen Mac mit Xcode |
| macOS | Einen Mac mit Xcode |
| Android | JDK 17, Android SDK 36, NDK 27.1 und Gradle 9.4.1 |
| Windows | Windows x64 mit MSVC, das Windows SDK und das .NET 8 SDK |

Genaue Versionen und Build-Ausgaben stehen unter [Projekt anlegen](projects.md).

## Weiter geht’s

- [Bau deine erste App](first-app.md), Schritt für Schritt.
- Lern, wie [Zustand](../guide/state.md) und [Layout](../guide/layout.md) funktionieren.
- Sieh dir an, [was in der neuen App steckt](projects.md#what-you-start-with).
