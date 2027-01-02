<!-- english: 5382d01878a7 -->
# Classements et succès

Le paquet `rnkit-scores` envoie les scores et les succès à Game Center sous iOS et macOS, et à Google Play Games sous Android. Windows, Linux et le web n’ont pas de service de ce genre : chaque appel y répond `ScoresError::Unsupported`. C’est aussi le cas avant macOS 12.

## Mise en place

%%code 1%%

- **iOS, macOS** : activez Game Center pour l’identifiant, et créez les classements et les succès dans App Store Connect.
- **Android** : créez le jeu sous Play Games Services dans la Play Console, et indiquez-y la signature du build. Si vous signalez un succès par étapes, rendez-le progressif, avec 100 étapes.

## Utilisation

%%code 2%%

Appelez `sign_in` une fois au démarrage du jeu. Si personne n’est connecté, tous les autres appels répondent `ScoresError::SignedOut` et le jeu continue. `show_board` et `show_achievements` ouvrent les pages dessinées par le système.

Un score vient de l’appareil du joueur et peut donc être falsifié. Vérifiez sur votre propre serveur tout ce qui a de la valeur.
