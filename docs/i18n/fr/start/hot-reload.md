<!-- english: 960e968f74cb -->
# Rechargement à chaud

Gardez l’app ouverte pendant que vous modifiez un écran. À chaque enregistrement, le terminal vous dit si une propriété a été corrigée sur place, si le code de l’écran a été remplacé ou si l’app native a redémarré.

%%code 1%%

Laissez la commande tourner et modifiez n’importe quel écran de `src`. Cela fonctionne sur les simulateurs, les émulateurs et les vrais téléphones.

## Essayer

Lancez l’app et ouvrez un écran. Changez ensuite une couleur, un texte ou une taille, puis enregistrez :

%%code 2%%

Appuyez quelques fois sur le bouton avant d’enregistrer : le compteur garde sa valeur.

## Ce qui se passe après un enregistrement

| Vous avez changé | Ce qui se passe | État |
| --- | --- | --- |
| Une couleur, un texte, une taille ou une marge intérieure littérale prise en charge, dans un écran ou un composant | La propriété change sur place, sans compilation | Gardé |
| Un gestionnaire, ou le corps d’un écran ou d’un composant | Le nouveau code Rust remplace l’ancien dans l’app ouverte | Un état compatible peut être restauré. Utilisez une clé nommée pour une sélection personnalisée |
| Un [module réservé aux tests](/guide/api-functions#what-a-save-does) dans l’organisation Rust standard | La surveillance ignore la modification | Gardé |
| Une fonction `#[api]` ou du [code potentiellement partagé](/guide/api-functions#what-a-save-does) | L’app native est reconstruite et relancée | Les valeurs `dev::state` compatibles peuvent être restaurées |
| Une dépendance, une image, `Cargo.toml` ou le projet natif | L’app native est reconstruite et relancée | Les valeurs `dev::state` compatibles peuvent être restaurées |

Une erreur de compilation laisse l’app telle quelle. Si le nouveau code panique au démarrage, l’app garde le dernier écran valide. Corrigez le code et enregistrez de nouveau.

Le terminal affiche `Patched` quand une propriété change et `Hot reloaded` quand le code de l’écran est remplacé. Dans les deux cas, le processus continue. Après `Hot reloaded`, la construction de l’écran et `on_appear` peuvent s’exécuter de nouveau. Pour ne jouer une animation d’ouverture qu’une fois, gardez un indicateur dans l’écran racine et vérifiez-le avant de la lancer.

Si le terminal affiche `Using native dev`, lisez la raison dans le même message. Des versions qui ne concordent pas peuvent faire passer les modifications d’écran par le build natif. Comparez `rnkit --version` dans un nouveau terminal avec `rust-native-kit` dans le `Cargo.lock` de l’app. Les versions 0.2 et 0.3, par exemple, n’utilisent pas le même protocole d’inspection. Quand un code invité déjà prêt se connecte au lancement, l’hôte retarde son propre premier écran, pour que les tâches et les abonnements de démarrage ne s’exécutent qu’une fois. Si la connexion de développement échoue, l’hôte peut toujours monter l’écran intégré. Voir [Réseau](../guide/networking.md) pour savoir qui possède une tâche et comment elle s’annule. Pour une dépendance par chemin, compilez la CLI depuis la même copie du kit. Relancez `rnkit dev` après avoir changé de version de CLI : une session ouverte continue avec le binaire qui l’a démarrée.

Le corps d’une méthode inhérente simple, sur un `#[model]` sans ambiguïté, peut être rechargé si seule l’interface l’utilise. La surveillance et le générateur de clés d’API suivent tous deux les identifiants dans les sources de l’application. Une méthode appelée par du code natif, même à travers une autre méthode, fait toujours partie de l’hôte. Les signatures, les déclarations de champs, les méthodes avec attributs et les implémentations de traits peuvent encore demander une reconstruction native.

Si le journal affiche `Native rebuild required by impl` ou nomme une fonction auxiliaire, regardez le fichier et la ligne indiqués. Un paquet qui contient `#[api]` ou `#[native_view]` peut partager du code Rust ordinaire avec l’hôte natif. Placez le code qui ne construit que de l’interface dans des fonctions `#[component]` qui renvoient `impl View`. Une liste, par exemple, peut recevoir un modèle en argument et construire les lignes, tandis que le modèle garde les données et ses méthodes. Ce déplacement peut demander une reconstruction native. Ensuite, les modifications dans ce composant se rechargent dans le même processus.

Le rechargement à chaud reste disponible avec `rnkit dev macos --locked`. La VM utilise un lockfile privé pour le projet qu’elle génère autour de votre code. Avant de compiler, la CLI compare les versions, les sources et les sommes de contrôle des paquets au lockfile de l’application. Elle résout la VM hors ligne. En cas d’échec, elle lance `cargo fetch --locked --target wasm32-unknown-unknown` sur l’application et réessaie hors ligne. Le lockfile du projet ne change pas. Une chaîne d’outils absente ou une dépendance non prise en charge peut encore imposer un build natif.

`Compiling` ne suffit pas à savoir si l’app a redémarré. Cherchez `process retained` ou un nouveau `native launch`. Voir les [diagnostics de la surveillance](../devtools.md#understand-a-native-rebuild).

## Garder une valeur à coup sûr

Lors d’un rechargement sur place, `state` peut garder un nombre, un `bool`, un `char`, une `String` ou une `Option` de l’un de ces types. Une réponse choisie avec `state(|| None::<String>)` reste par exemple choisie quand vous modifiez le bouton d’envoi. Si elle a été effacée, elle le reste, même si la valeur initiale renvoie `Some`. L’appel doit être unique parmi les vues montées et garder le même emplacement dans les sources, le même chemin d’initialisation et le même type.

Utilisez `transient_state(|| false)` pour une requête en cours et `transient_state(String::new)` pour une saisie privée. Ces valeurs n’entrent pas dans les instantanés de la VM. Les champs d’un modèle suivent la même règle avec `#[model(transient)]`. Quand la VM change, RNKit remet ensemble à zéro le travail en attente, les erreurs et la révision d’une `TaskQueue`. Un correctif de propriété garde la VM existante et ses tâches.

Pour un état dont la ligne peut changer, donnez un nom à la valeur.

%%code 3%%

Lors d’un redémarrage automatique, l’écran en cours transmet les petites valeurs `dev::state` au build suivant. Utilisez une clé unique et gardez le même type et la même version. Augmentez le `1` quand la signification change. N’y mettez aucune donnée sensible. Les valeurs nommées ont besoin de `Display` et de `FromStr`. La récupération automatique d’une `Option` ne vaut que pour les rechargements sur place. Les [limites au redémarrage](run.md) sont de 8 Kio par valeur et de 64 Kio au total. Un `state` ordinaire repart de zéro après un redémarrage. Appuyez sur `R` pour réinitialiser les deux.

## Ce que le code rechargé peut utiliser

Après un enregistrement, le code de vos écrans s’exécute dans l’app ouverte. Il dispose des vues du kit, de l’état, de la navigation, de `device`, ainsi que de `task`, `sleep`, `resource` et `async_action`. Pendant une session de développement, `compute` et un `#[worker]` s’exécutent immédiatement sur le thread d’interface ; l’app finie confie ce travail à un autre thread.

`SystemTime::now()` demande l’heure actuelle à l’app. `Instant::now()` utilise une horloge monotone : changer l’heure de l’appareil ne perturbe donc pas les minuteurs. Un exemple avec `chrono::Local` se trouve dans [l’heure locale](/guide/api-functions#show-the-device-s-local-time).

Une bibliothèque qui ouvre des sockets ou des fichiers, ou une base de données, ne peut pas s’exécuter là. Mettez le code qui l’utilise dans une fonction marquée [`#[api]`](/guide/api-functions). Cette fonction reste dans l’app telle qu’elle a été construite ; vos écrans l’appellent et continuent de se recharger. Si vous la modifiez, l’app est reconstruite et `rnkit dev` le signale.

Un contrôle de la plateforme, comme un interrupteur AppKit, peut participer au rechargement à chaud grâce à [`#[native_view]`](../native/index.md#hot-reload-for-a-platform-view). L’écran et ses gestionnaires se rechargent sur place. Modifier la fabrique enregistrée reconstruit l’app. Les closures de plateforme non enregistrées peuvent toujours demander un build natif.

## Touches

| Touche | Ce qu’elle fait |
| --- | --- |
| `r` | Recompile les sources et recharge l’app en gardant son état |
| `R` | Reconstruit l’app native et la démarre à neuf |
| `d` | Ouvre [DevTools](../devtools.md) |
| `q` | Arrête la session |

## Comment ça marche

`rnkit dev` compile vos écrans en WebAssembly et les exécute dans l’app déjà ouverte. Les contrôles à l’écran restent natifs. `rnkit run` et `rnkit build` compilent tout en code machine et laissent de côté le code de rechargement.

Une session de développement est donc plus lente que l’app finie. Mesurez la vitesse avec `rnkit run ios --release`.

[Lancer et modifier une app](run.md) donne les détails sur les appareils, les journaux et les limites. Le même interpréteur peut aussi apporter des [mises à jour à une app publiée](../ota.md).
