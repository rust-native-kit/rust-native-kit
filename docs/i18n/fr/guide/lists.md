<!-- english: 8f861a645ebc -->
# Listes

De longues listes qui gardent la position de lecture quand des lignes sont ajoutées, retirées ou redimensionnées.

[L’exemple d’historique](../../examples/counter/src/lib.rs) place une liste de 100 000 messages à côté d’un champ de texte lié. La liste possède les enregistrements et un index de clés `u64` uniques. Chaque plateforme demande les lignes au moment où elle les crée. Renvoyez une String ou une tranche de chaîne statique pour écrire directement dans un texte natif recyclé, ou une View pour un arbre de contrôles interactifs. Le rendu peut s’exécuter plusieurs fois et ne doit pas modifier les données de la liste pendant la construction.

%%code 1%%

Pour des messages entrants, utilisez `.follow_end(Follow::WhenAtEnd)`. Quand l’utilisateur envoie un brouillon, appelez `handle.append_with_follow([message], Follow::Always)?` pour montrer le message même depuis le milieu de la conversation. L’adaptateur natif reçoit une seule insertion et sa position cible. L’`append` ordinaire suivant applique toujours la règle d’origine de la liste. `Follow::Never`, la valeur par défaut, garde la position actuelle.

La zone d’affichage mesure par défaut 300 × 192 unités logiques. Réglez ses dimensions initiales avec `.min_width()` et `.min_height()`. Les lignes commencent à 48. Placez `.row_height(76)` entre `.key(...)` et `.render(...)` pour changer la hauteur initiale des enregistrements existants et insérés. `set_height(key, height)` applique une mesure tardive. Le handle contient une référence faible. `try_render` permet de traiter comme des erreurs les clés initiales en double.

| Tâche | Handle de la liste |
| --- | --- |
| Charger des pages | `prepend(items)`, `append(items)` |
| Montrer un envoi local en une seule mise à jour | `append_with_follow(items, Follow::Always)` |
| Insérer à côté d’une clé | `insert_before(key, items)`, `insert_after(key, items)` |
| Modifier un enregistrement existant | `replace(key, item)` avec la même clé |
| Déplacer une ligne avec sa hauteur mesurée | `move_before(key, target)`, `move_after(key, target)` |
| Retirer un enregistrement ou vider la liste | `remove(key)` renvoie l’élément, `clear()` jette tout |
| Naviguer | `scroll_to_start()`, `scroll_to_key(key)`, `scroll_to_end()` |

## Tirer pour actualiser

