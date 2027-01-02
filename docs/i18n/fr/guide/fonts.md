<!-- english: 77bd63934e30 -->
# Polices

Les polices de l’app, et pour chaque texte la famille, la hauteur de ligne et l’espacement des lettres.

Listez les fichiers de police sous `[package.metadata.rnkit.app]` dans le Cargo.toml de l’app, avec des chemins relatifs à la racine de l’app.

%%code 1%%

Nommez une police par sa famille. C’est la graisse du texte qui choisit le fichier.

%%code 2%%

Le build lit la famille et la graisse dans chaque fichier et les affiche :

%%code 3%%

Utilisez la famille indiquée sur cette ligne. C’est la famille typographique de la police, la même pour ses fichiers plus maigres et plus gras. Le nom du fichier n’a pas d’importance.

Une famille que l’app ne liste pas est une police du système, comme `Georgia`. Si la famille n’existe ni dans l’app ni dans le système, le texte prend la police de la plateforme.

## Hauteur de ligne et espacement des lettres

%%code 4%%

Les deux sont en points et fonctionnent avec n’importe quelle police, même sans `.font(...)`. Un espacement négatif resserre les lettres.

## Souligner et barrer

`.underline()` trace une ligne sous les lettres, et `.strikethrough()` une ligne au travers. Un lecteur d’écran n’annonce ni l’une ni l’autre. Si un texte barré signifie que la chose n’existe plus, précisez-le dans le texte voisin.

## Règles pour les fichiers

- Des fichiers TrueType et OpenType à une seule police : `.ttf` et `.otf`. Une collection (`.ttc`) et une police web (`.woff2`) sont refusées.
- Des chemins sous `assets/`. Un fichier pèse au plus 32 Mio.
- Un seul fichier pour chaque graisse et chaque inclinaison d’une famille. Le build refuse un deuxième fichier avec la même famille, la même graisse et la même inclinaison.
- Un texte dont la graisse manque dans la famille prend la graisse la plus proche.

## Où le build les place

RNKit copie les fichiers dans `rnkit-fonts/`, sous des noms qui indiquent la famille et la graisse.

| Plateforme | Comment l’app trouve une police |
| --- | --- |
| iOS | `UIAppFonts` dans l’Info.plist |
| macOS | `ATSApplicationFontsPath` dans l’Info.plist |
| Android | `assets/rnkit-fonts/` |
| Windows | `rnkit-fonts/` à côté du programme |
| Web | `rnkit-fonts.css` avec un `@font-face` par fichier |

N’écrivez ni `UIAppFonts` ni `ATSApplicationFontsPath` dans la table plist de Cargo.toml : le build s’en charge.

Sur le web, servez `rnkit-fonts/` et `rnkit-fonts.css` avec le reste du site. Un texte s’affiche dans la police de repli jusqu’à l’arrivée de son fichier.

## Des polices dans un paquet

Un paquet de bibliothèque liste ses polices sous `[package.metadata.rnkit]`. Chaque app qui dépend de lui les reçoit.

%%code 5%%

Son code et celui de l’app nomment la famille de la même façon.

## Licences

Un fichier de police dans une app est une copie que vous distribuez. Vérifiez que la licence de la police autorise son intégration dans une application.
