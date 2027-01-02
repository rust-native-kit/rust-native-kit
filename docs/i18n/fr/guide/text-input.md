<!-- english: 8a1a2fbd1341 -->
# Saisie de texte

Champs d’une ligne, touche Retour, focus et sélection.

L’[exemple des champs](../../examples/counter/src/lib.rs) monte deux champs de texte natifs. Le premier transmet automatiquement les modifications à Rust. Le second laisse l’app accepter ou refuser une nouvelle valeur.

%%code 1%%

Avec `.value` et `.on_change` ensemble, c’est le gestionnaire qui écrit la valeur acceptée. S’il laisse l’état inchangé, la valeur précédente revient. Sans `.value`, le champ garde son propre texte. La plateforme gère le focus, la sélection et le texte marqué. Pendant une composition, le runtime reporte les écritures dans le champ en cours d’édition, et il ne renvoie pas au contrôle le texte déjà accepté.

Lancez `cargo test --locked -p rust-native-kit --test input` pour le contrat du runtime, et `cargo run --locked -p counter-native --example appkit_input` dans une session graphique macOS pour le contrôle AppKit. Dans Xcode, utilisez l’argument de lancement `-fields` ou lancez `CounterUITests/testFields`. Sous Android, démarrez `dev.rnkit.CounterActivity` avec `--es screen fields --es mode rust`. L’APK debug accepte les trois sondes de saisie de `check.py --fields`, avec le numéro de série de l’émulateur avant l’option. Sous Windows, utilisez `--fields` avec l’un ou l’autre hôte. Pour le web, construisez l’exemple puis ouvrez [le formulaire](http://127.0.0.1:4173/#fields).

Les contrôles de géométrie utilisent les polices par défaut. Ils mesurent les deux cadres logiques de 220 × 48 et la distance entre leurs bords supérieurs : 94 unités logiques, avec une tolérance de deux unités pour les arrondis et les hauteurs de ligne natives. La typographie et les décorations varient selon le système.

## La touche Retour dans un éditeur d’une ligne

%%code 2%%

`on_submit` reçoit le texte validé sous forme de `&str` emprunté quand l’éditeur natif d’une ligne déclenche son action Retour. Il fonctionne aussi sans état lié. Tant que l’éditeur contient une saisie marquée, confirmer un candidat n’envoie rien par le runtime. Un champ lié utilise la valeur acceptée par son gestionnaire de changement. Ni `set` ni un déplacement du focus ne déclenchent d’envoi. C’est le callback qui décide d’effacer ou non le brouillon. Un `text_area` garde le comportement natif du retour à la ligne. La [conversation](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) montre un bouton d’envoi et une action au clavier qui partagent la même validation.

## Mots de passe

`text_field().secret()` cache la saisie et indique à la plateforme qu’il s’agit d’un mot de passe. La valeur, `on_change`, `on_submit` et le handle fonctionnent comme dans tout autre champ.

%%code 3%%

Utilisez-le pour une seule ligne. Enregistrez la valeur avec `device::secrets` ou dans un [service natif](api-functions.md#open-a-native-service-once), pas dans `device::storage`.

## Focus et sélection

[L’écran du focus](../../examples/counter/src/focus.rs) passe d’un champ d’une ligne à une note. Copiez le handle d’un champ avant de placer sa déclaration dans un conteneur.

%%code 4%%

`text_area()` fournit le même handle. `select_all()` demande le focus et sélectionne la valeur validée, sans toucher à une composition IME en cours. `blur()` ne libère ce champ que s’il a le focus. L’affichage du clavier suit les règles de l’hôte. Pour un focus initial, demandez-le dans `on_appear`. Un handle ne garde pas son contrôle en vie. Les appels faits avant le montage ou après le retrait sont ignorés. `is_attached()` inclut les pages conservées, mais le runtime ignore les commandes destinées à une page cachée au moment de l’envoi.

Toucher ou cliquer le fond d’une fenêtre ou d’une feuille RNKit libère l’éditeur qui a le focus, sans gestionnaire dans l’écran. Un appui dans l’éditeur garde le focus. Un appui sur un autre éditeur le transfère, et un bouton peut réagir dès le premier appui. Sur mobile, glisser pour défiler ne compte pas comme un appui. Sur le web, le navigateur gère les changements de focus.

`selection(answer)` dit quelle partie du texte est sélectionnée, et `select(range)` la définit. Les deux comptent en octets du texte validé, comme une plage de `String`. Une plage vide est la position du curseur, et `None` signifie que personne n’est encore entré dans le champ. Le champ valide d’abord une composition et signale ce qui a été tapé : la plage correspond donc toujours à la valeur de votre état.

%%code 5%%

Dans un lot, les changements de contenu passent en premier. Les actions sur les champs s’exécutent ensuite dans l’ordre des appels, même si plusieurs visent le même champ. Reconnecter un hôte rétablit le contenu sans rejouer ces actions. Pour un contrôle personnalisé, utilisez `rust_native::command_handle::<ActionType>()`, attachez le récepteur aux attributs du contrôle et implémentez l’action dans le moteur de rendu natif. Le transport en octets accepte les commandes de champ intégrées. Des données Rust personnalisées exigent un hôte géré par Rust. Lancez `cargo test --locked -p rust-native-kit --test commands` pour vérifier la durée de vie et la livraison.

Si valider une feuille ouvre une page avec un éditeur, demandez le focus dans le `on_appear` du nouvel éditeur. Appeler d’abord `blur()` peut déclencher la fermeture du clavier. Sous iOS, RNKit peut transférer le focus avant de libérer une feuille, si les deux changements arrivent dans la même mise à jour et qu’UIKit accepte le nouveau premier répondant. Une réponse réseau plus tardive, un autre type de clavier ou une fermeture interactive peuvent encore produire une transition séparée du clavier. Contrôlez les [images intermédiaires](../transition-testing.md) autant que le focus final.

## Le clavier sur un téléphone

Par défaut, la racine se réduit à la zone au-dessus du clavier, à partir d’iOS 17 et dans l’activité Android. Un bouton placé en bas remonte alors. Un `.safe_bottom()` explicite ou une marge intérieure en bas peut encore laisser un espace entre le bouton et le clavier. Un long formulaire peut utiliser une `scroll_view`.

Pour que la racine garde toute sa hauteur pendant la saisie, utilisez `.keyboard_overlay` sur le `stack!` le plus externe. Le clavier peut alors couvrir le bouton du bas : prévoyez dans l’éditeur un moyen de valider ou de fermer le clavier.

%%code 6%%

La closure peut lire un état réactif pour choisir une règle par page. Ce réglage ne change rien au clavier dans une feuille présentée. Les versions d’iOS plus anciennes utilisent déjà toute la hauteur. Les hôtes de bureau et web l’ignorent.
