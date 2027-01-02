<!-- english: b442d6527ded -->
# Le projet

%%code 1%%

Studio et le code partagent les mêmes fichiers. Tout est au format texte : les modifications se comparent et se fusionnent facilement.

## game.json

%%code 2%%

`simulation_hz` est le nombre de pas de simulation par seconde, 60 ou 120. L’écran peut avoir une fréquence plus basse ou plus élevée.

## assets.json

Chaque fichier a un identifiant, et c’est lui qu’on utilise partout ailleurs. Vous pouvez déplacer ou remplacer un fichier sans toucher à une scène.

%%code 3%%

- Les modèles sont des fichiers GLB.
- Les sons sont en WAV ou en Ogg Vorbis.
- Une police dont l’identifiant est `font` remplace la police intégrée, limitée aux lettres latines et aux chiffres. Les caractères manquants sont pris dans les polices de l’appareil.

Un build convertit les images dans le format que la puce graphique lit directement : BC7 et BC5 sur les ordinateurs, ASTC sur les téléphones. Elles occupent un quart de la mémoire.

## Plusieurs scènes

%%code 4%%

Pour passer d’une scène à l’autre, donnez à un objet un **Rigid body** en mode **Fixed** et **Sensor**, et ajoutez **Level exit**. Entrez `cave` dans **Open level**. Laissez le champ vide pour recommencer la même scène. **Change** fait un fondu, ferme un cercle ou balaie l’écran.

Depuis le code, appelez la fonction `open_level` de votre `ProjectScene` :

%%code 5%%

Vos propres champs dans `ProjectScene` gardent leurs valeurs. C’est donc là que se placent un score ou un inventaire. Les positions, la physique et les menus repartent de zéro.

Si une porte mène à une scène inexistante, le build échoue et indique son nom.

## Prefabs

Sélectionnez un objet et choisissez **Export** sous **Prefabs**. L’objet et tout ce qui se trouve en dessous deviennent un fichier. Quand vous le placez dans une scène, il reste lié au fichier : toute modification du fichier se répercute sur chaque copie, sans écraser les valeurs que vous avez changées dans l’une d’elles.
