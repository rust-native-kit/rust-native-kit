<!-- english: 047db96bfa63 -->
# Votre premier jeu

Il vous faut Rust 1.97.1 ou plus récent, avec Xcode sur un Mac ou les outils de compilation C++ de Visual Studio sous Windows.

%%code 1%%

Le premier lancement prend quelques minutes, le temps de compiler le moteur. Ensuite, seul votre code est recompilé. Une fenêtre s’ouvre sur un sol et un personnage : déplacez-le avec Z, Q, S et D (W, A, S et D sur un clavier QWERTY), et sautez avec Espace.

## Choisir un point de départ

| Commande | Ce que vous obtenez |
| --- | --- |
| `rnkit game init walk --dimension 3d --player` | Un personnage, un sol et une caméra qui suit |
| `rnkit game init walk --dimension 3d --player --landscape` | La même chose avec des collines, de l’herbe et un lac |
| `rnkit game init hop --player` | Une vue de côté avec un personnage qui court, saute et dashe |
| `rnkit game init hop --player --tiles` | La même chose, sur un sol de tuiles à peindre |
| `rnkit game init room --multiplayer` | Deux joueurs, des règles partagées et un serveur |
| `rnkit game init empty` | Une seule forme : tout reste à décider |

Ajoutez `--touch` à `--player` pour avoir un stick et des boutons à l’écran. Ajoutez `--hz 120` pour calculer les règles du jeu 120 fois par seconde au lieu de 60.

## Faire une première modification

Ouvrez la scène dans Studio, l’éditeur du moteur. Il s’installe à la première utilisation.

%%code 2%%

1. Sélectionnez **Player** dans la liste de gauche.
2. Changez **Jump height** à droite et appuyez sur Entrée.
3. Appuyez sur **Run game**. Le jeu tient déjà compte de votre modification, même sans enregistrement.
4. Appuyez sur **Stop game**, puis sur **Save** si le résultat vous plaît.

`--with-game` compile et exécute le code Rust du projet. Omettez cette option pour ouvrir un projet dont vous n’êtes pas sûr.

## Ajouter une règle

Les règles du jeu se trouvent dans `src/lib.rs`. `ProjectScene::update` est appelée une fois à chaque pas de simulation. Le code suivant ouvre une porte tant que le personnage se tient sur une plaque de pression :

%%code 3%%

La plaque est un **Rigid body** en mode **Fixed** et **Sensor**. La porte monte grâce à un **Tween**, dont **Start playing** est désactivé.

Cherchez les objets par leur nom une seule fois, au démarrage de la scène, et conservez le résultat :

%%code 4%%

## Tester

%%code 5%%

Cette commande joue la scène sans fenêtre. Un nouveau projet contient déjà un test qui dure une seconde. Avec `--player`, un second test fait marcher le personnage, lui fait faire demi-tour et le fait sauter deux fois.

## Distribuer votre jeu

%%code 6%%

La commande affiche l’emplacement de l’app. Pour les téléphones, les icônes et les stores, lisez [Publier un jeu](./release.md).

## En cas de problème

%%code 7%%

`FIX` indique un fichier et la correction à y faire. `NOTE` signale un point facultatif.
