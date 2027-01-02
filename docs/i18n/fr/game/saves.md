<!-- english: 43b4a4539559 -->
# Sauvegardes

%%code 1%%

Chaque fichier a une somme de contrôle, et le précédent est conservé comme copie de secours. Si le courant est coupé en pleine écriture, `load` renvoie l’ancien fichier et l’indique dans `source`.

`SaveWriter` écrit sur un autre thread. Une grosse sauvegarde ne fait donc pas saccader le jeu.

## Faire évoluer le format

%%code 2%%

Testez la migration avec un fichier de la version qu’ont vos joueurs.

## Temps écoulé hors du jeu

`Away` indique combien de temps le jeu est resté fermé, jusqu’à une limite que vous fixez, pour une ferme qui pousse ou une boutique qui rapporte. Si l’horloge a été reculée, le résultat est zéro.

%%code 3%%
