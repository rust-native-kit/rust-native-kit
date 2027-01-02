<!-- english: 26d7ece91307 -->
# Animation

## États

Ajoutez **Animator** à un modèle ou à un sprite. Un état joue un clip du modèle, ou des cases de la feuille comme `4-7`. Les transitions déterminent quand en changer.

| À écrire | Signification |
| --- | --- |
| `speed: 0 Idle, 2 Walk, 6 Run` | Un fondu selon la vitesse, avec des foulées synchronisées |
| `0.4 hit, 0.9 step` | Des instants du clip signalés au jeu |
| `speed > 0.3`, `grounded <= 0.5` | Comparer une valeur |
| `attack` | Attendre un signal du jeu |
| `end`, `after 0.5` | Quand le clip est fini, ou à moitié fini |

`speed`, `rise` et `grounded` viennent du personnage ou du corps. Vous définissez toutes les autres.

%%code 1%%

Les états suivent l’horloge du jeu : un test et un serveur voient donc les mêmes instants que l’écran.

**Body parts** permet aux bras d’attaquer pendant que les jambes courent. Choisissez l’os où commence la partie.

## Mains, yeux et pieds

Placez un objet là où une main doit être, ajoutez **Hand or look goal** et nommez l’os. `Reach` plie le bras, `Look` tourne la tête et `Foot on the ground` pose les pieds sur les escaliers et les pentes.

## Objets animés automatiquement

**Tween** déplace, tourne et redimensionne entre deux positions : ascenseurs, portes, scies. Rendez le corps **Kinematic** et il transporte les personnages. Désactivez **Start playing** et ouvrez une porte depuis le code :

%%code 2%%

`play_back()` la referme, où qu’elle en soit.

## Marionnettes de papier

Placez les parties d’un corps 2D les unes sous les autres, ajoutez **Puppet** et écrivez les clips.

%%code 3%%

Sous un personnage, les clips `idle`, `walk`, `jump`, `fall`, `climb` et `swim` sont choisis automatiquement.

## Cinématiques

Ajoutez **Cutscene** et écrivez une ligne par événement, précédée de son instant en secondes.

%%code 4%%

Les plans sont des objets de la scène. Le temps s’arrête pendant les dialogues. Une cinématique que l’on passe se termine dans le même état que si on l’avait regardée.
