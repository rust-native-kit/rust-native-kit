<!-- english: 579bc3a85992 -->
# Lancer et modifier une app

Choisissez un appareil, laissez l’app tourner pendant que vous travaillez et découvrez ce qu’un enregistrement peut changer sur place.

%%code 1%%

Toutes les commandes fonctionnent depuis n’importe quel dossier de l’app.

`dev --locked` peut [recharger les écrans](hot-reload.md) dans le processus natif. La commande télécharge les dépendances d’écran manquantes aux versions verrouillées de l’application. Pour travailler hors ligne, lancez `cargo fetch --locked` tant que vous êtes connecté. Pour un service HTTP local, `rust_native::dev::local_server(8080)` renvoie `http://10.0.2.2:8080` sur l’émulateur Android standard et `http://127.0.0.1:8080` sur les autres hôtes. Un vrai téléphone a besoin d’une adresse de serveur qu’il peut joindre.

## Les touches pendant `rnkit dev`

Enregistrer un fichier recharge l’app. Ces touches font le reste.

| Touche | Ce qu’elle fait |
| --- | --- |
| `r` | Recompile les sources et recharge l’app en gardant son état |
| `R` | Reconstruit l’app native et la démarre avec un état neuf |
| `d` | Ouvre [DevTools](../devtools.md) pour cette app |
| `h` | Affiche les touches |
| `q` | Arrête la session |

Si le nouveau code panique au démarrage, l’app garde le dernier écran valide. Corrigez le code et enregistrez de nouveau.

## Afficher des messages depuis l’app

`println!`, `eprintln!`, `dbg!` et les messages de panique s’affichent dans ce même terminal sur toutes les plateformes, précédés de `app |`. Sur le web, `console.log` et les erreurs du navigateur y apparaissent aussi.

%%code 2%%

Sur un vrai iPhone, cette sortie passe par la connexion que `rnkit dev` ouvre en USB ou en Wi-Fi. Un build release n’y affiche rien.

## Choisir un appareil

`rnkit devices` liste les téléphones, simulateurs et émulateurs prêts à l’emploi. Un émulateur qui tourne sans fenêtre est signalé. Une seule session peut utiliser un appareil à la fois : une nouvelle session le prend, et l’ancienne s’arrête d’elle-même.

Dans un terminal interactif, `rnkit dev ios` et `rnkit run ios` listent les iPhone et iPad jumelés ainsi que les simulateurs disponibles. Tapez un modèle, une version de système ou le début d’un identifiant pour filtrer, puis Entrée pour choisir. Un vrai appareil doit être jumelé dans Xcode, être en mode développeur et disposer d’un certificat Apple Development. `rnkit doctor ios` vérifie ces trois points. Si aucun profil de signature ne couvre l’app, la CLI propose d’en créer un par Xcode, ce qui enregistre l’app et l’appareil dans votre compte Apple. Si vous avez plusieurs équipes, définissez `team` sous [`[package.metadata.rnkit.ios]`](settings.md). La CLI signe une copie temporaire. Le service d’appareils iOS accepte les appareils en USB et ceux jumelés sans fil dans Xcode.

Sous Android, choisissez un appareil adb autorisé, un émulateur lancé ou un AVD installé. La CLI démarre l’AVD choisi s’il est arrêté. Un appareil sans fil doit déjà être jumelé et visible pour adb. `rnkit devices ios` et `rnkit devices android` affichent les identifiants à utiliser. Passez `--device ID` pour un fonctionnement sans intervention. Une session en cours reste attachée à l’appareil choisi. Les tests d’interface utilisent les simulateurs démarrés et les appareils adb autorisés.

`rnkit test` exécute les tests Cargo du workspace de l’app. Avec une cible explicite, il construit aussi l’hôte après les tests. Donnez le nom d’un [scénario d’interface](../testing.md) pour lancer l’app construite et vérifier son comportement. Le scénario `open_details` d’une nouvelle app ouvre l’écran de détail puis revient, en passant par l’accessibilité de l’hôte ou par le pilote du navigateur.

