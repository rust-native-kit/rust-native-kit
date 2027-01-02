<!-- english: c546d87a69ca -->
# Performances

## Mesurer votre jeu

%%code 1%%

La deuxième commande rejoue toujours les mêmes entrées, ce qui permet de comparer deux versions. Elle produit `frames.html`, qui détaille chaque image : règles du jeu, rendu et GPU. Dans Studio, le **Profiler** montre la même chose pendant que vous jouez.

Mesurez sur l’appareil qui compte pour vous. Les résultats d’un ordinateur puissant en disent peu sur un téléphone.

Vous pouvez suivre vos propres valeurs : donnez-leur un nom et elles figurent dans chaque rapport.

%%code 2%%

## Si le jeu est lent

1. Cherchez d’abord d’où vient la lenteur. Afficher moins de pixels n’accélère pas des règles trop lourdes.
2. GPU : désactivez **Shadows** pour les lumières que personne ne remarque, réduisez la **Distance** de l’herbe, ou utilisez `SceneResolution::Auto`.
3. Règles : préférez **Box** et **Ball** pour de nombreux corps, et séparez les **Layers** qui ne se rencontrent jamais.
4. Mémoire : les images de 4096 pixels sont rarement vues en entier. `"texture": { "max_edge": 1024 }` dans `assets.json` en limite une, et `mobile_max_edge` ne la limite que sur les téléphones.
