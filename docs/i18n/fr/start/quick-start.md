<!-- english: 58308258d2c6 -->
# Démarrage rapide

Créez une app et ouvrez-la en quelques commandes. Pour un premier essai, choisissez le web : c’est la cible qui demande le moins d’outils.

## 1. Installer

Il vous faut [Rust](https://rustup.rs) et, pour la cible web, [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/).

%%code 1%%

`rnkit doctor` montre les outils installés pour chaque plateforme. S’il en manque un, la commande affiche comment l’installer et propose de s’en charger.

Vous avez déjà une app ? Lisez [Passer à la version 0.4](./upgrade) avant de migrer un projet ou de publier une mise à jour à distance.

## 2. Créer une app

%%code 2%%

Choisissez vos plateformes avec les flèches et la barre d’espace. Vous obtenez une app avec deux onglets et un écran de détail.

## 3. La lancer

%%code 3%%

Remplacez `web` par `ios`, `android`, `macos` ou `windows` selon la plateforme. Pour iOS et Android, la CLI vous demande quel téléphone, quelle tablette ou quel simulateur utiliser. Laissez la commande tourner et enregistrez un fichier : le changement apparaît dans l’app.

## Outils nécessaires par plateforme

| Plateforme | Ce qu’il vous faut |
| --- | --- |
| Web | wasm-pack et la cible Rust `wasm32-unknown-unknown` |
| iOS | Un Mac avec Xcode |
| macOS | Un Mac avec Xcode |
| Android | JDK 17, Android SDK 36, NDK 27.1 et Gradle 9.4.1 |
| Windows | Windows x64 avec MSVC, le SDK Windows et le SDK .NET 8 |

Les versions exactes et les fichiers produits sont décrits dans [Créer un projet](projects.md).

## Et ensuite

- [Créez votre première app](first-app.md) pas à pas.
- Découvrez comment fonctionnent [l’état](../guide/state.md) et la [mise en page](../guide/layout.md).
- Regardez [ce que contient la nouvelle app](projects.md#what-you-start-with).
