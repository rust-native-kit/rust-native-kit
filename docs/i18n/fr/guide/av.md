<!-- english: bb223f3743fc -->
# Échantillons et fichiers vidéo

Le paquet `rnkit-av` donne à une app les échantillons du microphone, joue ceux qu’elle produit et écrit des vidéos à partir de pixels. Pour lire un fichier ou enregistrer dans un fichier, utilisez [`rnkit-media`](./media.md).

%%code 1%%

Il fonctionne sous iOS, macOS et Android. Les autres systèmes répondent `AvError::Unsupported`.

## Écouter

%%code 2%%

%%code 3%%

Les échantillons arrivent sur un seul canal, à la fréquence que vous indiquez, quel que soit le format d’enregistrement de l’appareil. `heard()` les compte. Appelez-la de temps en temps, par exemple pour un compteur à l’écran : sous iOS, c’est aussi elle qui fait reprendre l’enregistrement après un appel téléphonique qui occupait le micro. Libérer `voice` jette tout.

## Jouer des échantillons

%%code 4%%

La closure s’exécute sur un thread audio chaque fois que l’appareil a besoin de données. Elle remplit tous les échantillons reçus, de -1 à 1. N’y attendez jamais rien : pas de fichier, pas de réseau, pas de verrou qu’un autre thread garde longtemps.

Son deuxième argument est le temps qui reste avant que le premier de ces échantillons soit entendu. Un lecteur affiche l’image correspondante après ce délai, sans quoi les lèvres et la voix se décalent. Il est long avec un casque Bluetooth.

## Écrire une vidéo

%%code 5%%

La vidéo est un MP4 en H.264 et AAC, écrit par l’encodeur de l’appareil. Les images sont en rouge, vert, bleu, suivis d’un octet qui n’est pas lu. Le son a deux canaux à `FILM_RATE`.

- Travaillez sur votre propre thread. `picture` et `sound` attendent tant que l’encodeur est occupé. `takes_picture` et `takes_sound` disent s’il faudrait attendre, ce qui vous laisse dessiner l’image suivante entre-temps.
- Gardez le son un peu en avance sur l’image. Certains encodeurs n’acceptent plus de l’un tant qu’ils n’ont pas reçu l’autre.
- `AvError::Unsupported` signifie que l’appareil n’a pas d’encodeur pour cette taille. Essayez-en une plus petite.
- Une vidéo libérée avant `finish` supprime son fichier.

`decode_sound(path)` lit un fichier audio, ou le son d’une vidéo, sous forme d’échantillons pour `FilmWriter::sound`.
