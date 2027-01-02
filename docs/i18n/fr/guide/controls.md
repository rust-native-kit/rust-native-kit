<!-- english: 8253f896debc -->
# Contrôles

Les contrôles intégrés, les boutons avec icônes et leur apparence.

## L’apparence d’un contrôle sans style

Un contrôle ne dessine rien que vous n’ayez demandé. `button("Save")` et `text_field()` sont de simples textes de 17 unités sur toutes les plateformes, sans la boîte, le soulignement, la marge ou la couleur que chaque système ajouterait. Le contrôle du système continue de gérer les entrées.

%%code 1%%

Un bouton avec un fond, une bordure, un dégradé ou une ombre reçoit 16 unités d’espace de chaque côté du titre et 10 au-dessus et en dessous. Changez cet espace avec `.padding(...)`, ou supprimez-le avec `.padding(0)`. Une dimension fixée exactement n’en reçoit pas.

Un interrupteur, un curseur ou une barre de progression a besoin d’une forme pour être visible. Toutes les plateformes utilisent la même, en gris neutre. Changez sa couleur avec `.tint(...)`.

iOS impose les proportions de son interrupteur, qui peut donc y être légèrement plus étroit ou plus bas que 44 × 24.

## Choix et sélecteurs natifs

%%code 2%%

| | iOS | macOS | Android | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `checkbox` | `UIButton` avec le symbole système | `NSButton` | `CheckBox` | `CheckBox` | `input` |
| `radio` | `UIButton` avec le symbole système | `NSButton` | `RadioButton` | `RadioButton` | `input` |
| `select` | `UIButton` avec un `UIMenu` | `NSPopUpButton` | `Spinner` | `ComboBox` | `select` |
| `date_picker`, `time_picker` | `UIDatePicker` | `NSDatePicker` | `Button` avec le dialogue système | `DatePicker`, `TimePicker` | `input` |

Ce sont les contrôles de chaque système, leur forme diffère donc. Ajoutez `.border`, `.radius`, `.background` et `.padding` à une liste déroulante ou à un sélecteur pour obtenir votre propre boîte. `.tint(...)` colore la partie active là où le système le permet. macOS garde sa couleur d’accentuation pour une case à cocher.

## Grilles

Pour une petite partie de page, utilisez une grille sans clé. Une grille à clés a sa propre zone défilante et ne construit que les lignes demandées. [Les deux exemples](../../examples/counter/src/grid.rs) utilisent le même rendu de cellule.

%%code 3%%

- La grille fixe les dimensions des cellules. Prenez une cellule assez grande pour la zone tactile minimale du contrôle natif. Chaque hôte mesure les lignes et aligne la dernière ligne incomplète sur le début logique.
- Une grille à clés garde les données et un index des clés pour toute la collection. Utilisez le handle pour ajouter, remplacer ou défiler jusqu’à une clé. `try_render` permet de traiter une géométrie invalide ou des clés en double sans paniquer.
- `width`, `height`, `size` et `dimensions` demandent des dimensions fixes. Un `min_width` ou un `min_height` placé après rend cet axe à la mesure native, avec une borne inférieure. Les unités sont logiques : pt, dp, DIP ou px CSS.

%%code 4%%

- `spinner()` est l’indicateur d’activité de la plateforme : `UIActivityIndicatorView`, un `NSProgressIndicator` tournant, une `ProgressBar` indéterminée sous Android, un `ProgressRing` WinUI et un anneau CSS dans le navigateur. Il tourne tant qu’il est à l’écran : affichez-le donc avec `when` pendant un chargement. `.large()` choisit la plus grande des deux tailles, `.tint(color)` sa couleur et `.label("Loading messages")` ce que dit un lecteur d’écran. AppKit ne dessine son anneau que dans la couleur du système.
- Les chaînes passées à `switch`, `slider` et `progress` sont des noms accessibles. Ajoutez les légendes visibles séparément. Les valeurs numériques sont des graduations entières. Un gestionnaire de changement lié se charge d’écrire l’état. S’il le laisse inchangé, la modification est refusée et le contrôle revient en arrière. Utilisez `initial` pour un contrôle interactif non lié.
- `text_area` suit le même modèle d’édition que `text_field`. Sa zone défilante mesure 240 × 112 par défaut. AppKit utilise un NSTextView dans un NSScrollView, UIKit un UITextView, Android un EditText, WinUI un TextBox et le web un textarea. Le texte envoyé de WinUI à Rust utilise LF.
- Sur ordinateur, lancez le compteur avec `--grid`, `--gallery`, `--levels` ou `--notes`. Utilisez un seul tiret sous iOS, le nom de l’écran sous Android et un fragment d’URL dans le navigateur. Les grilles virtuelles exigent les contrôles pilotés par Rust sous Android et Windows.
- Reconstruisez les hôtes en même temps que la bibliothèque. Le [format des commandes](../../crates/rnkit-renderer/src/commands.rs) utilise l’étiquette 15 avant l’identifiant et un opcode étendu. Les codes 16 à 18 créent les trois contrôles de valeur, 19 définit la valeur et 20 crée l’éditeur multiligne.

