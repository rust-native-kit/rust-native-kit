<!-- english: 49a28eed3454 -->
# Créer son propre élément

Un bouton à votre style, une rangée d’étoiles, une carte : écrivez-les une fois sous forme de fonction, et mettez-les dans un paquet quand plusieurs apps en ont besoin.

Le kit apporte les vues dont toutes les apps ont besoin. Le reste, vous le composez à partir d’elles, et cela s’utilise exactement comme une vue du kit. [L’exemple de notation](../../examples/rating/src/lib.rs) est un paquet complet avec un seul élément : une rangée d’étoiles.

%%code 1%%

## Un élément est une fonction

Dans une app, un élément est une fonction qui renvoie une vue. Marquez-la `#[component]` si elle a son propre état.

%%code 2%%

| Ce dont l’élément a besoin | Comment il le reçoit |
| --- | --- |
| Une valeur que l’élément change aussi, comme le nombre d’étoiles | `State<T>` : l’app et l’élément lisent et écrivent la même valeur |
| Une valeur que seule l’app change | une simple valeur, ou `impl Fn() -> T` si elle suit un état |
| Un événement, comme un appui | `impl Fn(...) + 'static`, appelée par l’élément |
| Des options auxquelles la plupart des apps ne touchent pas | des méthodes sur une struct renvoyée par la fonction, chacune avec une valeur par défaut |

Pour des options, renvoyez une struct et implémentez `View` pour elle. La struct garde les choix de l’app, et `into_node` construit les vues.

%%code 3%%

`row! {}.children(...)` accepte n’importe quel nombre de vues venant d’un itérateur. Donnez un `.label(...)` à un bouton sans texte, pour les lecteurs d’écran.

## Le mettre dans un paquet

Un paquet d’éléments est une bibliothèque Rust ordinaire.

%%code 4%%

%%code 5%%

- Indiquez la ligne de `rust-native-kit`, `"0.2"`. L’app choisit la version corrective. Si vous maintenez aussi une app en 0.1, gardez pour elle une version compatible du paquet partagé.
- Nommez une image du paquet avec `asset!("assets/star.png")`. La macro vise le dossier du paquet : le même chemin dans une app n’entre donc jamais en conflit. Voir [Des images dans un paquet](images.md#images-inside-a-package).
- Une police du paquet se nomme par sa famille, comme une police de l’app. Voir [Des polices dans un paquet](fonts.md#fonts-inside-a-package).

## L’utiliser dans une app

%%code 6%%

Il n’y a rien d’autre à faire : aucun enregistrement, aucun projet natif à modifier. Pendant que vous écrivez le paquet à côté d’une app, demandez à `rnkit dev` de suivre aussi son dossier :

%%code 7%%

Un changement dans les écrans de l’app se recharge sur place. Un changement dans le paquet reconstruit l’app et la démarre à neuf.

## Le tester

Un élément se teste sans appareil. `rnkit-test` fournit un moteur de rendu qui garde les vues en mémoire.

%%code 8%%

Lancez `cargo test`. [Le test de l’exemple](../../examples/rating/tests/rating.rs) contient le fichier entier.

## Un élément fait d’une classe de la plateforme

Quand aucune vue du kit ne convient, pour une carte ou un lecteur vidéo par exemple, un élément peut placer une classe de vue de la plateforme elle-même. C’est alors une fonction avec un module par plateforme, voir [API des plateformes](../native/index.md). Donnez aux autres plateformes quelque chose à afficher :

%%code 9%%

Deux choses à savoir avant de faire ce choix :

- Utilisez [`#[native_view]`](../native/index.md#hot-reload-for-a-platform-view) pour un objet de la plateforme qui doit fonctionner pendant le rechargement à chaud. L’app fournit sa fabrique et l’écran envoie les valeurs à afficher.
- Un élément qui a besoin de ses propres sources Swift, Kotlin, C# ou JavaScript les livre dans le même paquet, voir [Paquets natifs](../tools/packages.md).

## Le publier

%%code 10%%

Un paquet d’éléments se publie comme toute bibliothèque Rust. Gardez `assets/` dans les fichiers publiés : Cargo l’inclut, sauf si `include` ou `exclude` dans Cargo.toml l’écarte. Quand un changement casse les apps qui utilisent le paquet, augmentez le premier nombre non nul de votre version.
