<!-- english: 241de859a852 -->
# Passer à la version 0.4

Rust Native Kit 0.4 tient à jour les projets natifs d’une app et fixe les parties de l’API qui [restent compatibles](./stability). La version 0.3 avait ajouté des [clients réseau et des requêtes en cache](../guide/networking) facultatifs, ainsi que la version 3 du protocole d’inspection. L’app, la CLI, DevTools et les crates d’interface partagées doivent appartenir à la même ligne. Un projet 0.3 peut garder ses outils actuels jusqu’à ce que vous soyez prêt à le reconstruire. Le format des écrans est toujours le 7.

## Mettre à niveau une app de crates.io

Enregistrez le manifeste et le lockfile actuels dans le gestionnaire de versions. Arrêtez toute session `rnkit dev` de cette app avant de changer la CLI. Lancez ces commandes dans le dossier qui contient le manifeste du workspace de l’app.

%%code 1%%

`rnkit upgrade` met à niveau l’app, ainsi que les crates du même dépôt Git qu’elle utilise par chemin et leur workspace. Une exigence comme `"0.3"` devient `"0.4"`, tandis qu’un intervalle comme `">=0.3, <0.5"` reste. `rnkit upgrade --check` liste les fichiers sans rien écrire.

La commande suit la version la plus récente. Pour reproduire exactement la 0.4.0, installez sa CLI avec `cargo install rnkit --version '=0.4.0' --locked`. Dans la table `[workspace.dependencies]` existante, changez la version de ceux des paquets suivants que votre app utilise déjà. Gardez leurs fonctionnalités, comme `canvas`.

%%code 2%%

Après une modification à la main, lancez `cargo update --workspace` et relisez les changements dans les deux fichiers Cargo. Un [paquet d’interface](../guide/parts) partagé qui exige `"0.2"` ou `"0.3"` a lui aussi besoin d’une version compatible avec 0.4. `cargo tree -d` permet de repérer deux versions d’un même type d’interface Rust. Vérifiez que `lock.status` vaut `matching` dans `rnkit context --json`, puis construisez chaque cible que vous distribuez. Démarrez une nouvelle session `rnkit dev`.

Une CLI compilée avec `scripts/install.sh` met aussi à niveau une telle app. Si elle est plus ancienne que la version publiée, celle de crates.io la remplace.

## Projets natifs

Les fichiers de `hosts` appartiennent à votre app. `rnkit upgrade` y fusionne ce que le kit a changé depuis leur création et garde vos modifications. Relisez le résultat comme n’importe quelle fusion avant de commiter. Si le kit et vous avez changé les mêmes lignes, le fichier reste tel quel et la commande affiche ce qui lui manque encore. Un commentaire que vous avez mis à côté du même code est gardé et ne compte pas comme un conflit.

`rnkit upgrade --check` et `rnkit doctor` listent les fichiers en retard sans rien écrire. Une mise à niveau vers 0.4 depuis une CLI plus ancienne s’arrête avant cette étape : lancez alors `rnkit upgrade` une seconde fois.

## Apps avec des chemins locaux

