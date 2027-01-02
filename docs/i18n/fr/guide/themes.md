<!-- english: 7b23fe194374 -->
# Thèmes et taille de fenêtre

Des styles réutilisables, des couleurs claires et sombres, et des mises en page qui suivent la fenêtre.

Un style est une fonction Rust. Les règles d’état d’un bouton s’appliquent champ par champ, dans cet ordre de priorité : désactivé, enfoncé, survolé, focalisé. Un champ omis prend la valeur de la règle suivante qui s’applique, puis celle du style de base. Un réglage de base placé après peut remplacer la valeur par défaut sans supprimer les règles. Le survol exige un périphérique qui en est capable. Un bouton désactivé paraît estompé. Si vous définissez `.disabled(...)` ou `.opacity(...)`, c’est votre apparence qui s’applique.

%%code 1%%

`environment()` utilise la fenêtre actuelle. Lisez `width()`, `height()`, `size()`, `width_class()`, `safe_area()`, `scale()`, `text_scale()`, `appearance()`, `right_to_left()`, `reduce_motion()`, `active()` ou `locale()` dans une closure de propriété. La classe de largeur est compacte sous 600 unités logiques, moyenne sous 840 et étendue à partir de 840. Une liaison qui ne lit que la classe ignore les redimensionnements qui n’en changent pas. Ces seuils concernent la fenêtre, pas le type d’appareil ni la largeur d’un contrôle.

Pour les écrans pliants Android, activez `rust-native-kit/android-folds`. Lisez `window.fold()` ou `window.folds()` pour connaître la posture et la géométrie de la charnière, séparément de la taille de la fenêtre et des zones sûres. Un écran ordinaire ou un hôte sans fournisseur ne donne aucun pli. Voir l’[exemple d’écran pliant et son contrôle sur émulateur](../../scripts/folds/README.md).

## Quand l’app quitte le premier plan

`active()` dit si l’app est au premier plan, là où l’utilisateur peut l’utiliser. Lisez-la dans un effet pour arrêter un travail et le reprendre.

%%code 2%%

| Plateforme | `active()` est faux quand |
| --- | --- |
| iOS | une autre app ou l’écran d’accueil couvre l’app, l’écran se verrouille, ou le sélecteur d’apps ou une feuille du système est ouvert |
| Android | l’activité est en pause : une autre app ou activité est devant, ou l’écran est éteint |
| macOS | une autre app est au premier plan |
| Windows | une fenêtre d’un autre programme est au premier plan |
| Web | la page est dans un onglet caché ou dans une fenêtre réduite |

## La langue de l’utilisateur

`locale()` est la première langue que l’utilisateur a choisie pour l’appareil ou le navigateur.

%%code 3%%

`locale().tag()` est le nom complet, comme `ko-KR` ou `zh-Hant-TW`. `language()` vaut `ko` et `region()` vaut `Some("KR")`. C’est l’anglais tant qu’un hôte n’a pas indiqué d’autre langue.

## Des couleurs qui suivent la fenêtre

Les jetons de couleur sans précision suivent la fenêtre. `Theme::preference(state(|| None))` peut imposer l’apparence d’un groupe de contrôles avec `theme.bind(ACCENT)`. Effacer la préférence rend la main à l’apparence actuelle du système. `Theme::fixed(appearance)` sert aux aperçus. Voir [tints](../../examples/counter/src/tints.rs) et [adaptive](../../examples/counter/src/adaptive.rs).

Les observateurs natifs démarrent au premier usage et sont partagés avec les lignes intégrées. Un hôte à commandes personnalisé peut fournir une `WindowSource` par `Connections::open_in` ou `reconnect_in`. Un arbre détaché garde ses dernières mesures. Avant la première, il utilise une taille nulle, le mode clair et une échelle de un. Les signaux système qu’un hôte ne peut pas observer gardent leur valeur par défaut.
