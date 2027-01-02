<!-- english: ec291bbbf936 -->
# Publier un jeu

%%code 1%%

Le build Windows se fait sous Windows, et les builds iPhone et Mac sur un Mac. `--target ios-sim` est destiné au simulateur. `rnkit game doctor --target android` vous signale ce qui manque avant de lancer un long build.

## Dans game.json

%%code 2%%

- **icon** est un PNG de 1024 × 1024 sans transparence.
- **build** doit augmenter à chaque envoi vers un store.
- **orientation** vaut `landscape`, `portrait` ou `any`.
- **android** crée un paquet qui peut utiliser les achats, les classements, les manettes et la vibration. Les nouveaux projets l’ont. Les clés sont les mêmes que pour [une app](/start/settings).

Un build pour iPhone contient un fichier de confidentialité qui déclare qu’aucune donnée n’est collectée. Si votre jeu en collecte, placez votre propre `PrivacyInfo.xcprivacy` dans le projet.

## Achats

Listez ce que vous vendez dans un fichier de type story. Les noms sont les identifiants de produit du store.

%%code 3%%

[Achats intégrés](/guide/store) décrit le paquet qui parle aux stores. Pour chaque achat qui arrive :

1. Attendez s’il est `pending`.
2. Appelez `progress.deliver(&book.story, &purchase.product, &purchase.id)`. Cette fonction remet chaque achat une seule fois, même quand le store le signale deux fois.
3. Sauvegardez. Ensuite seulement, prévenez le store avec `finish`, ou avec `consume` pour ce qui peut être racheté.

Pour les achats de valeur, faites la vérification sur votre propre serveur.

## Classements

[Classements et succès](/guide/scores) traite de Game Center et de Google Play Games.

## Ce qui a été testé

| | État |
| --- | --- |
| Mac (Apple silicon) | Jeux, Studio, paquets |
| Windows avec Direct3D 12 | Jeux, Studio, paquets |
| iPhone 17 | Jeux seuls et dans une app, 60 et 120 images par seconde |
| Android | Dans l’émulateur seulement. Pas encore sur un téléphone. |
| Linux | Serveurs et outils. Aucun paquet pour les joueurs. |
| Web | Non pris en charge |

Les éléments suivants sont écrits et compilent, mais n’ont pas été testés en conditions réelles : la vibration d’une manette, ainsi que les achats et les classements d’un jeu dans un store. Il n’y a pas encore de paquet pour la publicité.

Un problème reste ouvert : en janvier 2027, au cours de plusieurs heures de tests, l’iPhone a redémarré une fois de lui-même. La cause est inconnue et le problème ne s’est pas reproduit.

Le moteur est jeune. Des noms de l’API Rust peuvent encore changer, et le [journal des modifications](https://github.com/rust-native-kit/rust-native-kit/blob/main/CHANGELOG.md) vous dit quand.
