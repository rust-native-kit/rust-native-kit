<!-- english: 75145d672acf -->
# Un jeu dans une app

Un jeu peut être une vue d’une app [Rust Native Kit](/), entre des boutons et des listes ordinaires.

%%code 1%%

`--dry-run` montre les changements sans les appliquer. Vos écrans ne sont pas modifiés.

%%code 2%%

- Le jeu commence quand la vue apparaît et se termine quand elle disparaît.
- Il s’arrête pendant que l’app est en arrière-plan, puis reprend où il en était.
- `try_game_view` est destinée à une scène dont le chargement peut échouer. Affichez un message dans ce cas.
- Une vue peut dessiner tout le temps, seulement quand quelque chose change, ou pas du tout. Un jeu de plateau qui attend un coup ne devrait pas faire chauffer le téléphone.

Sur iPhone, Android, macOS et Windows, la vue est dessinée directement par le GPU, sans navigateur.
