<!-- english: bce672f27763 -->
# Dessin

Des tracés vectoriels sur un canevas, avec les entrées du pointeur et du stylet.

Activez la fonctionnalité `canvas` de `rust-native-kit` dans la crate des écrans et dans l’hôte natif correspondant. La [carte postale](../../examples/counter/src/ink.rs) se lance avec `--ink` sous macOS, `-ink` sous iOS, `screen=ink` dans l’hôte Android en Rust, `--rust --ink` sous Windows et `#ink` sur le web.

%%code 1%%

- Les coordonnées partent du coin supérieur gauche, en unités logiques. Un redimensionnement par la plateforme met à l’échelle les tracés comme les entrées. Utilisez `fill` ou `stroke` avec un constructeur de tracé pour les lignes, les segments quadratiques et cubiques, les cercles et les rectangles arrondis. Les couleurs acceptent `.with_alpha(0..=255)` ou `.opacity(0.0..=1.0)`.
- `.on_pointers(move |samples| ...)` reçoit les données natives, avec les points historiques quand l’appareil les fournit. Le runtime fait un seul rendu après avoir traité un lot. Identifiez les contacts par `(kind, id)`. La pression et l’inclinaison sont facultatives. Un trait annulé n’est suivi d’aucun relâchement. Ouvrir un écran modal, retirer la surface ou remplacer un hôte annule les contacts en cours.
- Chaque closure de dessin suit l’état qu’elle lit. Les adaptateurs conservent le début inchangé de la suite de tracés complets. Les formes sont rendues par Core Graphics, le Canvas d’Android, la géométrie de tracé de WinUI et le Path2D du navigateur. Quand un changement est observé, la closure reconstruit tout de même le dessin logique entier. Pour de très gros documents, prenez un moteur de dessin spécialisé.
- Ajoutez une description accessible et des contrôles pour les actions possibles sans glisser. Dans l’exemple, on peut au clavier ajouter une étoile, annuler un trait ou effacer le dessin.