`.refresh(refreshing, load)` permet de tirer la liste vers le bas, comme sur une [vue défilante](scrolling.md#pull-to-load-again). Le geste lance `load`, et la plateforme affiche son propre indicateur d’activité tant que `refreshing` est vrai.

%%code 2%%

iOS et Android ont ce geste. Un ordinateur et un navigateur ne l’ont pas et n’appellent jamais `load`.

## Sections

Une liste accepte des lignes de plusieurs sortes, chacune avec sa hauteur. Mettez les en-têtes de section dans les mêmes données que les lignes, et donnez à chaque sorte son propre rendu.

%%code 3%%

Les clés sont uniques dans toute la liste, en-têtes compris. `.into_node()` donne un même type aux deux sortes de lignes. Un en-tête défile avec ses lignes : il ne reste pas en haut de la liste.

Pour les auteurs d’adaptateurs de liste personnalisés : `Change::Append.follow` contient désormais un `Follow`. Traitez `Never`, `WhenAtEnd` et `Always` dans la mise à jour qui applique les lignes. Pour `WhenAtEnd`, prenez la position d’affichage d’avant l’insertion.

Les insertions gardent l’ordre de l’itérateur. Une clé de référence absente ou une clé entrante en double fait échouer toute l’opération. Déplacer un enregistrement à sa place actuelle n’envoie rien au natif. Insérer à l’une des extrémités utilise l’opération de page correspondante.

Par défaut, le premier enregistrement visible et le décalage à l’intérieur restent en vue. Si vous déplacez cet enregistrement, la vue le suit. Si vous le retirez, le suivant apparaît en haut, dans la limite des extrémités de la liste. Mettez `.preserve_scroll_position(false)` pour garder plutôt un décalage fixe. Un ajout à la fin n’est suivi que si vous l’avez activé et que l’affichage était déjà à la fin. Gardez dans le modèle les modifications durables, car le recyclage natif peut jeter l’état local d’une cellule. Voir les [scénarios de modification](../../scripts/layout/README.md#edit-rows-in-place).

| Cible | Adaptateur | Lancer l’exemple ou le contrôle |
| --- | --- | --- |
| macOS | NSCollectionView dans un NSScrollView | `cargo run --locked -p counter-native --example appkit_history` |
| iOS et iPadOS | UICollectionView | Lancez l’app Xcode fournie avec `-history`. La sonde de simulateur `uikit_input` utilise aussi l’historique. |
| Android | RecyclerView d’AndroidX avec LinearLayoutManager | Démarrez CounterActivity avec `--es screen history`, ou lancez `python3 examples/counter/hosts/android/check.py emulator-5554 --history` sur un APK debug. |
| Windows | ItemsRepeater de WinUI dans un ScrollViewer | Lancez l’exemple WinUI avec `--history --check` sur un bureau interactif. |
| Web | Conteneur défilant du navigateur avec une fenêtre DOM recyclée | Ouvrez [l’écran d’historique](http://127.0.0.1:4173/#history). Les tests web vérifient la composition de texte et les destructions répétées. |

Les builds Apple compilent l’adaptateur de collection Swift avec Cargo. L’exemple Android contient l’adaptateur Kotlin du kit et RecyclerView dans les deux variantes. Windows installe la fabrique C# sur le dispatcher avant de monter l’écran créé par Rust. Ces listes passent par les vues natives. Les hôtes alternatifs à commandes empaquetées ne transportent pas les closures de ligne Rust.

Lancez `cargo test --locked -p rnkit-list` pour les contrats communs et `cargo run --locked --release -p rnkit-list --example measure` pour les opérations de données en Rust. Sous macOS, `RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` compare les écritures de texte synchrones par le handle avec des appels AppKit directs. Les deux mesures excluent le dessin différé. L’action Grow simule un changement de hauteur tardif. Pour les contrôles de téléchargement et de décodage, voir [Images du réseau](images.md#network-images). La durée des images sur un appareil reste à mesurer séparément.

## Lignes interactives

L’[exemple des cartes](../../examples/counter/src/lib.rs) construit un composant réutilisable avec deux textes et un bouton. Une ligne peut aussi renvoyer directement une pile.

%%code 4%%

- La plateforme gère le placement, le défilement et le recyclage. L’hôte monte un arbre de composants indépendant pour chaque cellule demandée. Une plateforme peut garder dans son cache des cellules hors de la zone visible.
- Le `state` local et `updater()` expirent quand la ligne est détachée. Gardez une sélection durable dans l’écran, avec la clé stable de l’élément. Une entrée `model_by` reste dans la racine pendant toute la vie de celle-ci : réfléchissez-y pour de grands fils. Pour des valeurs partagées qui peuvent disparaître avec leur dernier utilisateur, prenez `scoped_model_by`.
- Pour des champs qui changent souvent, utilisez des propriétés réactives : elles mettent à jour les contrôles existants. `handle.replace(key, value)` reconstruit le contenu de l’élément s’il est affiché. Insérer des enregistrements peut aussi amener le système à redemander des lignes visibles. La hauteur de ligne est explicite. Appelez `set_height` quand la taille mesurée du contenu change.
- Pour lancer l’exemple, utilisez `RNKIT_CARDS=1 cargo run --locked -p counter-native --example appkit_history`, l’argument iOS `-cards`, `--es screen cards` sous Android, `--cards --check` avec WinUI, ou [l’exemple web](http://127.0.0.1:4173/#cards). La sonde debug Android accepte `--cards`.
- Lancez `cargo test --locked -p rust-native-kit --test rows` pour vérifier la durée de vie, l’état et la destruction. Sous macOS, `RNKIT_CARDS=1 RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` mesure une écriture de texte directe, une mise à jour d’état et le remplacement d’une ligne entière. Ce sont des coûts synchrones du thread d’interface. La mise en page et l’affichage ont lieu entre les lots.

## Une conversation avec images, pagination et navigation

[Inbox](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) réunit dans un seul écran Rust la conversation principale, un onglet d’archives et le détail typé d’un message. Il commence avec 100 000 lignes et un brouillon. Une requête différée ajoute 100 messages au début et change la source de la première miniature. L’éditeur doit alors garder son objet natif, son curseur et son texte en cours de composition. Au retour du détail ou après un changement d’onglet, le brouillon et la position visible doivent être les mêmes. Un envoi ajoute un message et suit la fin.

Pour les images de test locales, lancez `python3 examples/counter/photos.py` sur la machine qui héberge l’app. L’exemple garde les messages en mémoire et n’utilise aucun service de chat externe.

| Plateforme | Comment lancer l’exemple ou son contrôle |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_inbox` ou `sh examples/counter/hosts/macos/bundle.sh run --inbox` |
| iOS et iPadOS | Utilisez l’argument de lancement `-inbox`. Lancez `testInbox` pour de vraies actions d’interface. La sonde de simulateur séparée `uikit_input` teste directement la plage marquée. |
| Android | Utilisez l’APK debug, `adb -s emulator-5554 reverse tcp:18637 tcp:18637`, puis `python3 examples/counter/hosts/android/check.py emulator-5554 --inbox`. |
| Windows | Lancez `Counter.exe --inbox --rust --check` dans une session de bureau ouverte. |
| Web | Ouvrez `/#inbox` sur le serveur d’exemple. Le test Chromium utilise ses propres réponses d’image et libère l’ancienne photo une fois la nouvelle affichée. |

Le [projet de conversation autonome](../../scripts/inbox/README.md) fournit un hôte généré, le scénario multiplateforme et l’APK Android optimisé.

Le contrôle Android lance deux activités. L’activité ordinaire reçoit les entrées du système. La sonde de débogage pilote une vraie connexion d’éditeur avec une seule source de test, pour que le clavier du système ne valide pas la même plage en parallèle. Le contrôle Windows couvre le focus et la sélection. Il ne simule pas d’IME Windows.
