<!-- english: 15ccfff3ecf4 -->
# Défilement

La vue défilante de la plateforme, sa position et ses gestes.

Utilisez `scroll_view(content)` pour un formulaire, une carte ou une barre d’outils déjà construits. Elle accueille un seul enfant, et la plateforme gère la mesure, les gestes et l’inertie. Par défaut, la zone d’affichage mesure 300 × 192 unités logiques, défile verticalement et montre ses indicateurs. Choisissez une taille positive et bornée avec `.viewport(width, height)`. Pour une grande collection, prenez une [liste](lists.md), qui défile et recycle déjà ses lignes.

%%code 1%%

- `.on_scroll` signale les changements de `offset` et de `max_offset`, bornés et en unités entières. `progress()` renvoie une fraction de 0 à 1, ou 0 s’il n’y a rien à parcourir. `.on_reach_start` et `.on_reach_end` se déclenchent une fois à chaque arrivée au bord. Commencer à zéro ou n’avoir aucune course ne déclenche pas la pagination. Le suivi du défilement natif est facultatif. Les callbacks de bord l’activent aussi.
- Demandez `.handle()` dans un écran ou un composant avant de déplacer la vue. Des appels répétés renvoient le même handle, limité à cette portée. Utilisez `scroll_to(offset)`, `scroll_to_start()` ou `scroll_to_end()` pour un saut immédiat. Dans un lot, la dernière destination s’applique après les écritures de contenu. Un handle n’agit plus une fois son propriétaire détruit.
- Sous iOS et Android, un `scroll_to_end()` vertical garde le dernier élément en vue quand le clavier change la hauteur de la zone. Défiler ailleurs ou demander une autre position y met fin. Pour de nouveaux messages, redemandez la fin après avoir mis à jour le contenu. Une vue défilante ordinaire commence en haut. Voir le [contrôle de mise en page mobile](../../scripts/layout/README.md#keep-the-end-of-a-conversation-visible-on-a-phone).
- L’[exemple complet](../../examples/counter/src/scroll.rs) place une barre d’outils horizontale dans un contenu vertical. Allez au dernier jour et appuyez sur le bouton d’enregistrement superposé pour changer sa palette et sa forme. Android mémorise aussi les deux positions quand l’Activity est remplacée. Le comportement de gestes imbriqués sur un même axe dépend de la plateforme.
- Lancez `cargo run --locked -p counter --example macos -- --scroll`, ouvrez `#scroll` sur le site du compteur, ou lancez le compteur iOS avec `-scroll`. Avec l’APK debug Android installé, utilisez `python3 examples/counter/hosts/android/check.py emulator-5554 --scroll`. Sous Windows, lancez `--scroll --check` puis `--rust --scroll --check`.

Sous iOS et Android, un bouton dans une vue défilante montre aussitôt qu’il est enfoncé, et se relâche quand le doigt commence à défiler. Sous iOS, `delays_content_touches(true)` rétablit la courte attente d’UIKit, et `can_cancel_content_touches(false)` empêche la vue défilante d’annuler un contrôle qui suit déjà un toucher. Un balayage rapide peut commencer et finir dans un même contrôle : le détecteur de panoramique natif tranche avant la livraison du relâchement, pour éviter une action involontaire.

## Agir depuis une vue intérieure

Une ligne ne connaît pas toujours le handle de la vue défilante qui l’entoure. Ces modificateurs s’adressent à la plus proche, qui peut aussi être celle qu’apporte une feuille de hauteur définie.

%%code 2%%

| Modificateur | Effet |
| --- | --- |
| `.reveal(when)` | Défile juste assez pour rendre la vue visible, chaque fois que `when` devient vrai. Il attend que la vue ait sa place, et fonctionne donc pour une ligne tout juste ajoutée. |
| `.hold_scroll(when)` | Immobilise le contenu tant que `when` est vrai, même sous un doigt déjà posé. Utilisez-le pour une ligne que le doigt transporte. |
| `.scroll_to_start_on(value)` | Revient au début chaque fois que `value` change. Utilisez-le quand une autre page prend la place du contenu. |

En dehors d’une vue défilante, ils ne font rien. Sur Mac et sous Windows, il n’y a pas de doigt à retenir : `.hold_scroll` y est sans effet.

## Tirer pour actualiser

`.refresh(refreshing, load)` permet de tirer le contenu vers le bas. Le geste lance `load`, et la plateforme affiche son propre indicateur d’activité tant que `refreshing` est vrai.

%%code 3%%

| Plateforme | Ce que voit l’utilisateur |
| --- | --- |
| iOS | le contrôle d’actualisation du système |
| Android | le conteneur d’actualisation par balayage d’AndroidX autour de la vue défilante |
| macOS, Windows, web | rien : ce geste n’y existe pas et `load` ne s’exécute jamais. Proposez-y un bouton. |

Une `scroll_view` verticale et une [`list`](lists.md#pull-to-load-again) en disposent.

## Changements pour les adaptateurs de défilement

Reconstruisez les hôtes natifs avec la bibliothèque Rust correspondante. Un moteur de rendu personnalisé implémente `Renderer::scroll_to` et traite `Kind::Scroll`. Les transports de commandes Android et Windows utilisent l’opcode de création 12. Son champ gap, inutilisé, contient dans les bits 0 à 4 l’axe horizontal, les indicateurs, l’observation, le défilement imbriqué d’Android et l’enchaînement de Windows. Les bits 5 et 6 encodent l’overscroll d’Android : par défaut, toujours, si le contenu défile, ou jamais. L’opcode 13 transporte une position i64 little-endian, où -1 désigne la fin. Transmettez le mouvement observé par `Connections::scrolled` et appelez `save_scroll` avant de reconnecter un hôte remplaçable, y compris pour les volets non observés. Rétablissez les positions après avoir attaché tous les enfants. Les auteurs de contrôles de bas niveau qui utilisent directement `Attributes::foreground` fournissent désormais `Some(Prop::Fixed(color))` ou une propriété dynamique.
