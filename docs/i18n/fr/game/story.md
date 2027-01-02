<!-- english: c6e902a2bd02 -->
# Interface, dialogues et objets

## Menus et HUD

Tout ce qui s’affiche par-dessus le jeu est un **Widget** : textes, boutons, images, jauges, sticks et panneaux. Choisissez **Create → Add HUD button** et placez-le par rapport à un bord ou au milieu, pour qu’il s’adapte à tous les écrans.

- Un panneau range ses enfants en ligne ou en colonne, et **Scroll children** en fait une liste.
- **Several lines** coupe le texte en lignes. En coréen et en japonais, la coupure peut se faire à l’intérieur d’un mot, là où la langue le permet.
- Au clavier comme à la manette, on passe d’un bouton à l’autre sans rien avoir à programmer.
- On peut faire glisser des éléments d’un endroit à un autre avec **Carry as** et **Accepts**.

%%code 1%%

Cherchez le bouton une seule fois avec `player.button("Resume")`.

## Dialogues

Écrivez les personnages, les objets et les quêtes dans un seul fichier texte, et enregistrez-le avec le type `story`.

%%code 2%%

1. Dans Studio, choisissez **Add dialogue panel**. Changez son apparence, mais gardez les noms de ses éléments.
2. Ajoutez **Talker** au personnage, et entrez `elder` dans **Talk**.

Dans un nouveau projet, cela ne demande aucun code. Le héros reste immobile pendant les dialogues.

Les erreurs sont signalées avant le lancement du jeu, avec le fichier et la ligne. Studio a aussi un éditeur pour ces fichiers.

| Ligne | Ce qu’elle fait |
| --- | --- |
| `Name: words` | Quelqu’un parle. `: words` est le narrateur. |
| `> words`, `> [gold >= 10] words` | Une réponse, et une réponse soumise à une condition |
| `if herb, not herbs.done` … `else` | Toutes les conditions doivent être vraies |
| `give`, `take`, `set` | Changer des objets et des nombres |
| `start`, `finish` | Les quêtes. `finish` prend ce qui est demandé et donne la récompense. |
| `tell open_gate` | Appeler votre code, dans `ProjectScene::told` |

## Objets et inventaire

`Progress` contient l’inventaire, les nombres, les quêtes et les succès. Sauvegardez-le avec la partie.

%%code 3%%

**Add bag panel** crée un inventaire de 24 emplacements, qui s’ouvre avec I. On y déplace et regroupe les objets par glisser-déposer.

## Traduire le jeu

La phrase d’origine sert elle-même de clé. Enregistrez `{ "Herb": "약초" }` avec le type `texts` et l’identifiant `texts.ko`, puis appelez `book.speak("ko")`. Une phrase sans traduction reste telle qu’elle est écrite. `book.texts().template(&book.story)` crée le fichier à remettre au traducteur.

## Succès

%%code 4%%

`progress.new_achievements(&book.story)` signale chaque succès une seule fois. [Game Center et Google Play](/guide/scores) prennent ensuite le relais.
