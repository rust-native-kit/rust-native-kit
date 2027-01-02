<!-- english: a7b9bcb4b7f3 -->
# Tester une app générée

Choisissez le contrôle qui répond à votre question. Pour des changements interactifs, les [contrôles des transitions entre écrans](transition-testing.md) éprouvent le clavier, les entrées rapides, l’annulation, le redimensionnement et la restauration pendant le changement.

| Commande | Ce qu’un succès garantit |
| --- | --- |
| `rnkit test --locked` | Les tests Cargo du workspace de l’app, y compris les tests sans interface |
| `rnkit test --target web --locked` | Les tests Cargo et un build de l’hôte |
| `rnkit test open_details --target web --locked` | Un scénario d’interface nommé, observé sur le site en cours d’exécution |

Dans un nouveau projet, lancez `cargo generate-lockfile` avant la première commande verrouillée. Dans la CI, exécutez à la fois les tests du workspace et les scénarios utiles : un scénario nommé n’exécute pas les autres tests. `--filter` choisit des tests Rust ordinaires.

## Écrire un scénario

Le projet de départ contient [open_details](../tools/rnkit-build/templates/app/tests/ui.rs). Ce scénario vérifie le bouton de Home, ouvre Details, vérifie le bouton de retour, revient et vérifie de nouveau Home. Un sélecteur comme `app.button("Go back")` n’enregistre rien à lui seul. Appelez `.expect_enabled()` pour vérifier que le bouton est prêt.

Mettez vos autres scénarios dans `tests/ui.rs`. Le projet de départ importe `App` et contient `rnkit-test` comme dépendance de développement. Cet exemple utilise le [compteur de pages](../tools/rnkit-build/templates/tests/ui.rs) de l’exemple Reader.

%%code 1%%

La macro enregistre une suite d’étapes dans un test Cargo ignoré. La CLI le choisit par son nom exact, construit l’hôte et remet les étapes enregistrées à un pilote séparé. Décrivez la suite avec des boucles et des fonctions Rust ordinaires. Les assertions et les appuis ont lieu pendant la lecture : une pause pendant l’enregistrement ne ralentit que l’enregistrement. Pour patienter jusqu’au résultat d’une action, utilisez une attente (expectation). Un scénario compte de 1 à 1024 étapes, dont au moins une attente.

Chaque étape cherche de nouveau l’élément. Dans `expect_text`, utilisez un texte simple, affiché et unique. Pour `button`, utilisez le nom accessible du bouton. Si deux boutons portent le même nom, donnez-leur dans l’app un identifiant stable avec `.test_id("reader.next")` et faites correspondre **les deux** valeurs dans le test.

%%code 2%%

Un bouton trouvé doit être actif avant un appui. Le pilote s’arrête sur une correspondance ambiguë ou un appui incertain. Il ne choisit jamais le premier résultat et ne répète jamais un appui qui a pu être livré. Ne mettez pas de données privées dans les sélecteurs. Pour d’autres assertions de mise en page, voir les [contrôles de Reader](../scripts/reader/README.md).

## Éprouver les entrées physiques sur mobile

%%code 3%%

Lancez un scénario nommé avec `rnkit test login_rotation --target ios --json` ou `--target android`. Sur l’appareil de test, activez un clavier logiciel ancré. Fermez avant l’exécution les invites de premier lancement, comme le tutoriel d’écriture manuscrite de Gboard : un clavier flottant ou un tutoriel peut couvrir les contrôles testés. Sur mobile, `.tap()` vise le centre du bouton avec une suite de touchers. Vérifiez l’état obtenu, car une injection réussie ne dit pas quelle vue a reçu le toucher. Sous Android, `.press()` utilise une action d’accessibilité. La commande d’inspection `rnkit press` envoie un événement. Le rapport JSON indique la méthode d’activation de chaque appui prévu. Les pilotes mobiles rétablissent l’orientation d’origine quand un test se termine normalement. Pendant la transition d’un tiroir Android, les actions de bouton attendent que la destination soit accessible. Le contenu derrière un tiroir ouvert reste caché aux recherches de boutons, tandis que le bouton de fermeture reste disponible.

