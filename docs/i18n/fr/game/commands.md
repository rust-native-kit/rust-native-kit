<!-- english: 54981f272333 -->
# Commandes

Toutes commencent par `rnkit game`. Dans le dossier d’un projet, elles utilisent ce projet. Sinon, passez `--project PATH`. Ajoutez `--help` pour voir toutes les options.

| Commande | Ce qu’elle fait |
| --- | --- |
| `init NAME` | Crée un projet. `--dimension 3d`, `--player`, `--touch`, `--tiles`, `--landscape`, `--multiplayer`, `--hz 120` |
| `add` | Ajoute le moteur à une app |
| `run` | Joue la scène enregistrée. `--pair` ouvre deux joueurs et un serveur. |
| `studio` | Ouvre l’éditeur. `--with-game` inclut votre code Rust, `--check` vérifie la scène sans fenêtre. |
| `level NAME` | Ajoute une scène. `--from main` copie une scène existante. Sans nom, la commande les liste toutes. |
| `test` | Exécute les tests. `--input-script FILE` joue des entrées enregistrées. |
| `doctor` | Trouve ce qui manque ou ce qui pose problème. `--target android`, `--json` |
| `build` | Crée une app. `--target macos`, `windows`, `ios`, `ios-sim`, `android` |
| `profile` | Mesure la durée des images |
| `report` | Affiche et compare les mesures |
| `server` | Démarre le serveur d’un projet multijoueur |
| `sync` | Met à jour `Cargo.lock` après un changement dans `Cargo.toml` |
| `import` | Lit une carte de Tiled ou de LDtk |
| `tiles` | Écrit une grande couche de tuiles dans un fichier lu par morceaux |

## Les outils

L’éditeur et l’empaqueteur sont des programmes à part. La première commande qui en a besoin les installe depuis crates.io dans `~/.rnkit/tools`. Chaque version de `rnkit` a les siens, un ancien projet continue donc de fonctionner. Définissez `RNKIT_HOME` pour les garder ailleurs.

## Mettre à jour

%%code 1%%

Mettez ensuite la version de `rnkit-game` dans `Cargo.toml` au même numéro, et lancez `rnkit game sync` et `rnkit game test`.
