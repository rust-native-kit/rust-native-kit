<!-- english: 97c9ed744c7d -->
# Mise en page

Lignes, colonnes, tailles, espacements, couches et contenu qui apparaît ou disparaît.

Les deux premières lignes gardent l’apparence des boutons du système. La troisième donne au même type de bouton natif un fond uni, une couleur de titre et un rayon de coin. La plateforme continue de gérer les entrées et le focus. L’exemple partage les mêmes contraintes sur toutes les plateformes. La surface réellement peinte d’un contrôle standard peut être plus petite que son rectangle de mise en page.

Utilisez `.gap()` pour l’espace entre éléments frères, `.padding()` pour une marge intérieure uniforme dans une pile, et `.min_width()` ou `.min_height()` pour des bornes inférieures. Les longueurs sont des unités logiques entières (pt, dp, DIP ou px CSS). La mesure du texte et le placement final restent du ressort de chaque hôte. Sans taille indiquée, c’est la taille intrinsèque de l’hôte qui s’applique, et les boutons mobiles gardent une zone tactile minimale. Par défaut, les piles centrent leurs enfants sur l’axe secondaire. Pour répartir l’espace restant sur l’axe principal, donnez un poids aux enfants.

## Limites de la fenêtre et de la page

L’hôte donne à une ligne, une colonne, une superposition ou une vue défilante racine toute la place disponible dans la fenêtre ou la page. Des dimensions fixes ou un `.viewport(width, height)` explicite de défilement l’emportent. Utilisez `.intrinsic()` pour qu’un conteneur racine garde la taille de son contenu. Les piles imbriquées et les contrôles isolés gardent leur taille normale.

%%code 1%%

Le contenu d’un écran évite de lui-même l’horloge, l’indicateur d’accueil et les encoches, et son fond va jusqu’aux bords. Le contenu ci-dessus garde au moins 16 unités logiques de chaque côté, et une zone réservée de 34 points en bas produit 34 points de marge intérieure inférieure. Mettez `.edge_to_edge()` sur le conteneur extérieur pour remplir tout l’écran, par exemple avec une carte ou une photo. Dans un `stack!`, les couches avec `.fill()` vont jusqu’aux bords, et le contenu de chacune respecte la zone sûre.

Pour placer les bords vous-même, appliquez `.safe_area()` à une ligne, une colonne ou une superposition, ou choisissez les bords avec `.safe_top()`, `.safe_bottom()` et `.safe_horizontal()`. Un écran qui commence avec l’un d’eux, ou qui lit `environment().safe_area()`, ne reçoit pas de marge automatique. Sur un même chemin de l’arbre de vues, n’appliquez chaque bord qu’une fois. Les hôtes intégrés et les présentations natives peuvent déjà réserver cet espace. Avant l’API 30, Android garde l’ajustement de fenêtre du système.

