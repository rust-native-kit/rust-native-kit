<!-- english: c99d192d0b79 -->
# Fonctions d’API, fichiers et bases de données

Marquez une fonction avec `#[api]` quand elle utilise le réseau, un fichier, une base de données, un thread ou une bibliothèque Rust qui s’en sert. Vos écrans l’appellent comme n’importe quelle autre fonction et continuent de se recharger à chaud.

Pour HTTP, ajoutez `"http"` aux fonctionnalités de `rust-native-kit`. La page [Réseau](./networking.md) explique le choix des fonctionnalités, les nouvelles tentatives, le renouvellement de session, les transferts, le cache, les sockets, gRPC et les diagnostics.

%%code 1%%

Un écran l’appelle telle quelle :

%%code 2%%

## Pourquoi cet attribut

Pendant `rnkit dev`, et après une [mise à jour à distance](/ota), vos écrans tournent dans un interpréteur à l’intérieur de l’app. C’est ce qui fait apparaître un enregistrement en une seconde. Cet interpréteur n’a ni sockets, ni fichiers, ni bibliothèques C.

Une fonction marquée `#[api]` reste du code machine dans l’app. Les écrans lui envoient leurs arguments, elle s’exécute dans l’app et son résultat revient.

Dans une app construite avec `rnkit build`, l’attribut n’a aucun effet. La fonction est appelée directement, sans surcoût.

## Ce qu’une fonction `#[api]` accepte et renvoie

| | |
| --- | --- |
| La fonction | Une simple `fn` ou une `async fn`, en dehors de tout `impl` |
| Arguments | Des valeurs, ou des références `&` vers elles. Pas de `&mut` |
| Résultat | N’importe quelle valeur, y compris un `Result` |
| Types | Tout ce que serde sait écrire et lire : dérivez `Serialize` et `Deserialize` |

Ajoutez serde à votre app une fois pour toutes :

%%code 3%%

L’état, les vues et les closures restent du côté des écrans. Passez les valeurs qu’ils contiennent.

## Ouvrir un service natif une seule fois

Une app native peut garder une base de données, un client de SDK ou un pool de connexions dans un `Service<T, E>`. Définissez-le à côté des fonctions `#[api]` dans `src/api.rs`. Le premier appel l’ouvre sur un thread de travail bloquant. Toutes les fenêtres et tous les écrans de remplacement partagent ensuite ce résultat pendant toute la vie du processus. Si l’initialisation échoue, l’appelant suivant peut réessayer.

%%code 4%%

Cet exemple vise les quatre hôtes natifs. Pour un build web, fournissez une implémentation de la fonction pour le navigateur. La VM d’écran utilise le corps d’origine, dans l’hôte : il lui suffit que les arguments et le résultat soient sérialisables.

Utilisez `Service::new(open)` si votre type d’erreur implémente `From<ComputeError>`. `with_error` accepte une fonction de conversion pour le type d’erreur d’une bibliothèque. `get().await` renvoie une référence partagée, pour des appels courts et non bloquants. `run` déplace l’opération sur le runtime asynchrone ; ses entrées, sa future, son résultat et son erreur doivent être `Send`. Si celui qui attend est libéré, l’annulation est demandée au prochain point de suspension. À la déconnexion, effacez les données propres au compte : ouvrir un service une seule fois ne lie pas sa durée de vie à un utilisateur connecté.

