<!-- english: ea08d587e29b -->
# Votre première app

Nous allons créer un compteur et le modifier pendant qu’il tourne. Partez d’un projet créé avec le [démarrage rapide](quick-start.md).

## Écrire un écran

`src/app.rs` contient les onglets de l’app, et chaque écran a son dossier dans `src/screens`. Remplacez le contenu de `src/screens/home/mod.rs` par ceci :

%%code 1%%

Lancez `rnkit dev web` et appuyez sur les boutons. Les tests du nouveau projet cherchent l’écran que vous venez de remplacer : adaptez-les ou supprimez-les quand vous écrivez le vôtre.

- `#[screen]` marque une fonction qui renvoie un écran. Elle s’exécute une seule fois, à l’ouverture de l’écran.
- `state(|| 0)` crée une valeur qui appartient à l’écran. Vous pouvez copier `count` dans autant de closures que nécessaire.
- `col!` et `row!` disposent leurs enfants en colonne et en ligne.
- `text(move || ...)` lit `count`. Un appui ne met donc à jour que ce texte ; les boutons ne bougent pas.

## Le modifier pendant qu’il tourne

Laissez tourner `rnkit dev`. Ajoutez un troisième bouton dans `row!` et enregistrez :

%%code 2%%

Le bouton apparaît dans l’app ouverte. Si le code ne compile pas, le dernier écran valide reste en place et l’erreur apparaît dans le terminal. Corrigez-la et enregistrez de nouveau.

## En faire un composant

Déplacez la ligne dans un composant et ajoutez un paramètre pour le pas :

%%code 3%%

Dans l’écran, utilisez-le avec `stepper(count, 1)` et `stepper(count, 10)`. Les deux modifient le même nombre.

## Le lancer sur un téléphone

%%code 4%%

Le même code s’affiche maintenant avec les contrôles d’UIKit ou d’Android. Un vrai iPhone exige le mode développeur et un certificat Apple Development. Tout ce qui concerne les appareils se trouve dans [Lancer et modifier une app](run.md).

## Et ensuite

- [État](../guide/state.md) : partager des données entre plusieurs écrans.
- [Navigation](../guide/navigation.md) : ajouter des onglets et des écrans de détail.
- [Tests](../testing.md) : vérifier l’app sur toutes les plateformes.
