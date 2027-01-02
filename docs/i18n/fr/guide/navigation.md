<!-- english: aec823f59458 -->
# Navigation

Piles, onglets, liens et fenêtres séparées.

## Couvrir la barre d’onglets ou la garder

Sur toutes les plateformes, un écran de détail couvre la barre d’onglets et l’en-tête. Pour garder la barre d’onglets à l’écran, activez le routage dans la structure à onglets (shell), pour toute l’app ou pour un seul détail.

%%code 1%%

Un détail ouvert au-dessus d’un détail couvrant couvre toujours. Un iPad garde sa barre d’onglets, qui se trouve en haut.

## Actions de la barre d’outils

Utilisez `toolbar_button(asset, label)` pour une icône nommée, avec une zone d’action de 44 points par défaut. L’adaptateur iOS crée un bouton système et utilise l’effet de verre quand UIKit le propose. Les autres hôtes utilisent l’image modèle fournie. `back_button` affiche le chevron de retour sous iOS et gère l’action Retour du système Android tant qu’il est monté. Reliez-le à votre navigateur existant.

%%code 2%%

`toolbar_action("Save")` est l’action principale de la barre, en toutes lettres. Sous iOS, c’est un bouton système mis en avant, en verre quand le système en dispose. Les autres hôtes dessinent un bouton plein. `.tint(color)` définit la couleur de sa surface.

%%code 3%%

Utilisez `.ios_symbol("gearshape")` pour préférer un symbole système sous iOS, et `.foreground(color)` pour teinter une icône. `bar_material(active, background)` fournit une couche non interactive pour un en-tête sous lequel le contenu défile. Elle utilise un matériau fin sous iOS et la couleur donnée sur les autres hôtes. La structure de la page, le tiroir et la présentation se choisissent dans l’app.

## Transitions

Sans choix de votre part, chaque plateforme joue sa propre transition.

| Plateforme | À l’ouverture d’un détail |
| --- | --- |
| iOS | Glisse depuis le côté, avec le retour par balayage depuis le bord |
| Android | L’animation que l’appareil joue entre deux activités |
| Windows | Monte légèrement en apparaissant en fondu |
| macOS, web | Affiche la page suivante immédiatement |

Choisissez-en une pour obtenir le même mouvement partout. Au retour, elle se joue à l’envers.

%%code 4%%

`slide`, `slide_up`, `fade`, `zoom`, `none` et `platform` sont prêts à l’emploi. Décrivez dans `enter` d’où part la nouvelle page, et dans `exit` où finit celle du dessous. Les décalages sont des fractions de la page : `offset(0.0, 1.0)` est une hauteur entière plus bas. Sous iOS, le balayage depuis le bord joue la transition choisie à l’envers, sous le doigt.

## Un bouton Retour personnalisé

Utilisez `rust_native::system_back` pour envoyer l’action Retour du système Android au même gestionnaire qu’un bouton visible de la page active. Le bouton garde son propre style et son nom accessible.

%%code 5%%

Si le clavier d’un éditeur est ouvert, testez le premier Retour avec le clavier visible, puis le suivant une fois le clavier fermé. Un seul Retour ne doit jamais fermer deux pages. Voir les [contrôles des transitions entre écrans](../transition-testing).

## Piles, onglets et liens

L’[exemple des chapitres](../../examples/counter/src/chapters.rs) partage un même handle de menu entre des boutons ordinaires. Une barre latérale personnalisée ou une commande au clavier peut aussi choisir un onglet.

%%code 6%%