Pour un [test de régression visuelle](../testing.md#compare-rendered-pixels), ajoutez `app.element("note.title").expect_snapshot("title")` après une assertion stable et choisissez un profil avec `--snapshots`. La première exécution enregistre des images à relire et signale les références manquantes. Les suivantes comparent les pixels aux images validées. L’[exemple de mise en page](../../scripts/layout/README.md) contient des contrôles de distance et des comparaisons recadrées.

`rnkit dev` surveille les sources de l’app, les ressources, le manifeste, le lockfile et l’hôte choisi. Ajoutez `--watch PATH` pour une dépendance locale. Pour essayer une mise à jour sur place, avancez deux fois dans le lecteur, puis modifiez seulement le titre dans `button("Next page")` dans `src/screens/reader.rs`. Ne touchez pas aux assertions de test pendant l’expérience. Le bouton doit garder son identité et le lecteur rester à la page 3.

- Peuvent changer sur place, dans `#[screen]` et `#[component]` : les textes littéraux donnés directement à `text`, `button` et `.label(...)`, les couleurs RGB, le rayon, l’élévation, la taille de police d’un texte, ainsi que l’espacement et la marge intérieure uniformes d’une ligne ou d’une colonne. Cela vaut pour les constructeurs directs et les macros de conteneur intégrées. Une closure ou une constante utilisée comme valeur reste sous le contrôle de Rust.
- `Patched` envoie des changements de propriétés typés au code invité déjà monté. `Updated` remplace ce code après recompilation d’une action, d’une fonction auxiliaire ou d’une structure de vues. Dans les deux cas, l’hôte continue de tourner. Un changement de l’hôte natif, d’une dépendance ou d’une ressource peut déclencher une reconstruction complète. Après une erreur de compilation, corrigez et enregistrez de nouveau pour reprendre.
- Chaque changement de propriété porte un identifiant de build, des coordonnées dans les sources, les valeurs d’origine, des remplacements typés et un numéro croissant. Un nouvel onglet de navigateur reçoit le code invité actuel et son dernier instantané. Le temps affiché par la CLI pour le natif comprend la compilation et l’accusé de réception de l’hôte. Pour le web, la publication se termine avant que le navigateur applique le changement. Aucun des deux temps ne va jusqu’à l’affichage d’une image à l’écran.
- Pour de petites valeurs non sensibles, utilisez `let page = rust_native::dev::state("reader.page", 1, || 1_u32);`. L’ancienne app lit la valeur une fois le nouveau build réussi. La nouvelle la restaure une seule fois, si la clé, le type Rust et la version concordent. Donnez à chaque instance montée une clé stable et unique, et augmentez la version quand la signification change. La valeur doit survivre à un aller-retour par `Display` et `FromStr`. Une entrée en double, absente, illisible ou incompatible repart de la valeur initiale. Une clé est limitée à 160 octets, une valeur à 8 Kio et le transfert complet encodé à 64 Kio. N’y mettez jamais d’identifiants ni de données personnelles. Les hôtes natifs passent par des fichiers temporaires ou le cache de l’app, et chaque onglet web par son propre stockage de session.
- Un enregistrement revérifie les fichiers Rust modifiés et les modifications restées en suspens. L’hôte natif confirme un correctif en indiquant le nombre d’emplacements montés qui ont changé, retours en arrière compris. Cette confirmation précède la composition par le système.
- Seule la commande de développement active la fonctionnalité `live`. Les points d’entrée release n’en contiennent rien. `rnkit run` et `rnkit build` utilisent l’hôte normal, sans surveillance. Les sources natives restent la propriété de l’application.

Pour tester en local le lecteur web généré, installez Playwright comme dans le [workflow du navigateur](../../.github/workflows/ci.yml), puis lancez `NODE_PATH="$PWD/target/browser-tests/node_modules" RNKIT_CHECK_BROWSER=1 sh tools/rnkit/check-build.sh web` à la racine du kit.

## Voir les changements de structure

Installez la cible Rust `wasm32-unknown-unknown`. Lancez `rnkit dev ios`, `rnkit dev android`, `rnkit dev macos`, `rnkit dev windows` ou `rnkit dev web`. Après `VM ready`, essayez de modifier un callback, d’ajouter un bouton ou de réorganiser la mise en page. La CLI signale le retour au natif quand l’app a besoin d’un autre hôte. Pour choisir un téléphone, suivez [le guide des appareils](../sdk.md#choose-a-development-device).

Quand le nouveau code invité est compatible, l’app peut garder l’onglet choisi, la route de détail, les arguments d’écran pris en charge et les positions de défilement identifiées sans ambiguïté. Le focus natif, les objets quelconques, les routes à résultat typé et les vues défilantes ambiguës peuvent être réinitialisés. Testez la reprise d’état voulue sur la plateforme visée.

Le pont gère le contenu stylé, les boutons avec contenu, les images empaquetées, les dimensions de la fenêtre, l’édition de texte, les niveaux, le défilement, la navigation et une partie des opérations de liste. Voir [l’identité de l’état, les exigences de build et les limites](../../vm/README.md#local-macos-preview).

## Regarder à l’intérieur de l’app

Appuyez sur `d` pour ouvrir [DevTools](../devtools.md). Cliquez sur une vue de l’écran en direct pour voir sa taille, ses couleurs, son état et sa ligne de code.

Dans un shell, `rnkit look` liste ce que l’app affiche et `rnkit press "Save"` appuie sur un bouton. Un [assistant IA](ai.md) utilise les mêmes outils.