Gardez les identifiants de la plateforme du côté de l’hôte. Le [stockage natif](device.md#native-storage) s’occupe des chemins système et des coffres de clés. Dans un simulateur, `rust_native::dev::local_server(8080)` construit l’URL de développement. Sur un vrai appareil, indiquez une adresse explicite.

## Prévenir un écran quand quelque chose arrive

Si un client natif fournit un flux asynchrone, donnez à l’hôte un `Callback<T>`. RNKit transmet les valeurs sur le thread d’interface, dans leur ordre d’arrivée, et annule l’abonnement quand son propriétaire se ferme. L’exemple suivant utilise un service `CLIENT` existant, dont la méthode `unread_counts()` renvoie un flux `Send + 'static` de valeurs `u64`.

%%code 5%%

Créez le callback dans l’écran qui doit recevoir les mises à jour.

%%code 6%%

Pour une boucle de réception asynchrone personnalisée, utilisez `changed.listen(move |sender| async move { ... })`. Les deux fonctions s’exécutent sur le runtime natif. Fermer le propriétaire arrête un abonnement inactif, même s’il attend le prochain événement. Pour pouvoir être annulée, une boucle de réception doit rendre la main.

Quand un SDK livre déjà ses événements sur son propre thread, passez-lui un clone du callback et appelez `changed.call(value)` depuis ce thread. Arrêtez l’émetteur si l’appel renvoie `false` ou si `changed.is_closed()` est vrai. Les clones d’un callback partagent une même file.

Si un écran de remplacement ne démarre pas, l’écran actuel continue de recevoir les événements. Un rechargement réussi ferme les anciens callbacks et libère les futures `#[api]` inachevées des anciens écrans. Il ne peut pas annuler les écritures ou les requêtes déjà parties de l’app.

## Tenir un paquet à l’écart des écrans

Un paquet qui ne compile pas pour l’interpréteur bloque le rechargement à chaud de toute l’app. `rnkit dev` le nomme :

%%code 7%%

Suivez son conseil, et n’utilisez ce paquet que dans des fonctions `#[api]` :

%%code 8%%

%%code 9%%

Écrivez le nom du paquet dans la fonction, comme ci-dessus, ou placez-y les lignes `use`. Un `use` en haut du fichier est compilé aussi pour les écrans.

Un module entier peut également rester à l’écart. Seules des fonctions `#[api]` peuvent alors l’appeler :

%%code 10%%

## Afficher l’heure locale de l’appareil

Utilisez `SystemTime::now()` pour un horodatage et `Instant::now()` pour une durée écoulée. Pour afficher l’heure locale, laissez l’app chercher le décalage à la date affichée. L’heure d’été est ainsi prise en compte.

%%code 11%%

%%code 12%%

Depuis l’écran, passez des secondes Unix à `local_label`. Pour la date du jour, utilisez `device::today()`. Gardez `chrono::Local` dans une fonction de l’hôte : dans l’interpréteur, il peut exiger des fonctions du navigateur comme `getTimezoneOffset`. Si vous désactivez ces fonctionnalités, vous risquez d’obtenir de l’UTC sans aucun avertissement.

## Ce que fait un enregistrement

| Vous modifiez | `rnkit dev` |
| --- | --- |
| Un écran ou un composant | Met à jour l’écran affiché quand le changement peut être rechargé |
| Le corps d’une méthode de modèle ordinaire, utilisée par l’interface seulement | Peut recharger dans le même processus natif |
| Des tests dans un fichier déclaré uniquement par `#[cfg(test)] mod tests;` | Ne touche pas à l’app, avec l’organisation standard des modules Rust |
| Une fonction `#[api]` | Reconstruit l’app et la démarre |
| Une fonction auxiliaire partagée avec une fonction `#[api]`, même dans un autre fichier | Reconstruit l’app et la démarre |
| Un module tenu à l’écart des écrans | Reconstruit l’app et la démarre |

Cherchez `Native rebuild required by` dans le journal de développement. Quand la surveillance peut identifier la déclaration, le message donne son nom et son emplacement, par exemple `#[api] fn load_profile at src/api.rs:83`.

Utilisez [`dev::state`](/start/hot-reload#keep-a-value-for-sure) pour garder une petite valeur non sensible à travers ces redémarrages automatiques.

Pour un `#[model]` au nom unique, le kit compare les méthodes inhérentes simples au code natif de tout le paquet, appels indirects compris. Modifier seulement un corps que l’interface utilise peut donc laisser le processus natif en vie. Un changement dans les champs du modèle, les signatures, les implémentations de traits, les imports, les fonctions auxiliaires ordinaires ou une méthode utilisée par du code natif peut déclencher une reconstruction. Les noms ambigus et les sources incluses indirectement gardent le contrôle prudent. Pour une partie d’écran réutilisable, utilisez `#[component]` et renvoyez `impl View` : vous pourrez modifier sa mise en page et ses gestionnaires sans redémarrer l’app.

Pour les tests, le kit vérifie la déclaration du module parent, car un fichier nommé `tests.rs` peut quand même contenir du code de production. Le contrôle prudent reste en place quand un paquet utilise `#[path]` ou les macros Rust `include!`, `include_str!` ou `include_bytes!`, puisqu’un autre module peut se servir du même fichier. Modifier la déclaration elle-même peut toujours demander un build.

Le contrôle ne suit pas les dépendances dans d’autres paquets et ne surveille pas les fichiers générés hors de `src/`. Après les avoir modifiés, appuyez sur `R`.

## Mises à jour à distance

Une mise à jour change des écrans. Elle ne peut pas changer une fonction `#[api]`, qui est du code machine de l’app du store.

`rnkit ota pack` liste les fonctions `#[api]` que la mise à jour appelle. Avec la [fiche d’un build du store](/ota#check-a-store-build), la commande compare aussi leurs clés complètes avant de signer. L’app vérifie de nouveau avant d’afficher la mise à jour. Si une fonction manque ou a changé, l’app garde l’écran précédent et écrit `api functions changed` dans le journal, avec le nom de la fonction.

La clé de chaque fonction couvre le même code partagé que celui contrôlé par `rnkit dev`. Si un ancien build du store incluait du code de test dans ses clés, comparez la nouvelle mise à jour à sa fiche avant de la publier. Quand ce code change, distribuez un nouveau build par le store. Les apps construites avec les anciennes clés, limitées à la fonction, ont elles aussi besoin d’un nouveau build pour accepter les mises à jour qui appellent ces fonctions.

## Règles à retenir

- Une fonction `#[api]` s’exécute sur le thread d’interface, comme un gestionnaire. Un long travail a sa place dans une `async fn` qui attend, ou dans [`compute`](/guide/background).
- Une `async fn` s’exécute avec le runtime Tokio du kit : les types de Tokio y fonctionnent.
- Une panique dans une fonction `#[api]` met fin à cet appel. L’écran appelant s’arrête, comme pour une panique qui viendrait de lui.
