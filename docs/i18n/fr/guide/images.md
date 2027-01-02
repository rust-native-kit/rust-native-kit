<!-- english: c92bd4926c8a -->
# Images

Des images du bundle de l’app et du réseau.

Déclarez les ressources publiques sous `[package.metadata.rnkit.app]` dans le Cargo.toml de l’app, avec des chemins relatifs à la racine de l’app.

%%code 1%%

%%code 2%%

Écrivez exactement les mêmes lettres, majuscules et barres obliques aux deux endroits, et gardez les chemins sous `assets/`. Le build refuse les composants cachés, les liens symboliques, les sorties en double et les fichiers de plus de 16 Mio. Il vérifie les signatures PNG, JPEG, GIF et WebP. Le décodage dépend de l’hôte : pour la portabilité, préférez un PNG ou un JPEG fixe. Une signature correcte ne garantit pas une image valide. À l’exécution, une ressource absente ou illisible laisse vide le cadre réservé.

RNKit copie les fichiers listés dans `rnkit-images/` sous des noms portables. Le composant d’image décode à la demande et partage les entrées décodées jusqu’à leur éviction, un manque de mémoire ou un vidage explicite du cache. Les apps natives utilisent les ressources empaquetées sans autorisation réseau. Le build web garde les images séparées du Wasm. Servez tout le site, `rnkit-images/` compris, depuis une même origine. Le nom d’une ressource est tiré de son chemin : si vous remplacez un contenu au même chemin, faites revalider les fichiers ou utilisez un nom versionné. Un navigateur a besoin que le site serve l’image au premier accès.

Le [contrôle des images hors ligne](../../scripts/pictures/README.md) montre comment inspecter une version publiée et tester le même écran sur plusieurs hôtes.

## Des images dans un paquet

Un paquet de bibliothèque peut apporter ses propres images. Chaque app qui dépend de lui les embarque sans copier de fichiers. Listez-les dans le Cargo.toml du paquet, pas sous `app` :

%%code 3%%

Dans le code du paquet, nommez-les avec `asset!`. La macro vise le dossier `assets/` du paquet lui-même : un même chemin dans l’app ou dans un autre paquet n’entre donc jamais en conflit.

%%code 4%%

Le build suit les dépendances normales de l’app, y compris les paquets de crates.io, et applique les mêmes contrôles qu’aux images de l’app. Gardez `assets/` dans les fichiers publiés. Cargo l’inclut, sauf si les réglages `include` ou `exclude` du paquet l’écartent. Dans le code de l’app elle-même, continuez d’utiliser `image("assets/...")`.

## Images du réseau

%%code 5%%

Une image réserve par défaut un cadre de 48 × 48. Utilisez `.size(40)` pour un carré. `Cover` centre et recadre le contenu, `Contain` montre toute l’image. Avec `image(move || url.get())` et une chaîne réactive, le contrôle existant se met à jour. Une image indisponible laisse le cadre vide. Donnez un nom accessible à tout contenu qui a du sens.

## Pendant le chargement, et en cas d’échec

`.on_load` vous dit quand l’image est arrivée (`true`) ou n’a pas pu être chargée (`false`) : pas de réseau, pas de fichier, ou un fichier qui n’est pas une image. En attendant, affichez ce que vous voulez.

%%code 6%%

Le gestionnaire est prévenu une fois par source, même pour une image déjà chargée ou venant du bundle. Avec une source réactive, remettez votre propre état à zéro quand vous changez de source.

