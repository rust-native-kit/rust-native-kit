<!-- english: 0aa1e6ce4e42 -->
# Animation

Animer des propriétés, enchaîner des transitions et les interrompre.

Une vue peut se déplacer, s’estomper, tourner ou changer d’échelle sans que son cadre mesuré change. Ne liez que les canaux dont vous avez besoin. Les décalages horizontal et vertical sont en unités logiques, positifs vers la droite et vers le bas. La rotation est en degrés. L’opacité est ramenée entre 0 et 1.

%%code 1%%

- Déclarez les propriétés initiales avant le montage. Le dernier `.animation(rule)` qui concerne un canal s’applique aux changements suivants. `animate(rule, || ...)` le remplace pour les canaux concernés d’un lot synchrone. Un contrôle nouveau ou reconnecté reçoit directement les valeurs finales.
- Passez un `Animatable` directement à un modificateur pour pouvoir échantillonner à la demande. `get()` lit la destination demandée. `current()` échantillonne la dernière vue native attachée, et donne la destination si elle est détachée. `stop()` fige aussi la position affichée. Pour un glissement, gardez l’origine renvoyée, puis appelez `snap_to(origin + delta)`. Une commande `animate_to` prend effet à la fin de l’expression, ou explicitement avec `start()`.
- Une timeline possède les champs référencés par ses handles. Sur une même valeur, les clips successifs doivent se rejoindre. Un groupe parallèle se termine après le plus long délai ajouté à sa durée. Utilisez `play()`, `pause()`, `resume()`, `reverse()`, `progress(fraction)` pour se placer et mettre en pause, et `cancel()` pour figer sans déclencher `on_finish`. `position()` donne la progression à la demande. Une écriture manuelle prend le pas sur le canal correspondant de la timeline. Quand l’écran est détruit, son minuteur disparaît.
- L’hôte interpole entre les bornes. Une relecture valide d’abord les valeurs de départ dans un tour d’interface séparé. Les minuteurs d’étape suivent les durées nominales. L’easing exact, la physique des ressorts, l’ordonnancement du compositeur et la prise en charge de la vitesse au relâchement varient selon l’hôte. Se placer dans une animation évalue une courbe Rust déterministe. Si la réduction des animations est activée, les cibles sont atteintes immédiatement. Il en va de même des timelines dans un moteur de rendu personnalisé sans horloge d’animation.

Essayez [motion](../../examples/counter/src/motion.rs), [dock](../../examples/counter/src/dock.rs) et [reveal](../../examples/counter/src/reveal.rs) dans les hôtes pilotés par Rust, ou sur le web avec les fragments `#motion`, `#dock` et `#reveal`. Les moteurs de rendu alternatifs en Kotlin et en C#, limités aux commandes, n’implémentent pas les points d’accroche natifs de l’animation.

## Rythme et remplacement de vues

Avec `Animation::bezier(0.3, 1.5, 0.5, 1.0).duration_ms(700)`, une échelle peut dépasser sa cible puis se stabiliser. Les points de contrôle horizontaux doivent être dans 0..=1. `sample(fraction)` évalue la courbe normalisée pour un test ou un positionnement. Un clip de timeline accepte la même règle avec `.using(rule)`. Dans `Timeline::together`, donnez des canaux distincts aux propriétés simultanées.

Utilisez `rust_native::press_motion(button("Open"), 0.96, 120, open)` pour un bouton qui doit finir de s’enfoncer avant d’ouvrir un dialogue. Un appui bref attend la fin de cet intervalle. Un appui long n’ajoute aucun délai. Plusieurs activations pendant le même enfoncement n’en font qu’une. Une annulation sans activation n’appelle rien. L’activation au clavier et la réduction des animations sautent le délai.

`switch_view(key, build).transition(Transition::fade())` anime les remplacements par la transition de page native. Le montage initial, une clé identique et la réduction des animations ne déclenchent pas de transition. Gardez au-dessus de cette zone l’état qui doit survivre.

Sous iOS et Android, un nouveau remplacement de page interrompt le précédent. Sous iOS, une simple condition peut aussi retirer un éditeur qui a le focus : l’hôte termine alors la mise en page du remplacement autour de la fermeture du clavier. Gardez le sélecteur et l’en-tête permanent hors de la branche remplacée. Testez les deux sens avec les [contrôles d’interruption](../transition-testing.md).

La transition native peut couper le contenu aux limites de la zone remplacée. Pour faire glisser une page bord à bord dont le texte est en retrait, donnez à `switch_view` toute la largeur et mettez la marge intérieure horizontale dans chaque page mobile. Le texte traverse alors la gouttière en sortant. Une gouttière extérieure rétrécit au contraire la fenêtre d’affichage et peut couper le bord des textes et des boutons pendant le mouvement.
