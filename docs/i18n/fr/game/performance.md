<!-- english: d7a9e6a9226f -->
# Performances

## Mesurer votre jeu

%%code 1%%

La deuxième commande rejoue toujours les mêmes entrées, ce qui permet de comparer deux versions. Elle produit `frames.html`, qui détaille chaque image : règles du jeu, rendu et GPU. Dans Studio, le **Profiler** montre la même chose pendant que vous jouez.

Mesurez sur l’appareil qui compte pour vous. Les résultats d’un ordinateur puissant en disent peu sur un téléphone.

Vous pouvez suivre vos propres valeurs : donnez-leur un nom et elles figurent dans chaque rapport.

%%code 2%%

## Nos chiffres

MacBook Pro avec M1 Pro, 1920 × 1080, High, dans une copie des sources, janvier 2027. Le CPU et le GPU travaillent en parallèle : c’est le plus lent des deux qui fixe la fréquence d’images.

| Scène | CPU | GPU | Images par seconde |
| --- | ---: | ---: | ---: |
| 10 000 objets avec soleil et ombres | 6,4 ms | 12,2 ms | 84 |
| 3 000 caisses qui tombent les unes sur les autres | 11,6 ms | 8,4 ms | 87 |
| 64 lampes sans ombres au-dessus de 1 200 objets | 3,7 ms | 9,1 ms | 114 |
| Environ 100 objets avec ciel, ombres et métal | 4,0 ms | 9,4 ms | 111 |

D’autres programmes utilisaient aussi le GPU pendant les mesures : ces chiffres sont donc plutôt pessimistes.

iPhone 17, des collines avec de l’herbe, un lac et un personnage, 2622 × 1206 :

| Réglage | Images par seconde |
| --- | ---: |
| Par défaut | 60, sans aucune image en retard sur 1 409 |
| 120 demandées, résolution choisie automatiquement | 118 |

À 120, le téléphone chauffe en moins de deux minutes et le système le ralentit. Les jeux sont donc réglés sur 60 au départ.

## Si le jeu est lent

1. Cherchez d’abord d’où vient la lenteur. Afficher moins de pixels n’accélère pas des règles trop lourdes.
2. GPU : désactivez **Shadows** pour les lumières que personne ne remarque, réduisez la **Distance** de l’herbe, ou utilisez `SceneResolution::Auto`.
3. Règles : préférez **Box** et **Ball** pour de nombreux corps, et séparez les **Layers** qui ne se rencontrent jamais.
4. Mémoire : les images de 4096 pixels sont rarement vues en entier. `"texture": { "max_edge": 1024 }` dans `assets.json` en limite une, et `mobile_max_edge` ne la limite que sur les téléphones.
