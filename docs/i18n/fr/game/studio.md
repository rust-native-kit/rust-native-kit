<!-- english: fe30b4b62744 -->
# Studio

Studio est l’éditeur. Il tourne sous macOS et Windows.

%%code 1%%

![Studio avec une scène 2D : la liste des objets à gauche, la scène au milieu et les réglages à droite](/game/studio-2d.webp)

Au milieu, la vue utilise le même rendu que votre jeu : ce que vous voyez est ce que verra le joueur. À gauche, la liste montre tous les objets et leur hiérarchie. À droite se trouvent les réglages de l’objet choisi, et en bas les fichiers, les messages et le temps.

## Travailler sur une scène

- **Create** propose des formes, des lumières, du terrain, de l’eau, un joueur, des commandes tactiles et bien plus.
- Faites glisser les flèches, les anneaux et les carrés pour déplacer, tourner et redimensionner. Une seule annulation revient sur tout le glissement.
- Tapez des nombres, ou faites glisser le nom d’un axe.
- **Frame selected** cadre la vue sur l’objet choisi.
- <kbd>⌘K</kbd> ou <kbd>Ctrl K</kbd> trouve chaque commande par son nom.

Il existe deux jeux de raccourcis, à choisir en haut : avec **W E R**, chaque touche sélectionne un outil ; avec **G R S**, la modification commence dès l’appui.

| | W E R | G R S |
| --- | --- | --- |
| Déplacer, tourner, redimensionner | W, E, R | G, R, S |
| Montrer l’objet choisi | F | Le point du pavé numérique |
| Tourner autour | Option ou Alt avec le bouton gauche | Le bouton du milieu |
| Copier | ⌘D, Ctrl D | Maj D |
| Jouer | ⌘P, Ctrl P | Espace |

Vous pouvez aussi saisir des nombres : `G X 2` et Entrée déplacent l’objet de deux unités le long de X.

## Jouer et exécuter

**Play** fait tourner la scène avec ses éléments intégrés, comme les personnages, la physique et l’animation. **Run game** exécute votre code Rust et a besoin de `--with-game`. Les deux utilisent une copie. À l’arrêt, vous retrouvez votre scène telle qu’elle était.

Pendant que la scène tourne, vous pouvez

- mettre en pause et avancer d’un pas de simulation à la fois
- sélectionner un objet et lire sa vitesse, ses contacts et ce qu’il fait
- enregistrer les entrées, puis rejouer les mêmes entrées après un changement
- ouvrir le **Profiler** et voir ce que coûte chaque image

![Un modèle animé dans Studio, avec ses états et leurs transitions](/game/studio-animator.webp)

## Prévisualiser sur un téléphone

**Free aspect**, sous la vue, propose les formats d’un téléphone et d’une tablette. Les lignes montrent où se trouveraient une encoche et la barre d’accueil. Cet aperçu sert à régler la mise en page. Les performances, elles, se mesurent sur un vrai appareil.

![La même scène au format d’un téléphone](/game/studio-phone-3d.webp)

## Vos propres réglages

Décrivez votre propre composant dans `game.components.json` et Studio affiche ses champs. Dans le jeu, enregistrez-le sous le même nom pour retrouver votre type Rust sur l’objet.

## Après une fermeture inattendue

Studio garde un fichier de récupération à côté de la scène tant que vous avez des changements non enregistrés. Il vous le propose la prochaine fois que vous ouvrez le projet.