- Utilisez `pages.fill()` dans une superposition, ou `pages.fill_width().grow(1)` dans une colonne de hauteur bornée. Par défaut, les piles, superpositions et vues défilantes racines remplissent la page. Utilisez `.intrinsic()` pour centrer un conteneur à la taille de son contenu. Un texte ou un bouton seul garde sa taille naturelle. Voir l’[exemple de pages redimensionnables](../../scripts/layout/README.md#fill-the-active-page-after-a-resize).
- Utilisez `navigation_stack(home())` pour une seule pile, ou `tabs().tab(key, screen).initial(key)` pour des piles indépendantes. Déclarez les onglets avant d’appeler `.handle()`. Le handle se copie. `.selected()` et `.is_selected(key)` sont réactifs.
- Les changements de page sont animés par défaut. Mettez `.animated(false)` sur `navigation_stack`, `tabs` ou `tab_scaffold` pour désactiver toutes les transitions. Elles sont aussi ignorées quand le système demande de réduire les animations.
- La structure à onglets d’iOS utilise les contrôleurs de navigation d’UIKit. Une pile intégrée sous iOS utilise une transition Core Animation limitée à sa propre zone. Android utilise des transitions natives de glissement et de fondu dans l’Activity en cours. Le premier montage, la restauration de l’historique et la reconnexion d’un hôte ne rejouent pas de transition. Le réglage de réduction des animations de l’hôte est prioritaire.
- Un onglet se construit à sa première sélection. Un écran caché garde son état, ses contrôles natifs, sa position de défilement et son historique. Il ne peut ni activer de bouton, ni terminer un geste, ni naviguer. Son cycle de vie prend fin quand il est retiré : changer d’onglet n’annule donc pas les tâches en arrière-plan.
- `nav.push(screen)`, `nav.replace(screen)` et `nav.reset(screen)` s’appliquent à l’onglet actuel. Retour à la racine d’un onglet ne choisit jamais l’onglet précédent. Dans une pile imbriquée, il peut revenir au détail qui l’entoure. Renvoyez une requête depuis une action, appelez `.send()` ou attendez un résultat typé. `nav.finish(value)` renvoie une valeur et `nav.back()` annule. Un callback ne peut pas écrire dans un propriétaire détruit.
- `.dismissible(false)` empêche le système de fermer un détail. Une action explicite peut toujours appeler `.back()`. Un callback du système est lié à son détail d’origine et ne peut pas en fermer un autre. `Runtime::system_back()` renvoie false quand c’est au système de traiter Retour.
- UIKit prend en charge un geste interactif depuis le bord sur un détail. AppKit, WinUI et le DOM traitent Échap dans la fenêtre ou le montage. WinUI accepte aussi la touche Précédent et le bouton B d’une manette. Android s’enregistre auprès du dispatcher du système à partir de l’API 33.
- À partir d’Android 14, un geste de retour peut découvrir la page conservée depuis l’un ou l’autre bord. L’aperçu utilise une superposition native quand la page précédente a déjà une taille. Un lien profond peut créer une page non mesurée : dans ce cas, seul le contenu sortant glisse. L’annulation garde le brouillon, le focus et la route. Un appui sur une touche ou une animation désactivée valide directement. Utilisez l’APK debug sur un émulateur avec navigation par gestes et animations activées, et lancez `python3 examples/counter/hosts/android/check.py emulator-5554 --predictive`.
- Une Activity personnalisée qui utilise l’ancien callback de la plateforme peut le transmettre à `android::system_back(env, key)`, puis appeler la classe parente si le résultat est false.
- Lancez l’hôte piloté par Rust avec `--chapters` sous macOS, `-chapters` sous iOS, `--rust --chapters` sous Windows, `--es screen chapters` sous Android ou `#chapters` sur le web. Les points d’accroche de présentation exigent des vues natives gérées par Rust.
- Les onglets web ne touchent ni à l’URL ni à l’historique du navigateur, sauf si le propriétaire appelle `.browser_history(...)` ou la fonction de plus bas niveau `web::bind_history`. La [démo des pages liées](../../examples/counter/src/links.rs) utilise les mêmes piles conservées et les mêmes types d’écran.

### Ouvrir un écran par un lien

Donnez aux racines d’onglets publiques des chemins d’application uniques. Gardez les autres racines privées avec `.tab(...)`. Résolvez chaque détail explicitement, y compris le droit de l’utilisateur à le voir.

%%code 7%%

- Appelez `menu.open_path(path)` depuis une action ou après le montage du groupe. Un résultat true signifie que la demande a été acceptée. Pour observer le chemin validé, utilisez `menu.visit()` dans un effet. Avec un historique externe ou un lien initial, utilisez `menu.restore_path(path)`. Un propriétaire fermé, une transition bloquée ou un chemin inconnu renvoie false.
- Passez un chemin d’application absolu et décodé, de 4 096 octets au plus. Les séparateurs encodés sont refusés. Dans le chemin décodé, les segments vides ou à points, les espaces, les caractères de contrôle, les barres obliques inverses, les signes pour cent, les requêtes et les fragments sont invalides. Les fonctions natives et web utilisent le même décodeur.
- Dans une nouvelle app native, ajoutez `schemes = ["notes"]` sous `[package.metadata.rnkit.app]`. Appelez `menu.bind_url("notes", "open")` en construisant l’écran propriétaire pour accepter `notes://open/diary/42`. Chaque lien est limité à la fenêtre qui le reçoit. Enregistrez le schéma et vérifiez les droits de l’utilisateur dans le résolveur : un schéma seul n’accorde aucun droit.
- Utilisez `on_open_url` pour un traitement personnalisé. `link_path(url, "notes", "open")` vérifie le schéma entier et l’hôte ASCII, refuse les ports et les identifiants, et décode un chemin absolu. L’[exemple d’hôte et ses tests](../../scripts/links/README.md) couvrent le démarrage à froid, les apps déjà ouvertes, les liens en double, les chemins refusés, les onglets conservés et Retour.
- Dans les projets récents, la [scène iOS](https://developer.apple.com/documentation/uikit/uiscene/connectionoptions/urlcontexts), le [delegate AppKit](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/application(_:open:)) et l’[activité Android](https://developer.android.com/guide/components/activities/tasks-and-back-stack) transmettent les adresses entrantes. Android utilise `singleTop` pour que l’activité du dessus puisse recevoir un autre intent. Windows prend en charge l’[activation par protocole](https://learn.microsoft.com/en-us/windows/apps/develop/launch/handle-uri-activation) et une URL passée comme unique argument de l’exécutable. Une instance déjà lancée reçoit l’[activation redirigée](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/applifecycle/applifecycle-single-instance). Une app non empaquetée a toujours besoin d’un installateur pour enregistrer le protocole. Le code d’un hôte existant vous appartient : lors d’une mise à niveau, reprenez les gestionnaires voulus d’un projet neuf.
- Enchaînez `.page(parent_path, parent()).page(path, detail())` pour donner une destination de retour à chaque niveau lors d’une entrée à froid. Les préfixes existants gardent leurs vues et leurs saisies. Rouvrir le chemin visible n’ajoute pas de doublon. Pour la navigation ordinaire, utilisez `nav.push(entry()).path("/diary/42")` avec le même résolveur. Une page sans chemin enregistré ne change pas l’URL.
- Placez `.browser_history(...)` après les déclarations d’onglets et de liens, sur un seul groupe public par document. Cela relie aussi bien la VM de développement web que le site publié. Les plateformes natives gardent leur comportement de retour habituel. Si une app web existante utilise `web::bind_history`, ne gardez que l’une des deux API.
- `BrowserHistory::SingleEntry` garde tout le groupe dans l’entrée actuelle du navigateur. Son bouton Retour peut alors quitter l’app même depuis un détail, tandis que le Retour de l’app suit sa propre pile. `BrowserHistory::Details` enregistre les nouveaux détails avec [pushState](https://developer.mozilla.org/en-US/docs/Web/API/History/pushState). Les changements d’onglet utilisent [replaceState](https://developer.mozilla.org/en-US/docs/Web/API/History/replaceState) : une entrée plus ancienne peut donc encore rouvrir un autre onglet. Une restauration par [popstate](https://developer.mozilla.org/en-US/docs/Web/API/Window/popstate_event) ne crée pas d’entrée.
- `BrowserAddress::Fragment` fonctionne avec un hébergement statique, même dans un sous-dossier. Essayez `/?history=single#/diary/42` dans la démo du compteur. Avec `BrowserAddress::Path`, configurez le serveur pour qu’il renvoie `index.html` sur les routes publiques et les ressources à leur chemin d’origine. Le projet de départ avec routage définit `base_path = "/"` sous `[package.metadata.rnkit.web]` dans Cargo.toml. Ce réglage écrit un seul `<base>` dans le HTML généré, pour que les liens imbriqués chargent le même Wasm et les mêmes images. Pour un déploiement statique sous `/notes/`, utilisez des adresses à fragment avec `base_path = "/notes/"`. Le réglage localise les ressources et ne préfixe pas les noms de routes. L’aperçu local de la CLI accepte les chemins de document sans extension : essayez-y `/diary/42?history=details&address=path`. Un rechargement reconstruit l’écran. Conservez séparément les données non enregistrées.

### Fenêtres indépendantes

Utilisez `open_window(screen)` dans un callback d’entrée. Une fenêtre a ses propres modèles, sa navigation, ses entrées et sa destruction. Pour partager un objet précis, passez-le explicitement à la destination. Ne gardez le handle faible que si l’appelant doit plus tard mettre la fenêtre au premier plan ou la fermer.

%%code 8%%

- La forme courte `.on_press(|| open_window(notes()))` exécute l’action et ignore son résultat. Utilisez `.send()` pour décider quoi faire en cas d’échec. Pour un callback externe, capturez `navigation()` pendant la construction et appelez `nav.open_window(notes()).send()` sur le thread d’interface. Une source détruite, cachée ou en transition reçoit `WindowError::Inactive`. Une cellule recyclée vérifie aussi que l’écran qui la possède est toujours là.
- `WindowHandle::is_open()` suit la notification de fermeture native de l’hôte. `focus()` et `close()` disent si l’hôte a accepté la demande. Un handle fermé ne peut pas servir à une autre fenêtre. La taille est une préférence en unités logiques, que le gestionnaire de fenêtres peut ajuster.
- Pour une [fenêtre de bureau](../start/settings.md#desktop-launch-size), enchaînez `.min_size(w, h)`, `.max_size(w, h)` ou `.resizable(false)`. Chaque fenêtre a ses propres règles. Des dimensions nulles ou incohérentes renvoient `InvalidOptions`. Le navigateur peut demander une taille initiale. Donner des limites de redimensionnement à une popup de navigateur, ou à un hôte Windows qui ne gère que la taille, renvoie `Unsupported`.
- L’application AppKit autonome et les nouveaux projets WinUI prennent en charge les fenêtres indépendantes. La fenêtre initiale peut se fermer la première. Quand vous mettez à niveau un hôte Windows, mettez à jour `Program.cs` et `entry.rs` ensemble. Un hôte personnalisé peut installer une fabrique avec `Runtime::set_window_opener` avant le montage. Elle garde un `WindowLease` jusqu’à la notification de fermeture native.
- L’hôte web utilise [window.open](https://developer.mozilla.org/en-US/docs/Web/API/Window/open) dans l’événement d’entrée. Une popup bloquée renvoie `Denied`. Les fenêtres enfants partagent le module d’origine et disparaissent avec lui. Seul le document principal peut se lier à l’historique du navigateur. Pour une autre session indépendante de l’application, ouvrez un lien public dans un document séparé.
- Les hôtes UIKit à scène unique et Android à activité unique générés renvoient `Unsupported`. L’application décide de la solution de repli. Voir le [projet multifenêtre et les tests par plateforme](../../scripts/multiwindow/README.md).
