<!-- english: dd96ae4ce283 -->
# Votre propre éditeur

Le paquet `rnkit-editor` relie le clavier à un texte que votre app dessine elle-même, comme une page avec ses propres polices, une diapositive ou une cellule. Si le système peut dessiner le texte, utilisez [`text_field` et `text_area`](./text-input.md).

%%code 1%%

## Saisir

%%code 2%%

`Typed` est un texte et sa sélection, de `from` à `to`. Le curseur est à `to`. Les positions comptent des unités UTF-16, comme le font les claviers des deux systèmes.

- La closure donne le texte sur lequel travaille le clavier. `None` cache le clavier.
- `on_type` reçoit chaque changement, lettre par lettre. Tant que `composing` est vrai, le clavier est encore en train de composer une syllabe coréenne ou un mot japonais. Dessinez-le comme n’importe quel texte.
- Après un changement, c’est ce que donne la closure qui fait foi. Une app qui transforme un guillemet droit en guillemet typographique n’a qu’à donner l’autre texte.

La vue elle-même n’affiche rien. Placez-la à l’endroit du curseur, sur une ligne de haut : le système affiche à côté ses suggestions et la liste d’un clavier japonais.

## Un long document

Donnez le paragraphe où se trouve le curseur, pas tout le document. Deux appels s’occupent de ce qui l’entoure :

- `change(old, new, caret)` dit ce qui a été remplacé : d’où à où, et par quoi. Appliquez-le au document.
- `on_delete_at_start` reçoit la touche d’effacement quand il n’y a rien avant le curseur. Joignez alors le paragraphe au précédent.

## Le clavier

`on_keyboard` dit quelle part de la fenêtre le clavier recouvre, pour que la page puisse ramener le curseur au-dessus. Un utilisateur peut fermer le clavier et continuer à lire. Quand il touche de nouveau le texte, changez le nombre de `recall` et le clavier revient.

Les autres systèmes affichent ici une zone de texte, ce qui suffit pour tester un document sur votre ordinateur.
