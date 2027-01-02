<!-- english: d00d3449595a -->
# Structure d’un jeu

Un jeu est une struct qui implémente `GameScene`. `update` est appelée à chaque pas de simulation.

%%code 1%%

Un nouveau projet contient déjà cette struct, sous le nom `ProjectScene`. Elle gère aussi les changements de scène, les dialogues, l’inventaire et le son. Ajoutez-y vos champs.

## Deux horloges

Les règles tournent 60 ou 120 fois par seconde de temps de jeu. L’écran, lui, affiche ses images quand il peut. Entre deux pas, le moteur interpole les positions : le mouvement reste fluide quelle que soit la fréquence de l’écran.

C’est pourquoi `update` ne reçoit pas le temps écoulé depuis la dernière image. `ctx.delta()` est la durée d’un pas et ne change jamais. Un saut a la même hauteur sur un téléphone lent et sur un ordinateur rapide.

## ScenePlayer

Le player fait tourner une scène. Ce que vous y modifiez ne touche pas au fichier enregistré.

| Vous voulez | Appelez |
| --- | --- |
| Trouver un objet | `doc.find("Door")` une fois, au début |
| Lire sa position | `player.node(id)` |
| Le déplacer | `player.move_by(id, offset)`, `player.set_local(id, transform)` |
| Le cacher | `player.set_visible(id, false)` |
| Pousser un corps | `player.apply_impulse(id, impulse)` |
| Connaître les contacts | `player.collisions()`, `player.touching(id)`, `player.contacts(id)` |
| Changer une lumière, l’eau ou une surface | `player.set_light(..)`, `player.set_water(..)`, `player.set_surface(..)` |
| Savoir si un bouton a été pressé | `player.ui().clicked(button)` |

Dans Studio, **Copy Rust** copie la ligne de code qui trouve l’objet choisi.

## Communiquer avec l’app hôte

`Command` représente ce que l’app envoie au jeu, et `Event` ce que le jeu lui renvoie. [Un jeu dans une app](./apps.md) utilise les deux.

%%code 2%%

## Attendre une opération lente

`Later` exécute une requête pendant que le jeu continue. Utilisez-le pour les achats, les classements et votre propre serveur.

%%code 3%%

Pour arrêter la requête, libérez la valeur (drop).

## Jouer une scène dans un test

`SceneTest` joue une scène sans fenêtre, aussi vite que l’ordinateur le peut.

%%code 4%%

Appuyez sur les boutons avec `click_button`, touchez avec `tap` et lisez les événements avec `take_events`. `rnkit game test` exécute tous les tests du projet.

Pour reproduire un bug qu’on vous a montré, enregistrez les entrées dans Studio avec **Input → Record**, puis rejouez-les :

%%code 5%%

## Bevy sous le capot

Le moteur repose sur [Bevy](https://bevy.org), et `rnkit_game::bevy` donne accès à la version utilisée. Ajoutez vos propres systèmes avec `ScenePlayer::configure`, et des plugins de rendu dans `GameScene::install`. La plupart des jeux n’ont besoin d’aucun des deux.
