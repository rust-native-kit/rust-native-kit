<!-- english: f70e2170606b -->
# Son

Enregistrez un fichier WAV ou Ogg Vorbis dans `assets.json` avec le type `audio`. Sélectionnez un objet, choisissez le son dans **Project** et appuyez sur **Assign**. Cela suffit pour une cascade ou de la musique.

## Depuis le code

%%code 1%%

Il y a cinq groupes : `Music`, `Effects`, `Voice`, `Ambience` et `Ui`. Chacun a son propre volume, que votre menu d’options peut proposer. 32 sons peuvent jouer en même temps. Au-delà, les plus importants et les plus forts sont prioritaires.

## Son spatialisé

Un son doté d’une position s’affaiblit avec la distance et s’entend du bon côté. Placez un **Audio listener** sur la caméra ou sur le héros.

| À ajouter | Pour |
| --- | --- |
| Reverb zone | Une salle, une grotte. **Decay** est le temps que met l’écho à disparaître. |
| Sound zone, High cut 500 | Sous l’eau |
| Sound zone, Low cut 400 et High cut 3000 | Une radio, un téléphone |
| Sound zone, Quieter by 0.6 pendant que `voice` joue | Une musique qui s’efface quand quelqu’un parle |

Les murs peuvent étouffer un son. C’est votre jeu qui indique ce qui fait obstacle :

%%code 2%%

## Jeux de rythme

`SongClock` suit le son qu’on entend, pas l’horloge de l’ordinateur. `Lane` évalue la précision d’un appui.

%%code 3%%

Laissez le joueur régler la latence de son casque.
