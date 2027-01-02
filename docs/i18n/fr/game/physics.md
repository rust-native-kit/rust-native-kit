<!-- english: d1d9155c22c2 -->
# Physique

Ajoutez **Rigid body** à un objet.

| Mouvement | Pour |
| --- | --- |
| Dynamic | Tombe, se fait pousser |
| Fixed | Les sols et les murs |
| Kinematic | Suit sa propre trajectoire et porte les autres : ascenseurs, portes |

**Sensor** détecte les autres objets sans les arrêter : pièces, buts, pièges. Les objets 2D et 3D n’entrent jamais en collision entre eux.

## Pousser et détecter les contacts

%%code 1%%

Tant que vous n’appelez pas `contacts`, cela ne coûte rien.

## La forme de collision

| Forme | Pour | Temps pour 400 objets |
| --- | --- | ---: |
| Box | La plupart des choses | 0,55 ms |
| Ball | Les petits objets en grand nombre | 0,66 ms |
| Cylinder | Tonneaux, colonnes | 1,60 ms |
| Hull of the model | Rochers, meubles | 3,32 ms |
| Every triangle | Sol fixe avec des grottes et des creux | |

Les temps sont la médiane d’un pas à 60 Hz sur un MacBook Pro avec M1 Pro, les objets étant posés sur un sol bosselé de 8 192 triangles.

**Auto fit** suit une forme ou une image. Pour une table ou une voiture, ajoutez des enfants avec un **Collider**. Ils font alors partie du corps le plus proche au-dessus d’eux.

## Liaisons

Ajoutez **Joint** et choisissez ce à quoi l’objet est relié. Sans précision, il est accroché au monde.

| Liaison | Pour |
| --- | --- |
| Hinge | Portes, roues, pendules |
| Slider | Ascenseurs, tiroirs |
| Ball | Chaînes, ragdolls |
| Fixed | Pièces qui se détachent |
| Rope | Une distance maximale |
| Spring | Suspension, élastique |

Une charnière et une glissière peuvent avoir des limites et un moteur. Chaque liaison peut avoir une **Break force** en newtons.

%%code 2%%

Un moteur à la vitesse 0 est un frein.

## Quand le comportement est étrange

- **L’objet passe à travers le sol.** Il faut aux deux un corps de la même dimension, 2D ou 3D, et **Layers** et **Mask** doivent concorder des deux côtés. `rnkit game doctor` le vérifie.
- **Il est rapide et traverse un mur.** Activez **CCD** pour lui.
- Appuyez sur **Pause** dans Studio et sélectionnez-le. Des lignes orange montrent où il touche et avec quelle force.

Les gros empilements sont calculés sur quatre threads au maximum. Le résultat est le même quel que soit leur nombre.