Si `rnkit press` ou `rnkit type` signale que l’entrée est confirmée mais que le nouvel écran n’a pas pu être lu, vérifiez le résultat avec `rnkit look` : l’app a déjà reçu l’entrée. Si la commande a dépassé son délai avant la confirmation, regardez l’écran avant de décider de recommencer.

## Vérifier les tailles et les espacements

Nommez un élément visible avec `.test_id("note.title")`. Cherchez de nouveau le même identifiant après une interaction, même si l’élément d’origine a été remplacé.

%%code 4%%

Chaque dimension est une assertion. Un écart horizontal est le bord gauche de la cible moins le bord droit de l’autre élément. Un écart vertical est le haut de la cible moins le bas de l’autre. Les deux utilisent des directions physiques, quel que soit le sens d’écriture. Donnez aux deux éléments des identifiants distincts. Un identifiant doit correspondre exactement une fois.

Ces contrôles utilisent les limites que peut observer un client d’accessibilité natif ou un navigateur. Apple donne des points, Android convertit les pixels d’écran en dp, Windows convertit les rectangles d’UI Automation en pixels effectifs selon le DPI de la fenêtre, et le navigateur lit des pixels CSS. Le découpage, les transformations et les marges d’accessibilité du système peuvent influencer le résultat. Une vue décorative peut manquer dans l’arbre d’accessibilité : choisissez un contrôle visible pour le test.

La tolérance par défaut est d’une unité logique par mesure. `title.within(0).expect_width(96)` demande une largeur exacte pour cette assertion. L’[exemple de mise en page](../scripts/layout/README.md) utilise `app.target()` pour fixer une marge explicite pour le cadre d’accessibilité d’AppKit. L’exécutable de test tourne sur la machine de build : son propre `cfg(target_os)` peut différer de celui de l’app.

Le rapport JSON liste chaque étape mesurée sous `ui.measurements`, avec la distance attendue, la distance réelle et la tolérance. Un écart persistant renvoie `LAYOUT` avec la dernière valeur. Un élément absent renvoie `MISSING`. Le lanceur vérifie lui-même les mesures avant d’accepter un succès.

## Comparer les mesures entre hôtes

Gardez le JSON d’un scénario nommé sur chaque hôte. La comparaison se fait en local, sans manifeste, sans appareil et sans nouveau build. Vous pouvez comparer deux appareils d’une même plateforme ou fixer une limite pour tout l’ensemble.

%%code 5%%

Pour contrôler une version à publier, réunissez des rapports de la **même révision**, avec au moins un par cible. Quand vous les transférez depuis les autres machines de build, donnez aux fichiers des noms cohérents.

%%code 6%%

* Chaque entrée doit être un rapport de schéma 1 réussi, avec des mesures. Doivent concorder : le nom du scénario, le nombre d’étapes, le réglage release, les numéros des étapes mesurées, les sortes de mesures et les valeurs attendues. L’outil compare chaque résultat à sa tolérance d’origine. Les tolérances natives peuvent différer. Le rapport n’indique ni la révision des sources ni les sélecteurs du test.
* Pour chaque étape, la dispersion est la plus grande valeur observée moins la plus petite, en unités logiques. `--max-spread` est une limite supplémentaire, incluse. Par exemple, 6 et 10 satisfont tous deux une attente de 8 ± 2, mais leur dispersion est de 4. Une limite de 2 refuse cette paire. Sans limite, la commande donne un résumé.
* `--require-all` exige iOS, Android, macOS, Windows et le web. Plusieurs rapports pour une même cible sont acceptés. L’ordre des entrées détermine l’ordre des valeurs dans chaque tableau `actual`. La comparaison omet les chemins, les identifiants d’appareils et les textes. Elle accepte de 2 à 64 fichiers de 4 Mio au plus.
* Une dispersion au-dessus de la limite se termine par un échec avec le code `LAYOUT_SPREAD`. Des entrées incomplètes ou incompatibles donnent `LAYOUT_REPORT`. La commande n’envoie jamais de rapport à un serveur.

Ces valeurs décrivent des cadres d’accessibilité ou des limites du DOM. Un contrôle du système peut dessiner à l’intérieur de ces limites. Examinez séparément des captures d’écran pour le découpage, la couleur et la forme des glyphes.

