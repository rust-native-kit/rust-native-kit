<!-- english: cd5f2a846b7a -->
# Lumière et paysage

![Des boules de métal et de plastique, un escalier et des galets devant un mur, sous un ciel bleu](/game/materials.webp)

## Ciel et soleil

Un nouveau projet 3D contient un objet **World** avec **Environment** et **Picture**, ainsi qu’un **Sun**. Tournez le soleil : le ciel, la lumière et les reflets passent de midi au coucher du soleil.

| Environment | Ce qu’il fait |
| --- | --- |
| Sky from the sun | Un vrai ciel au lieu d’une seule couleur |
| Ambient light | De la lumière de tous les côtés |
| Fog | La couleur, où il commence et où il est complet |
| Light beams | De la poussière dans l’air qui rend la lumière visible. Coûte environ un tiers de plus dans une pièce. |

Vous disposez de lumières ponctuelles, de projecteurs et de soleils. **Shadows** oblige à redessiner la scène pour chaque lumière, et même six fois pour une lumière ponctuelle : ne l’activez que là où cela se voit. Une scène peut contenir jusqu’à 256 lumières.

%%code 1%%

## Post-traitement

**Picture** est la dernière étape avant l’écran : conversion des lumières vives en couleurs (tone mapping), halo (bloom), vignettage, couleurs, mise au point et flou de mouvement. `player.set_picture(picture)` modifie ces réglages pendant que le jeu tourne, par exemple pour flouter le monde derrière un menu. Les menus et le texte restent nets.

## Collines, herbe et eau

- **Create → Add 3D terrain** crée un terrain et vous donne un pinceau. U élève, J creuse, K lisse, L aplanit et B peint l’un des quatre types de sol. **Hills** crée un paysage d’un seul clic. Les collisions suivent exactement le relief affiché.
- **Create → Add grass or scattered models** couvre le sol. L’herbe ne pousse que sur le premier type de sol : peindre un chemin l’efface donc. Choisissez un modèle pour disperser des arbres et des rochers.
- **Create → Add water** remplit une vallée. Les corps flottent, les bateaux restent à plat et les personnages nagent.

%%code 2%%

## Matériaux

Sélectionnez une forme, choisissez une image dans **Project** et appuyez sur **Assign**. `brick_color` trouve aussi `brick_normal` et `brick_arm`. La taille du motif est en mètres : un mur plus long a donc plus de briques, pas des briques plus grandes.

**Reflections** fait refléter à une forme ce qui est à l’écran : rues mouillées, marbre. Pour du métal dans une pièce, choisissez **Create → Add reflection probe for a room** et ajustez la boîte aux murs.

![Des boules de métal dans une pièce rouge, qui reflètent ses murs](/game/room.webp)

**Create → Add decal on a surface** pose des panneaux, de la mousse ou des traces de brûlure sur n’importe quelle surface.

## Particules

La fumée, les étincelles et la pluie se font avec un **Effect** sur un objet : quantité, direction, durée, couleur de départ et d’arrivée. Un effet a son propre générateur aléatoire et n’influence donc jamais les règles du jeu.

## 2D

- Des feuilles de sprites avec une grille, et des cartes de tuiles avec collision. Les cartes trop grandes pour la mémoire sont chargées par morceaux, au fil des déplacements de la caméra.
- **Point light** et **Spot light** existent aussi en 2D. Les murs et les tuiles projettent des ombres.

## Préserver les performances

Mettez `SceneQuality` dans un menu de votre jeu. Ce réglage agit à la fois sur les ombres, l’herbe, les reflets et les effets. Par défaut, les ordinateurs utilisent High et les téléphones Balanced.

%%code 3%%

Les menus et le texte gardent la pleine résolution. **Draw distance** masque les petits objets lointains, ou remplace un modèle par une version simplifiée.
