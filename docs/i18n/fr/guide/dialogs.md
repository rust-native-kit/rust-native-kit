<!-- english: e0705ac2bed7 -->
# Dialogues et feuilles

Des écrans modaux qui renvoient un résultat typé.

L’[exemple de palette](../../examples/counter/src/dialogs.rs) ouvre un même écran Rust de deux façons. `navigation()` appartient à l’écran qui l’a appelée. Un enfant peut renvoyer une valeur avec `finish` ou annuler avec `back`. Quand le sélecteur se ferme, les contrôles d’origine et leur état sont toujours montés.

%%code 1%%

- Utilisez `modal(picker())` pour un dialogue et `sheet(picker())` pour une feuille. Passer l’écran directement demande la présentation par défaut de la plateforme. `.dismissible(false)` bloque les appuis à l’extérieur, l’annulation par le système et les gestes équivalents. Un bouton à l’intérieur peut toujours appeler `back()` ou `finish(value)`.
- Renvoyez une requête depuis une action, appelez explicitement `.send()`, ou utilisez `nav.present(picker()).await` dans une future locale. L’attente renvoie `Result<Option<T>, NavigationError>`. Une annulation renvoie `Ok(None)`. Une origine invalide ou une requête déjà en attente renvoie `Err(NavigationError::Unavailable)`. N’attachez qu’un seul destinataire au résultat : `.on_result(...).await` est une erreur de compilation.
- UIKit utilise une feuille de page ou de formulaire. AppKit attache un panneau à la fenêtre parente. WinUI utilise le ContentDialog de la fenêtre et garde le contenu précédent pendant les présentations imbriquées. Sur le web, le navigateur délimite le focus avec un dialogue natif.
- Android utilise par défaut un Dialog de la plateforme, aligné en bas pour une feuille. Activez la fonctionnalité `android-material` du kit pour une feuille Material native que l’on peut faire glisser. RNKit ajoute `com.google.android.material:material:1.13.0` par l’extension Android. Un hôte autonome doit inclure cette dépendance. Gardez le thème Material et les classes référencées par JNI quand vous réduisez l’APK. L’hôte Kotlin de comparaison peut fournir `bottomSheet` et `dragHandle`. Voir l’[exemple de débogage](../../examples/counter/hosts/android/src/debug/java/dev/rnkit/CounterSheets.kt). L’exemple release utilise la version de la plateforme.

## Choisir la taille et la surface d’une feuille mobile

Définissez les valeurs sur le placement avant de le présenter. Cet exemple ouvre une feuille de 320 points sous iOS ou de 320 dp sous Android. Sur un petit écran, la hauteur est limitée à 80 % de l’espace disponible. Un contenu plus haut peut défiler.

%%code 2%%

| Option | Effet |
| --- | --- |
| `.height(320)` ou `.height(SheetHeight::Points(320))` | Demande une hauteur logique fixe, titre et poignée compris. |
| `.height(SheetHeight::Percent(60))` | Demande 60 % de la hauteur disponible. Les pourcentages sont ramenés entre 1 et 100. |
| `.height(SheetHeight::Content)` | Mesure les enfants au fil de leurs changements. |
| `.max_height(420)` | Plafonne toute taille demandée. Avec un plafond seul, le contenu est d’abord mesuré. |
| `.max_width(420)` | Limite la largeur de la feuille dans une fenêtre large, comme un téléphone à l’horizontale ou une tablette. Elle se place alors en bas, au milieu. Sans cela, Android s’arrête à 560 dp et iOS décide. |
| `.background(color)` | Colore la surface native, y compris la zone derrière la poignée. |
| `.radius(26)` | Demande un rayon de coin en unités logiques. Sous iOS, omettez-le pour garder les coins inférieurs qu’UIKit accorde à l’appareil. |
| `.grabber(false)` | Cache la poignée. Pour empêcher la fermeture par geste, utilisez séparément `.dismissible(false)`. |
| `.floating_grabber(tint)` | Fixe une poignée teintée au-dessus du contenu défilant, sur une feuille mobile dimensionnée. |

Utilisez `.floating_grabber(Color::rgb(28, 27, 26))` à la place de `.grabber(true)` pour laisser une liste défiler sous une poignée fixe. Donnez à `.background(...)` la couleur de surface de la liste et choisissez une teinte assez contrastée. Une feuille dimensionnée fournit la vue défilante verticale et la place de la poignée : passez-lui directement les lignes. Avec une autre vue défilante, les deux conteneurs pourraient se disputer le même geste.

Les lignes se prolongent derrière la barre du système, en bas, et la dernière s’arrête au-dessus. Une feuille qui mesure son contenu en suit les changements de hauteur.

Sous iOS, le bord supérieur se fond dans le fond de la feuille grâce à un flou masqué. Un titre réserve un en-tête séparé. Android suit Material : la poignée teintée a sa propre ligne opaque et le contenu défile en dessous. Une feuille sans taille utilise la poignée visible ordinaire. Le dernier appel à `.grabber(...)` ou à `.floating_grabber(...)` l’emporte.

Avec `android-material`, la feuille va bord à bord. Elle monte avec le clavier en gardant toute sa hauteur, et ne raccourcit que si elle allait toucher la barre d’état. Les pourcentages ne tiennent pas compte du clavier. La feuille entre et sort en glissant, sans fondu, et le voile suit sa position.

Un simple `sheet(picker())` garde la présentation native par défaut de chaque plateforme. Les hauteurs personnalisées demandent iOS 16 ou plus récent. Sous iOS 15, la feuille garde les tailles moyenne et grande du système. Le dialogue de la plateforme Android peut afficher une poignée, et Material apporte les gestes de glissement. Les hôtes de bureau gardent leur comportement modal natif. Une application peut aussi utiliser une superposition dans la fenêtre sur ordinateur.

Reconstruisez l’hôte natif avant d’utiliser des feuilles configurées ou des polices d’éditeur. Pour une mise à jour à distance, augmentez la version d’API de l’hôte qu’exige l’app et visez le nouveau build du store. Les hôtes plus anciens ne savent pas interpréter ces réglages.

## Tiroir

Liez le menu et la page à un même booléen. Les deux restent montés quand le menu se ferme : la page garde donc sa position de défilement et son état local.

%%code 3%%

Sur ordinateur, les conteneurs par défaut sont le `NSSplitViewController` d’AppKit et le `SplitView` de WinUI. Ils choisissent la largeur du volet, sauf si vous définissez `.width(300)`. Sous iOS, la page glisse sur le côté et découvre le menu. Un tiroir en plein écran prolonge les fonds unis sous les barres du système et garde les contrôles dans la zone sûre. Sous Android, le menu glisse par-dessus la page et le bouton Retour le ferme.

Utilisez `.mode(DrawerMode::Reveal)` ou `.mode(DrawerMode::Overlay)` pour choisir la même disposition sur toutes les plateformes. Reveal permet de garder une bande visible avec `.rail_width(64)`. Overlay accepte une couleur d’assombrissement avec `.scrim(color)`. `.edge_width(24)` limite la zone des balayages d’ouverture et `.swipe_enabled(false)` désactive le glissement. `.on_open_change(...)` signale les changements faits par l’utilisateur dans le tiroir. Écrire dans l’état lié ne l’appelle pas.

Avant de distribuer un tiroir par une mise à jour à distance, reconstruisez l’hôte natif et augmentez la version d’API de l’hôte qu’exige l’app.