## Boutons avec icône ou autre contenu

`button` accepte un titre, une icône ou n’importe quelle vue qui ne contient pas elle-même de contrôle.

%%code 5%%

- `icon` est une image dont seule la forme compte. Elle mesure 24 unités de côté, sauf si vous définissez `.size(...)`.
- Le `foreground` du bouton colore tous les textes et toutes les icônes qu’il contient. Ceux qui ont leur propre `foreground` le gardent. Il en va de même des couleurs de `pressed`, `hovered`, `focused` et `disabled`.
- Le texte intérieur nomme le bouton pour les lecteurs d’écran. Si un bouton n’a pas de texte, nommez-le avec `.label("Save")`.
- Un bouton avec un titre est le bouton titré de la plateforme. Avec une vue à l’intérieur, c’est le même bouton natif, où votre contenu remplace le titre.

Une carte entière peut être un seul bouton :

%%code 6%%

- `.on_press` gère l’activation native, y compris par le clavier et l’accessibilité. Un doigt qui bouge pour défiler peut lever l’état enfoncé sans activer. Pour désactiver le bouton, utilisez `.enabled(false)` ou `.enabled(move || can_open.get())`.
- `.on_interaction` est facultatif. Il donne un `PressState` quand l’état enfoncé, survolé ou focalisé change. Servez-vous-en pour faire bouger autre chose pendant l’appui, et gardez l’action dans `.on_press`.
- Un bouton ne peut contenir ni un autre bouton, ni un champ de texte, ni une vue défilante. En monter un provoque une panique, même à travers un composant. Pour une carte avec un bouton favori séparé, placez-les côte à côte dans `stack!`.
- AppKit et UIKit utilisent des sous-classes de bouton. Android utilise un FrameLayout cliquable et focalisable avec la classe d’accessibilité d’un bouton. WinUI utilise un Button avec un Content personnalisé. Le navigateur monte un `<button>` avec un enfant inerte. L’[exemple](../../examples/counter/src/press.rs) et les [tests du runtime](../../crates/rust-native-kit/tests/button_content.rs) couvrent le contenu, les couleurs et les noms.

Pour les auteurs d’adaptateurs : `Kind::Pressable` est un bouton avec contenu. Il utilise l’opcode de création 14, et le bit 0 de gap active les rapports d’interaction. La commande de texte met à jour le nom accessible et laisse l’enfant intact.

## Apparence personnalisée et styles web

Passez une valeur ou une closure qui lit l’état à `.background`, `.foreground` ou `.radius`, sur les contrôles qui gèrent cette propriété. Le rayon s’applique à un fond explicite. Une liaison de peinture combinée met à jour la surface existante et ignore les résultats inchangés. Les styles constants ne demandent aucun abonnement à un état. Voir les [tests de peinture](../../crates/rust-native-kit/tests/appearance.rs). Pour un comportement propre à la plateforme, utilisez ses options. Les hôtes directs peuvent aussi donner accès à l’objet natif avec [with_native et bind_native](../native/index.md).

Sur les vues qui implémentent `SizeExt`, `.web(...)` vise l’élément réel. Les autres cibles vérifient les types de la closure et ignorent son corps. Les appels statiques `.class`, `.attr` et `.css` ajoutent des classes, définissent un attribut texte de confiance ou une propriété CSS en ligne. Utilisez `.class_if` pour une classe conditionnelle, `.attr_by` pour un attribut texte et `.css_by` pour un style en ligne qui dépend de l’état. Les valeurs liées se mettent à jour séparément. Gardez un seul propriétaire par propriété en ligne : une peinture native ultérieure peut la réécrire.

%%code 7%%

Les fonds, les couleurs de premier plan, les rayons et les bordures de boutons peints acceptent des variables CSS. Les valeurs Rust servent de repli. Ces variables sont héritées par les descendants : limitez-les au sélecteur visé, ou remettez une variable à `initial` pour revenir à la valeur Rust.

%%code 8%%
