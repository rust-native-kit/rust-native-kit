<!-- english: d2f213615e54 -->
# Vidéo, son et enregistrement

Le paquet `rnkit-media` lit des vidéos et des sons et enregistre le microphone, avec le lecteur de chaque plateforme.

| Plateforme | Lecteur | Image | Enregistreur |
| --- | --- | --- | --- |
| iOS | `AVPlayer` | `AVPlayerViewController` | `AVAudioRecorder` |
| macOS | `AVPlayer` | `AVPlayerView` | `AVAudioRecorder` |
| Android | `ExoPlayer` de Media3 | `PlayerView` | `MediaRecorder` |
| Windows | `MediaPlayer` | `MediaPlayerElement` | `MediaCapture` |
| Web | `<video>` | `<video>` | `MediaRecorder` |

%%code 1%%

## Lire une vidéo

%%code 2%%

`player()` appartient à l’écran qui l’a créé et s’arrête quand l’écran se ferme. `load` ouvre le fichier et attend. Utilisez `Media::file(path)` pour un fichier de l’appareil.

| Appel | |
| --- | --- |
| `play`, `pause`, `toggle` | Après la fin, `play` recommence au début |
| `seek(seconds)` | |
| `volume(0.0..=1.0)` | Les navigateurs d’iPhone l’ignorent |
| `rate(0.25..=4.0)` | La hauteur de la voix ne change pas |
| `repeat(true)` | Reprend au début une fois la fin atteinte |

L’image s’affiche avec les commandes du système. `.controls(false)` les cache si vous voulez les vôtres, et `bind_controls` et `bind_fit` suivent un état. Affichez un lecteur à un seul endroit à la fois.

## Jouer un son

Un son est un lecteur sans `video` :

%%code 3%%

## Suivre le lecteur

`status()` tient une vue à jour, environ quatre fois par seconde pendant la lecture :

- `state` : `Idle`, `Loading`, `Playing`, `Paused`, `Ended` ou `Failed`
- `position`, `duration` et `buffered` en secondes. `duration` vaut `None` avant l’ouverture du fichier et pour un flux en direct
- `error` : ce qu’a dit le système, un message destiné à qui corrige le problème, pas au spectateur

Un navigateur ne lance aucun son tant que l’utilisateur n’a rien touché. `error` contient alors la raison et le lecteur reste en pause.

## Enregistrer

%%code 4%%

%%code 5%%

`start` demande au besoin l’accès au microphone et renvoie `MediaError::Denied` si l’utilisateur refuse. `status().level` va de 0 à 1 pour un indicateur de niveau, environ dix fois par seconde. `cancel` jette l’enregistrement, tout comme la fermeture de l’écran.

Le fichier est en AAC dans un M4A, parmi les fichiers temporaires de l’app : déplacez-le ou envoyez-le pour le garder. Dans un navigateur, `path` est une adresse `blob:` et `mime` nomme le format, qui peut être WebM.

Sous Windows, ce sont les réglages de confidentialité du système qui décident de l’accès au microphone. S’ils le refusent, `start` renvoie `MediaError::Denied`. `level` montre le microphone par défaut.

## Derrière d’autres apps

- **iOS** : le lecteur se met en pause. Un enregistrement cesse d’avancer quand le système suspend l’app.
- **Android** : le lecteur se met en pause. Il le fait aussi pour un appel, pour un autre lecteur et quand on débranche le casque. Android coupe le microphone d’une app qui reste derrière les autres.
- **macOS, Windows, web** : le son continue.

Pour les échantillons du microphone, un son produit par l’app ou des vidéos faites de pixels, voir [`rnkit-av`](./av.md).

Ce paquet ne couvre pas la lecture derrière d’autres apps, les commandes sur l’écran verrouillé, les sous-titres, votre propre image dans l’image ni les vidéos protégées. Les fichiers lisibles dépendent du système. Le MP4 en H.264 et AAC est le choix sûr. HLS fonctionne sous iOS, macOS et Android ; sous Windows et dans un navigateur, testez d’abord votre flux.
