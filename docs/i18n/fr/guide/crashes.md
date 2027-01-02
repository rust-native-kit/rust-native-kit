<!-- english: 6c07e18700e8 -->
# Rapports de plantage

Découvrez ce qui s’est mal passé dans une app déjà entre les mains de vos utilisateurs. Ajoutez `"crash"` aux fonctionnalités de `rust-native-kit`.

%%code 1%%

`send_report` est votre propre [fonction d’API](api-functions.md). Rien ne quitte l’appareil tout seul, et les rapports y restent jusqu’à `forget`. Les 20 plus récents sont gardés.

| | Panique dans Rust | Plantage hors de Rust | L’app ne répond plus |
| --- | --- | --- | --- |
| iOS, macOS | oui | oui, par MetricKit | oui |
| Android | oui | oui, à partir d’Android 11 | oui, à partir d’Android 11 |
| Windows | oui | non | non |
| Web | oui | erreurs des scripts | non |

- `kind` vaut `Panic`, `Native`, `Hang` ou `Script`. Une panique à laquelle l’app a survécu, comme dans une tâche échouée, est signalée elle aussi.
- Le système ne signale un plantage natif qu’à un démarrage suivant, et le rapport d’Apple peut se faire attendre un peu. Consultez de nouveau `pending` plus tard ou au prochain démarrage.
- Sous Android, une panique qui a mis fin à l’app peut apparaître deux fois : une fois depuis Rust et une fois depuis le système.
- Le message d’une panique peut contenir ce que votre app y a mis. Relisez vos propres paniques pour ne pas envoyer de données personnelles à un serveur, et déclarez les données de plantage dans les informations de confidentialité des stores.

## Lire une trace

Une app publiée ne contient aucun nom. Chaque ligne donne le fichier et l’adresse à l’intérieur :

%%code 2%%

Cherchez l’adresse dans les symboles du même build. Sur les systèmes Apple, utilisez `atos -o App.app.dSYM/Contents/Resources/DWARF/App -arch arm64 -offset 0x1a2b3c`, et sous Android `llvm-symbolizer --obj=<unstripped library> 0x1a2b3c`.