Lancez par exemple le contrôle d’alignement macOS depuis une copie des sources.

%%code 7%%

Il utilise les mêmes projets de page et de retraits que les tests d’interface. Il lit le rectangle d’alignement natif avec `alignmentRectForFrame:` et affiche le cadre de la vue et le cadre d’accessibilité. Lors d’une exécution, un texte de 284 × 40 avait un rectangle d’alignement de 284 × 40, un cadre de vue de 288 × 40 et un cadre d’accessibilité de 286 × 42. Des textes voisins séparés par un écart de mise en page nul affichaient un écart d’accessibilité de −2. Android arrondit aussi les positions logiques aux pixels matériels. Sur les projets de page et de retraits, les plus grandes dispersions entre hôtes étaient de 2,38 et de 2,19. Les deux dépassent encore une limite de 2. Avant de changer une tolérance, examinez le contrôle concerné et chaque mesure.

La sonde d’alignement suit les mêmes boutons dans le même ordre, y compris le retour à la pleine largeur pendant que le deuxième onglet est choisi. Elle ignore les pages cachées en cherchant les textes et donne chaque écart d’accessibilité à côté de l’écart d’alignement. Dans une vérification croisée séparée des 71 distances et dimensions, ses valeurs d’accessibilité correspondaient à celles du pilote AppKit. Pour ce diagnostic, les rectangles d’alignement d’AppKit, combinés aux valeurs des autres pilotes, donnaient une dispersion maximale de 0,381 unité logique. Les rapports d’accessibilité d’origine gardent leurs résultats.

## Faire défiler une zone identifiée

Donnez au conteneur défilant un identifiant stable avec `.test_id("page")`. Demandez un seul mouvement, puis observez un changement dans l’application. La direction décrit le contenu que vous voulez découvrir : sous iOS, défiler vers le bas correspond à un geste du doigt vers le haut.

%%code 8%%

Pour une zone horizontale, utilisez `scroll_right()` et `scroll_left()`. Le pilote cherche de nouveau l’identifiant à chaque action. UIKit utilise un balayage, Android l’action d’accessibilité directionnelle, Windows le modèle de défilement d’UI Automation, AppKit les boutons de page de son ascenseur, et un navigateur défile de la largeur ou de la hauteur visible. Un contrôle sans interface de défilement prise en charge peut renvoyer `UNSUPPORTED`. Sous macOS, gardez l’ascenseur natif actif.

