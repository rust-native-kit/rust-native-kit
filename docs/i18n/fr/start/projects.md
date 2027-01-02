<!-- english: 038210911216 -->
# Créer un projet

Ce que crée `rnkit init`, les outils de build de chaque plateforme et les modèles de départ.

Installez la CLI avec `cargo install rnkit`. Les nouvelles apps utilisent alors les crates publiées de la même version. Une CLI compilée depuis une copie du dépôt avec `./scripts/install.sh` pointe au contraire vers cette copie par des chemins locaux : ne supprimez pas le dossier. Pour choisir vous-même, passez `--registry` ou `--kit-path PATH`. La [publication à blanc](../release.md) permet d’essayer des versions Cargo exactes avec des crates empaquetées en local.

%%code 1%%

Dans un terminal interactif, lancez `rnkit init my-app` et choisissez les plateformes avec les flèches, Espace et Entrée. `--targets` saute cette étape, et `--id com.example.reader` définit l’[identifiant pour les stores](settings.md#identifier-and-version). L’app par défaut a deux onglets, Home et Docs. Pour créer le projet dans le dossier courant, utilisez `rnkit init . --name reader --targets web`. Chaque app reçoit un [AGENTS.md et une connexion pour les assistants IA](ai.md). Passez `--no-ai` si vous n’en voulez pas. La commande vérifie les conflits avant d’écrire quoi que ce soit. Si la CLI a été compilée ailleurs, indiquez `--kit-path <checkout>`. Gardez ensuite le SDK et l’app aux mêmes emplacements relatifs, ou corrigez les chemins des dépendances locales du workspace dans Cargo.toml.

La CLI, le README généré et le guide pour assistants proposent la première cible choisie si elle peut se construire sur votre système. Sinon, ils proposent la version de bureau locale, puis une autre cible choisie que ce système prend en charge. `rnkit doctor <platform>` vérifie les outils.

Commencez par les plateformes dont vous avez besoin. Pour en ajouter plus tard, lancez `rnkit target add ios,android` dans le dossier de l’application. La commande conserve les hôtes existants, les sources et vos réglages de profil. Si un nouveau fichier entre en conflit avec un fichier existant, elle s’arrête avant d’installer les hôtes demandés. Pour résoudre les nouvelles dépendances avant d’utiliser `--locked`, lancez `rnkit check --target ios` avec la bonne chaîne d’outils, ou `cargo generate-lockfile`. Relisez le lockfile obtenu.

La nouvelle application a son propre workspace Cargo. Chaque [point d’entrée natif](../../tools/rnkit-build/templates/hosts) est lié à la même crate d’app. Commencez par l’[écran Home](../../tools/rnkit-build/templates/app/src/screens/home/mod.rs). L’[entrée de l’app](../../tools/rnkit-build/templates/app/src/app.rs) générée relie les onglets et leurs routes.

Lancez `rnkit doctor` depuis n’importe quel dossier pour voir ce que demande chaque plateforme. Dans une app, la commande vérifie aussi les réglages et les fichiers d’hôte du projet. Elle trouve le SDK Android, le JDK et Gradle là où Android Studio, Homebrew et le wrapper Gradle les installent : `ANDROID_HOME` et `JAVA_HOME` sont donc facultatifs. Les scripts d’installation ajoutent au besoin le dossier des binaires de Cargo au PATH de l’utilisateur. Si Cargo est déjà dans le PATH, vous pouvez aussi utiliser `cargo install --locked --path tools/rnkit`.

| Plateforme | Développer | Construire la version à publier |
| --- | --- | --- |
| iOS | `rnkit dev ios` | `rnkit build ios` |
| Android | `rnkit dev android` | `rnkit build android` |
| macOS | `rnkit dev macos` | `rnkit build macos` |
| Windows | `rnkit dev windows` | `rnkit build windows` |
| Web | `rnkit dev web` | `rnkit build web` |

Utilisez `--debug` pour obtenir un artefact non optimisé. Un build n’installe jamais d’app. L’ancienne forme `rnkit build --target PLATFORM` garde son mode debug par défaut et vise le simulateur iOS.

S’il n’y a qu’une plateforme, `rnkit build` la choisit automatiquement. S’il y en a plusieurs, utilisez `--target` ou le sélecteur du terminal. En dehors de l’application, passez `--manifest-path <app>/Cargo.toml`. Avant d’utiliser `--locked`, lancez une fois `cargo generate-lockfile` ou `cargo test` et commitez Cargo.lock. Cette option vérifie le lockfile de Cargo. Les outils natifs résolvent leurs propres dépendances. Les commandes qui nomment directement la plateforme, comme `rnkit build ios`, produisent des builds release. Ajoutez `--debug` pour déboguer. L’ancienne forme avec `--target` reste en debug par défaut. Le build affiche le chemin de l’artefact sous `target/rnkit` et vous laisse l’installer et le lancer.

| Cible | Outils de build utilisés au départ | Résultat |
| --- | --- | --- |
| macos | Mac avec Xcode et la chaîne d’outils Rust native | .app AppKit avec une signature ad hoc locale |
| ios | Mac avec Xcode et `aarch64-apple-ios` | .app non signée pour appareil. Utilisez `--simulator` avec `aarch64-apple-ios-sim` pour un build de simulateur |
| android | `aarch64-linux-android`, JDK 17, SDK 36, NDK 27.1.12297006, Gradle 9.4.1 | APK ARM64 pour l’API 28 et au-delà par défaut. [Choisir d’autres ABI](../release.md#android-cpu-targets). Utilisez `--release --android-bundle` pour un AAB. Les builds release ne sont pas signés par défaut |
| windows | Windows x64 avec MSVC, le SDK Windows, .NET 8 Desktop et `x86_64-pc-windows-msvc` | App.exe WinUI et ses fichiers à côté. Utilisez `--release --windows-msix` pour un [MSIX non signé](../release.md#windows-packages) ou `--release --windows-portable` pour un ZIP avec les runtimes |
| web | `wasm32-unknown-unknown` et wasm-pack | Servez en HTTP le dossier du site affiché |

Pour Android, définissez `ANDROID_HOME` et, si vous le souhaitez, `ANDROID_NDK_HOME`. Le build utilise l’exécutable indiqué dans `GRADLE`, un wrapper ajouté à l’hôte ou le Gradle du PATH. Le projet de départ déclare sa MainActivity dans le manifeste et l’enregistre en Rust avec `components!`. Sous iOS, modifiez le delegate Swift dans App.swift. Sous macOS, l’entrée Rust appelle AppKit par `macos::run_with_window`.

La CLI construit les workspaces créés par `init`. Les projets natifs existants, dont le compteur ci-dessous, gardent leurs propres commandes.

## Ce que contient le projet de départ

La nouvelle app a deux onglets, Home et Docs, et un écran de détail qui s’ouvre depuis Home. Elle suit le mode clair ou sombre.

| Fichier | Son contenu |
| --- | --- |
| `src/app.rs` | L’écran racine qui compose l’app |
| `src/screens/home/mod.rs` | Le point d’entrée `#[screen]` de Home |
| `src/screens/details/mod.rs` | L’écran de détail et son action de retour |
| `src/screens/docs/mod.rs` | L’onglet Docs |
| `src/screens/docs/link.rs` | Le `#[component]` d’un lien vers la documentation |
| `src/router/tabs.rs` | Les onglets avec leurs titres et leurs icônes |
| `src/router/routes.rs` | Les adresses, comme `/home/details` |
| `src/components/` | Ce que les écrans partagent |
| `src/theme.rs` | Les couleurs des modes clair et sombre |
| `tests/ui.rs` | Le test `open_details` qui pilote l’app en cours d’exécution |

### Ajouter une fonctionnalité

Gardez chaque écran dans `src/screens/<name>/mod.rs`. Un composant utilisé par un seul écran va dans un fichier voisin. Par exemple, `screens/docs/mod.rs` déclare `mod link;` pour utiliser le lien de `screens/docs/link.rs`. Les contrôles communs à plusieurs écrans vont dans `src/components/`.

L’élément partagé `page` donne à chaque écran une marge intérieure horizontale de 20 unités. Son contenu utilise `.fill_width().max_width(480)`. Le parent natif le mesure à la première image et à chaque redimensionnement, y compris pendant le rechargement à chaud.

Ajoutez les modules suivants quand la fonctionnalité a besoin d’un état partagé ou de code natif. Déclarez-les dans `src/lib.rs` avec `mod models;` et `mod api;`.

| À ajouter au besoin | Exemple |
| --- | --- |
| `src/models/inbox.rs`, exporté par `src/models/mod.rs` | Définissez `#[model] struct Inbox` et un `impl Inbox` avec une méthode `mark_read`. Un bouton peut appeler `model::<Inbox>().mark_read(id)`. |
| `src/api.rs` | Placez ici les fonctions `#[api]`. Utilisez `Service` pour un client natif partagé et `Callback::forward` pour suivre ses changements. |

Voir [les méthodes de modèle et les enregistrements ordonnés](../guide/state.md#model-methods-and-ordered-saves) et [les services natifs](../guide/api-functions.md#open-a-native-service). Ces emplacements ne sont qu’une convention : les mêmes macros fonctionnent dans un projet existant organisé autrement.

L’app contient un `AGENTS.md` pour les [assistants IA](ai.md). Après avoir changé de cibles, lancez `rnkit ai` pour mettre à jour les commandes qu’il cite.