- Sous Android, une app a besoin de l’autorisation d’utiliser le réseau : `internet = true` sous `[package.metadata.rnkit.permissions]` dans Cargo.toml, voir [Autorisations](permissions.md). Une nouvelle app avec un hôte Android a déjà cette ligne. Sans elle, toute image du réseau échoue et le journal nomme la ligne manquante.
- Donnez une URL HTTPS absolue pour une image publique statique. En développement, le composant accepte aussi HTTP sur `127.0.0.1` et `localhost` si la politique de l’hôte le permet. Le navigateur accepte les URL blob et exige un accès CORS pour une autre origine. Cette API ne permet pas d’en-têtes de requête personnalisés. Pour un contenu qui change, utilisez des URL versionnées.
- Le [pool en Rust](../../crates/rnkit-image/src/pool.rs) partage les téléchargements en attente et les décodages selon l’URL, la taille cible en pixels et l’ajustement, sur chaque thread d’interface. Retirer la dernière liaison demande l’annulation. Un résultat tardif ne peut pas modifier une cellule recyclée. Une liste native peut garder une liaison pour une ligne préchargée ou visible récemment.
- Le cache décodé contient par défaut jusqu’à 32 Mio et 256 entrées par thread d’interface. Les entrées HTTP suivent un `max-age` explicite, plafonné à cinq minutes, et excluent `private`, `no-cache` et `no-store`. Les contrôles actifs, les tampons temporaires du décodeur et le cache HTTP consomment de la mémoire en plus. Apple et Android configurent des caches HTTP sur disque de 64 Mio. Windows et les navigateurs utilisent le cache HTTP du système. La réutilisation d’un lancement à l’autre dépend des en-têtes du serveur et de la politique de l’hôte.
- Apple utilise les miniatures d’ImageIO, Android ImageDecoder ou un BitmapFactory échantillonné, et WinUI le Windows Imaging Component. Le navigateur dessine un ImageBitmap asynchrone dans un canevas à la taille de l’appareil, puis le libère. Il peut décoder un moment la source en pleine résolution : pour de grands originaux, servez des fichiers à la taille d’une miniature.
- Dans un hôte Android personnalisé, incluez [RnkitImages.kt](../../platforms/android/rnkit-android/kotlin/dev/rnkit/RnkitImages.kt), `android.permission.INTERNET` et `com.squareup.okhttp3:okhttp:4.12.0`. Dans un hôte WinUI personnalisé, incluez [RnkitImage.cs](../../platforms/windows/rnkit-windows/RnkitImage.cs) et appelez `RnkitImage.Install(module, window)` sur le dispatcher avant le montage, avec `RnkitList.Install(module)` pour les listes. L’exemple utilise les contrôles pilotés par Rust sur les deux systèmes.

Appelez `rust_native::image_cache()` sur le thread d’interface pour gérer la réutilisation. `stats()` donne les octets décodés, le budget, le nombre d’entrées et les requêtes en attente. `set_budget(bytes)` évince aussitôt, si nécessaire, les miniatures les moins récemment utilisées. Zéro désactive la réutilisation. `clear()` garde le budget. Les requêtes lancées avant un vidage peuvent mettre à jour les vues montées sans remplir de nouveau le cache.

La première requête s’abonne aux [alertes mémoire d’iOS](https://developer.apple.com/documentation/uikit/uiapplication/didreceivememorywarningnotification), aux [événements de pression de macOS](https://developer.apple.com/documentation/dispatch/dispatchsource/makememorypressuresource%28eventmask%3Aqueue%3A%29) ou aux [callbacks mémoire d’Android](https://developer.android.com/reference/android/content/ComponentCallbacks2). Une pression élevée ou critique sous macOS, une alerte iOS ou une app Android qui cache son interface libère les images réutilisables. Les vues actives gardent les leurs. Windows et le navigateur offrent les mêmes commandes explicites du cache.

Lancez `cargo test --locked -p rnkit-image` pour les [tests du pool et des cadres](../../crates/rnkit-image/tests/pipeline.rs). Pour lancer l’[exemple à 100 000 lignes](../../examples/counter/src/lib.rs), démarrez `python3 examples/counter/photos.py` sur la machine qui sert l’adresse de bouclage de l’app. Le script sert 16 PNG générés sur le port 18637 et retarde volontairement le premier. Chaque paire de lignes voisines partage une URL. Swap ne change que la première image. Mid, End et Back mettent le recyclage à l’épreuve.

| Hôte | Lancer avec le serveur de test actif |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_history` |
| Simulateur iOS | Lancez Counter avec l’argument Xcode `-photos`. |
| Android debug | Lancez `adb -s emulator-5554 reverse tcp:18637 tcp:18637`, puis `python3 examples/counter/hosts/android/check.py emulator-5554 --photos`. Pour un usage interactif, lancez CounterActivity avec `--es screen photos`. Après le test, supprimez la redirection avec `adb -s emulator-5554 reverse --remove tcp:18637`. Seul l’exemple debug autorise HTTP vers 127.0.0.1. |
| Windows | Lancez l’exemple WinUI avec `--photos --check` dans une session de bureau interactive. |
| Web | Ouvrez [l’écran des photos](http://127.0.0.1:4173/#photos) après le [build web](../counter.md#browser). Les tests Chromium démarrent un autre serveur HTTP pour vérifier le décodage, les requêtes partagées, l’annulation et la réutilisation des lignes sur 50 000 URL distinctes. |

Les [mesures de performances de la liste de photos](../../examples/counter/bench/README.md) comparent l’ouverture, le défilement et la fermeture de la même liste avec du code direct de la plateforme.
