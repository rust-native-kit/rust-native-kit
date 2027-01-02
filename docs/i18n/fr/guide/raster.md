<!-- english: cd09a82ba1c2 -->
# Lettres et images en pixels

Le paquet `rnkit-raster` mesure et dessine des lettres avec les polices du système et lit des fichiers d’images. Il s’adresse aux apps qui posent elles-mêmes les pixels à l’écran, comme avec [`rnkit-gl`](./gl.md). Le texte d’un écran ordinaire n’en a pas besoin.

%%code 1%%

## Mesurer une ligne

%%code 2%%

Toutes les mesures valent pour des lettres de taille 1. Multipliez-les par la taille. Les lettres occupent les mêmes places à toutes les tailles : une ligne que vous avez coupée une fois le reste donc à tous les niveaux de zoom.

`positions` contient une place pour chaque unité UTF-16 et une pour la fin. Les unités d’un même caractère, comme celles d’un emoji, partagent une place.

Une famille absente du système est remplacée par la police du système. Les polices placées dans `assets/fonts` de l’app fonctionnent [par leur famille](./fonts.md).

## Dessiner une ligne

%%code 3%%

`left` et `top` mènent du début de la ligne de base au premier pixel. Chaque pixel est un octet qui dit quelle part est couverte : une même texture sert donc pour toutes les couleurs. Avec des emoji, `color` est vrai et un pixel a quatre octets.

Gardez ce que vous avez dessiné. Une texture avec les lettres d’une page est bien plus rapide que de les redessiner à chaque image.

## Lire une image

`decode(file, width, height)` produit une image exactement à la taille demandée. `decode_photo(file, most)` remet une photo dans le sens où elle a été prise et garde ses proportions, avec environ `most` pixels. Les deux prennent les octets du fichier et lisent ce que lit le système : PNG, JPEG, GIF, WebP et, sur les appareils actuels, HEIC. Pour tout le reste, elles répondent `None`.

Les deux sont lentes avec une grande photo. Appelez-les sur votre propre thread.

## Autres systèmes

macOS, Windows et le web mesurent les lettres avec une moyenne, ne dessinent rien et ne lisent aucune image. Un test sur votre ordinateur peut exécuter une mise en page, mais pas la comparer à celle d’un appareil.