Le clavier logiciel suit une autre règle que les zones sûres. Mettez [`.keyboard_overlay(|| true)`](text-input.md#the-keyboard-on-a-phone) sur la pile racine pour que la page garde toute sa hauteur pendant la saisie.

Pendant un redimensionnement, l’hôte mesure et place les mêmes vues. Pour un défilement vertical avec un pied de page, utilisez `scroll_view(col! { body, view().grow(1), footer }.fill())`. La colonne remplit une zone courte et défile quand le contenu demande plus de place. Pour un espacement, utilisez une propriété réactive, et réservez `switch_view` aux changements de structure. Un formulaire dont la clé dépend des dimensions de la fenêtre perd ses champs natifs à chaque redimensionnement.

### Garder la même largeur de page après un rechargement

La [page de départ](../../tools/rnkit-build/templates/app/src/components/page.rs) met 20 unités de marge intérieure de chaque côté. À l’intérieur, `.fill_width().max_width(480)` laisse le parent fixer la largeur dès la première passe de mise en page. Un bouton avec `.fill_width().height(52)` suit la page quand la fenêtre change de taille. Cela fonctionne aussi dans un volet plus petit.

Le premier appel à `environment().width()` peut renvoyer zéro, tant que l’hôte n’a pas donné sa taille. Une `.width(...)` fixe calculée à ce moment garde cette valeur initiale. Il en va de même de `.bind_width(...)` et de `.bind_dimensions(...)` quand `rust_native::LIVE_SIZING` est faux, ce qui est le cas du code d’écran dans la VM de développement ou de mise à jour. Les builds directs macOS, WinUI et web prennent en charge les tailles liées en direct. Pour une page redimensionnable sur tous les hôtes, utilisez le remplissage, les marges intérieures et les tailles maximales natives.

### Mettre à jour d’anciens projets

Dans un projet généré avant la 0.1.7, fusionnez la [configuration de l’activité Android](../../tools/rnkit-build/templates/hosts/android/src/main/AndroidManifest.xml) pour que l’activité survive à une rotation. Si le [fond racine iOS](../../tools/rnkit-build/templates/hosts/ios/App.swift) est déjà défini, gardez-le. Un [hôte web](../../tools/rnkit-build/templates/hosts/web/index.html) personnalisé a besoin d’une racine bornée et de `viewport-fit=cover` pour un contenu plein cadre.

## Enfants

Utilisez `.fill()`, `.fill_width()` et `.fill_height()` pour étirer une vue dans un parent borné. Une couche remplit l’espace à l’intérieur des marges du parent et de ses propres retraits. Dans une colonne, utilisez `.fill_width()`, et dans une ligne, `.fill_height()`. Utilisez `.grow(1)` pour partager l’axe principal avec les éléments frères. Une largeur, une hauteur ou un minimum explicite placé après annule le remplissage sur cet axe. Un minimum indiqué avant est conservé. Voir [remplissage et limites fixes](../../scripts/layout/README.md#fill-and-fixed-bounds).

Le [sélecteur de couleurs](../../examples/counter/src/swatches.rs) utilise `.align(Align::End)` sur une ligne pour aligner en bas. Dans une colonne, début et fin suivent le sens de lecture. `.padding_x(8)`, `.padding_y(12)` et `.padding_edges(start, top, end, bottom)` fonctionnent sur les piles et les superpositions. Pour chaque bord, la dernière valeur l’emporte. La marge intérieure se mesure à l’intérieur de la bordure.

L’[aperçu de lecture](../../examples/counter/src/spacing.rs) change l’espacement, la marge intérieure uniforme et la taille du texte tout en gardant son champ de texte natif. Une longueur fixe ne demande aucun abonnement. Quand l’état change, seuls la mise en page ou le style concernés sont envoyés à l’hôte.

Les trois conteneurs acceptent des marges intérieures fixes ou réactives. Liez la même valeur à tous les bords avec `.padding(edge)`, réglez un axe avec `.padding_x(edge)`, ou mélangez avec `.padding_edges(edge, 6, move || edge.get() + 4, 10)`. Chaque réglage remplace le précédent sur les bords concernés. Voir l’[exemple de retraits en direct](../../scripts/layout/insets.rs).

%%code 2%%

`view()` crée un conteneur vertical. Les [tests d’apparence](../../crates/rust-native-kit/tests/appearance.rs) éprouvent ce modèle avec un fond réactif. Un changement de couleur met à jour la surface existante. Un lot qui finit sur la couleur d’origine n’envoie aucune peinture.

%%code 3%%

Le test web vérifie trois tailles de fenêtre d’affichage et des polices racines de 16, 20 et 32 pixels CSS. Sous macOS, il lance aussi la commande de mesure AppKit ci-dessous et compare les 13 rectangles d’alignement à la taille de police par défaut. Le centre et la largeur des textes ont une tolérance d’une demi-unité. Les hauteurs de ligne, qui dépendent de la police, doivent tenir dans leur rangée. Cette comparaison porte sur des rectangles logiques et ne mesure pas la durée des images.

%%code 4%%

## Lignes et colonnes pondérées

%%code 5%%

Donnez une largeur bornée à la ligne, ou une hauteur bornée à la colonne. Les éléments sans poids gardent leur taille intrinsèque ou explicite. `spacer()` prend une part. Placez `.grow(weight)` en dernier sur n’importe quel enfant direct d’une ligne ou d’une colonne. Zéro laisse l’enfant sans poids. Dans le deuxième exemple, les 258 unités restantes se partagent en 86 et 172. Quand la place manque, un minimum ou les contraintes d’un contrôle natif peuvent modifier ce partage. Pour une répartition proportionnelle, n’indiquez pas de longueur sur l’axe principal. Les modificateurs de taille posés sur un `#[component]` s’appliquent à son contrôle racine, sans ajouter de vue parente.

Côté natif, cela repose sur les contraintes proportionnelles d’Auto Layout, les poids de LinearLayout sous Android, les pistes de Grid dans WinUI et le flex de CSS. Les piles WinUI simples utilisent toujours StackPanel. Lancez l’[exemple](../../examples/counter/src/shares.rs) avec `--shares`, ou ouvrez `#shares` sur le web. Il faut un adaptateur de la même version. Le bit 6 des indicateurs de mise en page place un poids dans le mot des marges, et le bit 7 marque la pile parente.

## Contenu conditionnel

%%code 6%%

Utilisez `when(condition, build)` pour montrer ou cacher une vue. Sans `otherwise`, la zone vide garde autour d’elle l’espace entre éléments frères.

Si le contenu comprend un volet défilant, donnez à la zone une taille sur **les deux axes** : une longueur fixe ou liée, un remplissage, ou une part pondérée du parent. Un minimum seul laisse le contenu s’agrandir. RNKit transmet la fenêtre d’affichage obtenue à la branche active de `when` ou de `switch_view`, en gardant les longueurs explicites des enfants et `.intrinsic()`. Dans cet exemple, seule la zone défilante prend la hauteur restante.

%%code 7%%

Sur les hôtes à taille dynamique, la largeur liée ci-dessus supprime l’espace réservé. Sur les hôtes qui ne lisent que la largeur initiale, placez la structure changeante dans une zone à clé. Pour de grandes données, utilisez `list` afin de réutiliser les lignes visibles.

Utilisez `switch_view` pour afficher la vue qui correspond à une valeur, comme la page choisie ou l’identifiant d’un enregistrement.

%%code 8%%

La zone appelle le constructeur une fois avec la valeur actuelle. Tant que la valeur reste égale, elle garde le même enfant, avec ses champs de saisie et son état local. Quand la valeur change, elle détruit cet enfant et en construit un nouveau. Gardez hors du constructeur l’état partagé, comme le brouillon ci-dessus. Revenir en arrière crée un état local neuf. Pour garder plusieurs écrans en vie, utilisez `tabs()`.

Le runtime évalue les sélecteurs des parents avant ceux des enfants et avant les écritures. Un lot qui revient à la même clé laisse les contrôles intacts. Lisez dans des closures de propriété les valeurs qui doivent changer sans remplacement. Voir les [zones](../../examples/counter/src/regions.rs). `cargo run --release -p counter --example region_cost` mesure la partie Rust isolément.

## Enfants superposés

%%code 9%%

`stack!` place le premier enfant à l’arrière. Son conteneur natif s’ajuste, dans chaque dimension, au plus grand enfant plus la marge intérieure, dans la limite de la taille minimale déclarée et de la place disponible. La position par défaut est le centre. Choisissez une position commune avec `.align()`, et utilisez `.at()` sur un enfant pour y déroger. Les composants transmettent le placement au premier contrôle natif sans ajouter de vue. Pour un flux et des espacements, utilisez `row!` ou `col!`.

| Début | Centre | Fin |
|---|---|---|
| TopStart | Top | TopEnd |
| Start | Center | End |
| BottomStart | Bottom | BottomEnd |

Début et fin suivent le sens de lecture. Ce sont neuf positions distinctes. La plateforme s’occupe de la mesure et de la détection des appuis. Un enfant peut garder un comportement propre à la plateforme : contrôle désactivé, position z particulière ou vue native qui intercepte les entrées.

## Positions précises dans une pile

%%code 10%%

- Appliquez la taille, la peinture et les gestionnaires d’événements avant les modificateurs de couche. Le résultat va directement dans `stack!`, ou dans `.child()` sur une superposition.
- `.inset().start(8).top(6).end(8).bottom(4)` réserve de l’espace autour d’un enfant. Un bord omis vaut zéro. Ces longueurs logiques entières comptent dans la taille mesurée du parent. Pour chaque bord, la dernière valeur l’emporte.
- `.offset(dx, dy)` ajoute une translation physique après l’alignement. Un x positif va à droite, un y positif va en bas. Plusieurs décalages s’additionnent. `.offset_by(move || (dx.get(), dy.get()))` lie la translation à l’état.
- `.position(x, y)` aligne le coin supérieur gauche de l’enfant sur celui, physique, de la zone de contenu, puis ajoute la translation donnée. L’origine comprend la marge intérieure du parent et les retraits de l’enfant. Elle reste à gauche dans une mise en page de droite à gauche. La taille du contrôle natif non déplacé compte toujours dans la mesure, mais pas le mouvement lui-même. Prévoyez assez de place pour tout le déplacement : hors du parent, le découpage et la détection des appuis dépendent de l’hôte.
- `.position_by(move || point.get())` accepte une closure qui renvoie un `Point` ou une paire de coordonnées. Les deux axes se mettent à jour ensemble. Les coordonnées sont des unités logiques `f32` finies et signées, que l’hôte peut arrondir à sa grille de pixels. Une valeur non finie ou un dépassement panique à la construction. Des points égaux n’écrivent rien dans l’hôte.
- L’[exemple](../../examples/counter/src/overlay.rs) déplace un bouton à chaque activation, sur toutes les plateformes. Dans le navigateur, le même bouton montre aussi la capture native du pointeur sur un contrôle utilisable au clavier. Pour une surface personnalisée sur toutes les plateformes, voir [Gestes](gestures.md). AppKit met à jour les contraintes de position existantes, UIKit utilise une transformation de vue, Android et WinUI définissent une translation, et le navigateur utilise `translate` en CSS.

L’[exemple de superposition](../../examples/counter/src/overlay.rs) place deux petits contrôles au-dessus d’un grand bouton de remise à zéro. Lancez l’exemple AppKit avec `cargo run --locked -p counter --example macos -- --layers`, ajoutez `#layers` à l’URL du compteur web, ou lancez le compteur iOS avec `-layers`. Sous Android, avec l’APK debug installé, `python3 examples/counter/hosts/android/check.py emulator-5554 --layers` vérifie les trois chemins. Sous Windows, lancez le compteur avec `--layers --check`, puis avec `--rust --layers --check`.

Pour les auteurs d’adaptateurs : `Kind::Overlay` utilise l’opcode de création 10. Utilisez `Command::wire_tag()` pour le transport. Le demi-octet de poids fort vaut 0 hors d’une superposition, de 1 à 9 pour un alignement logique, 10 pour le coin supérieur gauche physique et 15 pour un enfant avec retraits. Le code 15 ajoute l’octet d’alignement et quatre longueurs u16 little-endian (début, haut, fin, bas) après le mot de mise en page existant et avant l’emplacement du champ. L’opcode 11 écrit x et y en f32 little-endian. Un moteur de rendu personnalisé doit implémenter `set_translation`. Dans les littéraux `Layout`, utilisez `..Default::default()` pour les valeurs par défaut de `placement` et `insets`. Reconstruisez les hôtes à commandes Android et Windows en même temps que la bibliothèque Rust. La méthode de création JNI hors lot prend elle aussi un mot de retraits.

## Longs titres et illustrations

Le [profil](../../examples/counter/src/profile.rs) garde un avatar de 40 unités et une action de 64 unités dans une ligne de 268 unités. Deux espaces de 10 unités laissent 144 unités au titre. L’hôte peut dessiner moins de 144 unités de texte à cet endroit. La chaîne complète reste dans le texte d’origine.

%%code 11%%

Le texte prend autant de lignes qu’il lui en faut. Utilisez `.lines(1)` pour une seule ligne, `.ellipsis()` pour la finir par des points de suspension, et une largeur explicite ou une part d’une ligne bornée pour des coupures prévisibles. Un nouveau `TextStyle` commence à 17 unités logiques, centré, en graisse normale. `.text_style(move || ...)` change plusieurs propriétés en une seule écriture native. Les métriques, l’échelle et les graisses disponibles dépendent de l’hôte.

Un texte accepte directement `.background`, `.padding`, `.radius` et `.border`, comme dans `text("New").padding(6).radius(8).background(ACCENT)`. Une couleur translucide convient aussi : `.background(Color::WHITE.opacity(0.6))`.

Utilisez `.vertical_align(Align::Start)`, `Align::Center` ou `Align::End` pour placer le bloc de lignes dans un texte plus haut que lui. Par exemple, `text("Title").dimensions(192, 64).vertical_align(Align::End)` place le texte en bas. `.text_align(TextAlign::Start)` règle séparément le bord de départ de chaque ligne. Changer la limite de lignes garde la hauteur explicite de la boîte. Un `TextStyle` dynamique peut changer les deux axes sans remonter le texte. L’hôte mesure et dessine toujours les glyphes.

La [couverture](../../examples/counter/src/covers.rs) enveloppe deux textes stylés dans une seule action accessible. Les conteneurs acceptent un dégradé linéaire à deux couleurs, une bordure intérieure et une élévation. Avec une bordure de 2 et une marge intérieure de 16, le contenu commence 18 unités à l’intérieur du bord. Une ombre n’agrandit ni la mise en page ni la zone d’action. Son rendu et son découpage dépendent de la plateforme.

%%code 12%%

Une closure de dégradé peut renvoyer `None` pour laisser voir le fond. Tant qu’un dégradé le couvre, la closure du fond n’est pas évaluée. L’exemple passe de l’un à l’autre sur les mêmes contrôles. Dans l’exemple web, ouvrez `#profile` ou `#covers` pour les essayer.

## Limiter un groupe dans son parent

Utilisez `.fill_width().max_width(380)` pour un formulaire qui occupe un parent étroit et cesse de s’élargir sur un grand écran. Les dimensions maximales plafonnent la taille proposée. En cas de conflit, un minimum explicite l’emporte. `.aspect_ratio(3, 2)` exprime un rapport largeur sur hauteur. Fixez un seul axe si l’autre doit le suivre : deux axes fixes l’emportent sur le rapport.

%%code 13%%

`fit_box` utilise le rectangle attribué par le parent. Il met toute la composition à l’échelle de façon uniforme autour de son centre, décalages et texte compris. Donnez-lui une zone bornée, comme une superposition ou un emplacement extensible. Pour un mouvement visuel qui laisse la boîte d’origine intacte, utilisez `.scale()`.

`.hit_test(false)` laisse passer les entrées du pointeur à travers tout le sous-arbre décoratif. Gardez interactif le fond d’un écran modal s’il doit bloquer l’écran en dessous. Les quatre rayons se donnent dans le sens horaire à partir du coin supérieur gauche. Les arguments de l’ombre sont la couleur, le flou, le décalage horizontal et le décalage vertical. Un décalage positif va à droite et en bas. Les coins continus utilisent la courbe de l’hôte quand elle existe, et des coins arrondis ordinaires ailleurs. La forme et le découpage des ombres dépendent du compositeur de l’hôte. Évitez de découper la couche qui dessine une ombre extérieure.

Pour ces options, utilisez les moteurs de rendu natifs intégrés ou la version 7 du pont de la VM. L’ancien flux compact `encode` ne transporte ni les champs de mise en page supplémentaires, ni les rayons par coin, ni les ombres personnalisées.
