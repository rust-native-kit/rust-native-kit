<!-- english: 298fe8d6a130 -->
# Adversaires et pathfinding

## Patrouilles

Choisissez **Create → Add patrol**. Les numéros affichés dans la scène sont les étapes de la ronde. Faites-les glisser, et réglez **Wait** là où l’adversaire doit s’arrêter. Avec **Target**, il repère sa cible, la suit et l’attaque.

Pour contourner les murs, choisissez **Avoid tile walls** en 2D, ou ajoutez **Floor navigation** en 3D et choisissez le sol. En 3D, les chemins empruntent les escaliers et les pentes, et relient les étages. **Navigation link** ajoute un saut, une échelle ou une porte qui peut être verrouillée.

![Le chemin autour d’un mur de tuiles, dessiné dans Studio](/game/studio-tile-route.webp)

## Un comportement en lignes simples

Ajoutez **Brain** à un objet qui a une patrouille.

%%code 1%%

À chaque pas de simulation, il applique la première ligne qui convient en partant du haut. `distance` est la distance à la cible et `home` la distance au point de départ. Toutes les autres valeurs, c’est vous qui les définissez :

%%code 2%%

| Ligne | Ce qu’elle fait |
| --- | --- |
| `first`, `repeat 3`, `within 2` | La première qui réussit, répéter trois fois, abandonner après deux secondes |
| `patrol`, `stand`, `return` | Faire la ronde, rester sur place, revenir au départ |
| `chase 1.5`, `flee 8` | S’approcher de la cible, ou s’en éloigner |
| `wait 0.8`, `play attack` | Attendre, lancer une animation |
| `set anger 1`, `say hit`, `ask gate` | Garder une valeur, prévenir le jeu, attendre sa réponse |

![Les lignes d’un garde dans Studio](/game/studio-brain.webp)

Pendant que le jeu tourne, Studio marque la ligne en cours.

## De nombreuses unités

Pour un jeu de stratégie, `ai::crowd` sélectionne des unités avec un cadre, donne à chacune une place à l’arrivée et les fait avancer sans qu’elles se gênent.

%%code 3%%

## Générer des niveaux à partir d’une graine

%%code 4%%

Une même graine produit le même donjon sur tous les appareils. Toutes les cases ouvertes sont reliées, et `start` et `end` sont éloignés l’un de l’autre. `Plan::caves` crée des grottes. `Dice` tire aussi des récompenses avec `weighted`, et peut être sauvegardé.