La distance et l’inertie dépendent de l’hôte. Une demande réussie peut laisser la zone à un bord. Vérifiez un résultat visible, comme un indicateur mis à jour par `.on_scroll(...)` ou la distance entre deux éléments. Un scénario fait uniquement de demandes de défilement n’est pas valide. Voir le [projet de défilement](../scripts/layout/README.md#scroll-on-both-axes).

## Modifier une note

Désignez un champ ou une zone de texte par l’identifiant donné avec `.test_id("note.title")`. Il est indépendant de la valeur actuelle et du texte indicatif.

%%code 9%%

`fill` donne le focus au contrôle et remplace son contenu. `clear()` est un raccourci pour `fill("")`. Observez la valeur obtenue dans le champ ou un autre changement de l’interface, surtout si l’app peut refuser des modifications. `expect_focused()` observe le focus du clavier sans le demander. Utilisez `expect_unfocused()` après un transfert de focus ou un appui sur le fond : l’éditeur doit toujours exister et ne pas avoir le focus du clavier. Aucune des deux assertions ne vérifie si le clavier logiciel est visible. Chaque étape cherche de nouveau l’éditeur. Une saisie accepte jusqu’à 4 096 octets UTF-8. Dans une zone de texte, utilisez `\n` pour les retours à la ligne. Les autres caractères de contrôle sont refusés à l’enregistrement.

Utilisez `field.submit()` pour envoyer une fois l’action Retour native à un champ qui a le focus, puis ajoutez une attente sur l’état de l’application. Dans l’exemple ci-dessus, ajoutez un gestionnaire d’envoi au champ du titre avant d’enregistrer le test.

%%code 10%%

Les tests web appuient sur Entrée dans le champ choisi. AppKit ne vise que le processus lancé. Windows vise l’enfant natif focalisé de la nouvelle fenêtre et vérifie son processus et son thread. XCTest tape un retour dans le contrôle qui a le focus. Android utilise l’action IME d’accessibilité à partir de l’API 30. Une action indisponible donne `UNSUPPORTED`. Gardez dans votre plan de test sur appareil les claviers physiques et le choix de candidats IME.

Le [projet de note](../scripts/fields/README.md) vérifie les deux sortes d’éditeurs et l’état Rust lié. Les pilotes utilisent le remplacement de texte par l’accessibilité d’AppKit, la sélection complète suivie d’une saisie dans XCTest, les actions d’accessibilité d’Android, le modèle de valeur d’UI Automation sous Windows, ou Playwright. Ce sont des modifications validées qui sont testées. Éprouvez séparément, sur la plateforme concernée, la composition IME, les claviers physiques et le choix de candidats.

* XCTest peut donner la même valeur pour un champ vide et pour une copie exacte de son texte indicatif. Quand on ne peut pas les distinguer, une assertion directe sur l’une des deux valeurs renvoie `UNSUPPORTED`. Vérifiez plutôt un compteur lié ou un bouton qui en dépend. Le lanceur XCTest externe cherche à l’exécution le prédicat facultatif `hasKeyboardFocus`. Son absence donne elle aussi `UNSUPPORTED`. L’application ne contient aucune requête XCTest.
* Android construit un APK d’instrumentation temporaire, réservé au test, avec la chaîne d’outils Gradle de l’hôte. Pour un scénario sans images, il instrumente son propre paquet et observe l’app par [UiAutomation](https://developer.android.com/reference/android/app/UiAutomation). La CLI utilise un nom de paquet neuf, refuse de remplacer un lanceur existant et tente de le supprimer après chaque test, même si le pilote échoue. Le lanceur contient le scénario sous forme de ressource de test privée. Utilisez des saisies fictives sur des appareils de test. L’APK de l’app ne contient ni le lanceur ni le scénario.

## Exécuter sur un hôte

Utilisez la CLI sur une machine qui peut construire la cible choisie, avec un identifiant d’app et des données réservés aux tests. Une exécution mobile s’installe par-dessus l’app qui porte cet identifiant et peut en garder les données locales. Un test de bureau lance une nouvelle instance. Une exécution web reçoit un contexte neuf et un site de bouclage temporaire. La CLI pilote l’application ordinaire construite, par les interfaces suivantes.

| Cible | Pilote | Préparation supplémentaire |
| --- | --- | --- |
| macOS | API d’accessibilité | Bureau Mac interactif, outils Xcode et autorisation Accessibilité pour le processus qui lance le test |
| Windows | UI Automation | Bureau interactif de l’utilisateur actuel et SDK .NET 8. Un lanceur en session zéro ou non interactif signale `INTERACTIVE_DESKTOP_REQUIRED` avant de lancer l’app. |
| iOS | XCUITest | Xcode, un simulateur d’iPhone ou d’iPad démarré, ou un `--device` explicite |
| Android | UiAutomation dans un APK de test séparé | Émulateur déverrouillé ou appareil autorisé. L’APK doit pouvoir être installé. Utilisez un build debug, votre version signée ou une [copie temporaire de la version](#test-an-android-release-apk). |
| Web | Playwright | Node.js, le paquet `playwright` visible depuis l’app et les binaires du navigateur choisi |

%%code 11%%

Les exécutions de bureau et mobiles demandent un accès sans interruption au bureau ou à l’appareil choisi. Lancez un seul test à la fois par appareil. Chromium est le navigateur par défaut. `--browser webkit` et `--browser firefox` choisissent les moteurs Playwright correspondants. `--release` s’applique au plan de test et au build de l’app. Les commandes de test restent hors de l’app distribuée.

### Retrouver une session d’un lancement à l’autre

Utilisez un compte de test et un serveur isolé. Ouvrez un deuxième scénario avec le même identifiant de paquet, la même adresse de serveur, le même profil, les mêmes fonctionnalités et la même identité de signature. Vérifiez qu’il ouvre le compte et le contenu attendus avant d’interagir avec eux. Essayez aussi un lancement hors ligne. Changer de serveur peut volontairement choisir une autre base de données sur l’appareil.

Sous macOS, une signature ad hoc peut changer entre `rnkit dev` et `rnkit test`. Un hôte qui attend une demande du Keychain peut rester sur son écran de lancement, et la première attente d’interface peut dépasser son délai. Cherchez une demande du système et voyez [la signature de développement](./native/apple.md#development-signing). Pour tester à travers des reconstructions natives, utilisez la même identité de développement pour les deux commandes. Conservez la base de données et sa clé existante.

Sous iOS, un champ de texte peut apparaître dans l’arbre d’accessibilité pendant la transition d’une feuille. Si un formulaire demande le focus en apparaissant, attendez `field.expect_focused()` avant de le remplir, et vérifiez la valeur avant d’envoyer. Vérifiez aussi l’écran obtenu.

## Tester un APK Android release

Pour un scénario nommé, `--android-test-key` fait une copie temporaire de l’APK release. Le lanceur indépendant utilise sa clé debug Android et vérifie la copie avec [apksigner](https://developer.android.com/tools/apksigner) avant l’installation. L’APK préparé et la configuration de signature de votre hôte ne changent pas. Le résultat contient `ui.androidTestKey = true`. Le lanceur et les fichiers temporaires sont supprimés après le test. L’app installée reste sur l’appareil choisi. Utilisez un appareil réservé aux tests avec une identité de signature compatible : une installation en conflit échoue sans supprimer les données de l’app.

%%code 12%%

Quand un sélecteur dépasse son délai dans un lanceur Android indépendant, la CLI vérifie le processus par défaut du paquet avant d’arrêter l’app. Une absence confirmée donne `APP_EXITED`. Un processus en vie ou une vérification non concluante laisse `MISSING` tel quel. Un lanceur personnalisé dont le processus porte un autre nom doit vérifier ce processus séparément.

N’utilisez pas l’option pour un APK déjà signé par votre hôte. Les instantanés d’image exigent toujours un build debug. Le [contrôle de la conversation](../scripts/inbox/README.md) donne un exemple avec une liste virtualisée, des images du réseau, des onglets et de la saisie de texte. L’[app à quatre onglets](../scripts/layout/README.md#switch-between-retained-pages) combine des assertions de mise en page, des actions de défilement natives et des modifications sur 100 000 lignes. Les mêmes étapes s’exécutent dans chaque hôte par la CLI publique.

## Comparer les pixels rendus

Pour vérifier la mise en page entre plateformes, utilisez des distances logiques. Utilisez des captures d’écran quand un défaut peut se cacher dans un contrôle de la bonne taille, comme un texte coupé. Gardez une référence indépendante pour chaque combinaison de système, de moteur de rendu, de taille de fenêtre ou d’appareil, de densité de pixels, de thème, de langue, de réglages de police et de version du pilote.

Dans l’[exemple de mise en page](../scripts/layout/README.md), attendez l’apparition du contenu, puis ne capturez que les contrôles nommés. Une fenêtre entière peut contenir la barre de titre, l’horloge du système, des anneaux de focus ou d’autres éléments changeants.

%%code 13%%

%%code 14%%

1. Commencez avec une app réservée aux tests et des données fictives. Donnez à chaque étape un nom distinct. Une capture demande à la fois une étape `expect_snapshot` et `--snapshots PROFILE`. Un profil sépare les fichiers de référence. Il ne change pas les réglages de l’appareil. Les noms et les profils acceptent de 1 à 64 lettres ASCII minuscules, chiffres, tirets bas et traits d’union. Un scénario peut capturer 16 images.
2. À la première exécution, attendez-vous à un code de sortie non nul et à `NO_BASELINE`. Examinez chaque PNG `actual` de `ui.snapshots` avant de le copier vers le chemin `baseline` indiqué. Pour l’en-tête ci-dessus, ce chemin est `tests/snapshots/web/chromium/profile-wide-light/case-note_details/shot-header.png`. Les chemins sont relatifs au dossier du manifeste de l’app. Commitez les références relues avec le test. La CLI n’écrit jamais dans l’arborescence des références.
3. Relancez la même commande. Une correspondance exacte donne `matched` avec zéro pixel modifié. Un rendu différent renvoie `SNAPSHOT_MISMATCH`. Ouvrez les images `expected`, `actual` et `diff` sous `target/rnkit/test-results/`. Un nouveau dossier conserve les échecs précédents. Ces fichiers peuvent contenir du texte affiché dans l’app : relisez-les en local avant de les partager.

`app.expect_snapshot("expanded")` capture la fenêtre de test ou la zone visible du navigateur. `app.element("note.title").expect_snapshot("title")` exige un identifiant unique. Après chaque interaction, attendez un contenu stable avec une assertion de texte, d’état ou de géométrie. Désactivez les contenus mobiles dans le projet de test. Une capture n’attend pas qu’une animation, une horloge ou une requête réseau quelconque se stabilise.

| Pilote | Étendue de la capture et exigences supplémentaires |
| --- | --- |
| macOS | ScreenCaptureKit, macOS 14 ou plus récent, une seule fenêtre d’app visible et une autorisation de capture d’écran déjà accordée |
| Windows | Windows Graphics Capture sur la fenêtre lancée, Windows 10 build 19041 ou plus récent, .NET 8 et un périphérique graphique compatible |
| iOS | XCTest sur un simulateur, une seule fenêtre d’app au premier plan, sans clavier ni alerte |
| Android | PixelCopy de l’activité qui a le focus, à partir de l’API 28. Utilisez un APK débogable et la même clé de signature debug pour le lanceur temporaire. Les fenêtres sécurisées sont exclues. |
| Web | La zone visible de Playwright ou un élément visible du site temporaire. Le curseur de texte est caché pendant la capture. |

Le lanceur d’images Android instrumente l’app debug pour lire sa propre fenêtre. Les étapes Android ordinaires, sans images, utilisent un paquet de lanceur indépendant. Les builds Android release avec captures renvoient `SNAPSHOTS_REQUIRE_DEBUG`. Les pilotes ne se rabattent pas sur une capture du bureau ou de l’appareil entier.

La comparaison porte sur les pixels RGBA décodés. Les valeurs RGB entièrement transparentes sont ignorées. En cas de changement de taille, tous les pixels hors de l’intersection des cadres sont comptés. Les images doivent être des PNG de 48 Mio au plus, avec des côtés de 1 à 8192 pixels et au plus 16 777 216 pixels en tout. Une capture ou une référence invalide donne `SNAPSHOT_UNAVAILABLE`. Le rose marque les pixels modifiés. Pour des proportions très différentes, seule l’image de différence peut être réduite de moitié. `changedPixels` compte toujours les pixels d’origine.

La comparaison a lieu après la lecture. Un échec du pilote reste le résultat principal, même si une image précédente diffère. Sinon, `ui.observed` donne le nombre d’étapes jouées, `ui.completed` s’arrête avant le premier échec d’image et `ui.snapshots` liste toutes les captures terminées.

## Lire un résultat

`--json` écrit un seul résultat sur stdout. Les journaux de build et du pilote vont sur stderr. Vérifiez le code de sortie, `ok`, `ui.status` et le nombre d’étapes terminées. Un build peut réussir avant l’échec d’un pilote. Après une action échouée, `ui.failedStep.number` compte à partir de un, et `ui.completed` ne compte que les étapes réussies avant elle. `MISSING`, `AMBIGUOUS` et `STATE` distinguent un élément absent, plusieurs correspondances et un contrôle qui n’a jamais atteint l’état demandé. Un appareil, un pilote ou une autorisation indisponible, ou un hôte non pris en charge, ne compte pas comme un succès.

Pour éprouver la recherche par identifiant et l’ambiguïté sur une app jetable depuis les sources du SDK, lancez `RNKIT_CHECK_UI=1 sh tools/rnkit/check-build.sh macos`. Choisissez au besoin une autre plateforme. `RNKIT_DEVICE` et `RNKIT_BROWSER` choisissent l’appareil ou le navigateur de test pour ce script.