Les apps qui utilisent des chemins locaux suivent la copie du dépôt. Mettez à jour ces chemins ou la copie, puis recompilez sa CLI. Pour une app générée avant la 0.1.7, relisez les [changements des hôtes natifs](../guide/layout#window-and-page-bounds) qui concernent la rotation et le contenu bord à bord.

## Depuis la 0.3

| Message du compilateur | Ce qu’il faut changer |
| --- | --- |
| `non-exhaustive patterns: _ not covered` | Ajoutez une branche `_`, pour les valeurs d’une version ultérieure. Cela peut arriver avec `Permission`, `PermissionStatus`, `Connection`, `Haptic`, `Curve`, `ImageFit`, `SheetHeight`, `DrawerMode`, `SocketState`, `ListError`, `NavigationError`, `ComputeError`, `PointerKind`, `GestureSignal` et `VisitKind`. |
| `cannot create non-exhaustive struct` | Comparez les champs dont vous avez besoin plutôt qu’un `GestureEvent`, `ScrollMetrics`, `CrashReport`, `TransferProgress`, `ImageCacheStats`, `NetworkEvent` ou `NetworkPage` entier. |
| `match` ou littéral de struct de `FieldCommand`, `Edit`, `SheetOptions` ou `Font` dans un hôte personnalisé | Ajoutez `FieldCommand::Tell` et `Select`, `Edit::Selected`, `SheetOptions::max_width`, ainsi que `Font::underline` et `strikethrough`. |
| `expected Kind::SecretField` dans un moteur de rendu personnalisé | Dessinez-le comme `Kind::TextField` et cachez les lettres. Son opcode de création est 37. `Command::Around` est 38. |

Construisez et distribuez l’hôte natif avec les écrans. Un hôte 0.3 ne sait pas lire les nouvelles commandes.

## Depuis la 0.2

Le réseau est facultatif. Choisissez les fonctionnalités Cargo dont vous avez besoin et gardez les clients natifs dans `src/api.rs`. Déplacez les caches de données partagés dans un `#[model]`. Une app existante peut garder son propre transport. Reconstruisez l’hôte natif pour enregistrer les nouvelles fonctions d’API, mettez à jour le guide local pour assistants avec `rnkit ai` et relancez `rnkit dev`. Les outils qui parlent directement le protocole d’inspection doivent gérer `network.since` et la nouvelle réponse `network`.

Une app générée avant la 0.3 peut avoir besoin du réglage de lint suivant si ses sources Rust mentionnent `rnkit_vm_guest`. Fusionnez-le avec la table `[lints.rust]` si elle existe déjà.

%%code 3%%

## Code des écrans

Si vous venez de la 0.1, vérifiez aussi ces changements introduits par la 0.2.

| Code existant ou symptôme | Ce qu’il faut changer |
| --- | --- |
| `keyed(key, build)` | Utilisez [`switch_view(key, build)`](../guide/layout#conditional-content). L’ancien nom fonctionne encore, avec un avertissement de dépréciation. Ajoutez [`.transition(...)`](../guide/animation#timing-and-view-replacement) pour animer les remplacements. |
| Le contenu est coupé sur les côtés pendant un glissement | Donnez toute la page à la transition, et appliquez la marge intérieure au contenu de chaque page. |
| Un gestionnaire d’appui sur le fond ne sert qu’à retirer le focus d’un champ | Supprimez-le sur les surfaces RNKit standard. Vérifiez [le transfert du focus et la mise en page avec le clavier](../guide/text-input#the-keyboard-on-a-phone) dans la page et dans les feuilles. |
| Un pied de page doit rester derrière le clavier | Mettez `.keyboard_overlay(|| true)` sur la pile la plus externe. Ne le mettez pas si la racine doit se redimensionner au-dessus du clavier sur les hôtes mobiles pris en charge. |
| Une feuille défilante a besoin d’une poignée au-dessus de la liste | Choisissez une [feuille dimensionnée](../guide/dialogs#choose-the-mobile-sheet-size-and-surface) et appelez `.floating_grabber(tint)`. La méthode existante `.grabber(bool)` fonctionne toujours. |

Dans un moteur de rendu personnalisé, `SheetOptions::grabber` devient `Option<SheetGrabber>`. Utilisez `Hidden`, `System` ou `Floating { tint }`. Traitez `Curve::Bezier` partout où vous distinguez les courbes. Remplissez les nouveaux champs de mise en page et de décoration avec `..Default::default()` quand cela convient. Reportez à `Renderer::finish_updates` le travail qui a besoin de tous les éléments frères. Lancez les [contrôles d’interruption](../transition-testing) sur un écran compilé et sur un écran rechargé.

## Builds pour les stores et mises à jour à distance

Pour chaque app encore distribuée, gardez l’ancienne révision des sources, la CLI, le lockfile et la fiche du build envoyé au store. Un build au format 6 ne peut pas appliquer une mise à jour au format 7. Pour le corriger, empaquetez le correctif avec ses outils d’origine et vérifiez-le par rapport à la fiche d’origine.

Pour la 0.3.0, reconstruisez l’app native, enregistrez la fiche du nouveau build et distribuez-le. Vérifiez le [paquet de mise à jour par rapport à cette fiche](../ota#check-a-store-build) avant de l’envoyer aux installations correspondantes.
