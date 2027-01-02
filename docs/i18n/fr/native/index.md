<!-- english: d3473b6d72a6 -->
# API des plateformes

Placez n’importe quelle classe de vue d’une plateforme dans un écran, ou empruntez l’objet qui se trouve derrière un contrôle du kit.

L’[écran de l’interrupteur](../../examples/counter/src/lib.rs) de l’exemple place l’interrupteur de la plateforme à côté d’un texte du kit : `NSSwitch`, `UISwitch`, `android.widget.Switch`, un `ToggleSwitch` WinUI ou un élément `<input>`. [La partie plateforme](../../examples/counter/src/platform.rs) a un module par cible. Voici celui d’Android.

%%code 1%%

- `native(create)` place n’importe quelle classe de vue de la plateforme comme un contrôle intégré. C’est la plateforme qui donne sa taille, et `min_width` et `min_height` s’y ajoutent. La fonction se trouve dans `rust_native::macos`, `ios`, `web`, `android` et `windows`.
- `.with_native(|object: &T| ...)` prête l’objet que le kit a créé pour une vue, une fois ses propriétés déclarées définies et avant l’existence de ses enfants. Le montage panique si l’objet n’est pas un `T`.
- `.bind_native(value, apply)` recommence chaque fois que `value` change. C’est ainsi qu’une vue de la plateforme suit un état.
- `updater()` renvoie le chemin de retour pour un changement qui ne vient pas du kit, par exemple d’un écouteur sur une vue de la plateforme. `update.run(change)` exécute le changement et l’affiche. L’updater appartient à l’écran ou au composant qui l’a demandé. Quand celui-ci a disparu, `run` renvoie `None` sans exécuter le changement.
- `macos::on_action` et `ios::on_event` relient une closure Rust à la cible et à l’action d’un contrôle. `web::listen` fait de même pour un événement du DOM, et `windows::on_event` pour un événement d’un objet WinUI. L’objet de la plateforme possède la closure. Utilisez l’argument de la closure au lieu de capturer l’objet, sinon les deux se gardent mutuellement en vie.
- Sous Android, une rotation remplace l’Activity. `create` et `with_native` s’exécutent de nouveau pour la nouvelle vue, et `bind_native` applique une fois la valeur actuelle.
- Sous Windows, un appel dans WinUI renvoie un `Result`. Les closures de `native`, `with_native` et `bind_native` en renvoient donc un aussi. Une erreur met fin à `windows::open` avec la réponse de Windows.

Voici le module Windows du même écran, où l’événement de l’interrupteur est désigné par sa méthode :

%%code 2%%

Entourez de `#[cfg]` les imports et les appels propres à une plateforme. Les types viennent d’`objc2-app-kit`, `objc2-ui-kit`, `web-sys`, `rnkit-android-sdk` et `rnkit-windows-sdk`. Dans le navigateur, `rnkit-web-sdk`, qu’une app [prend depuis git](./web.md), contient ce que `web-sys` laisse de côté : la case à cocher de l’exemple en tire son `role`. Sous macOS et iOS, `rust_native::macos::sdk` et `rust_native::ios::sdk` contiennent ce que les crates d’objc2 laissent de côté. Rien dans cet exemple ne demande `unsafe` ni un fichier dans un autre langage. Implémenter un protocole de delegate Apple exige toujours la macro `define_class!` d’objc2.


## Rechargement à chaud d’une vue de la plateforme

Les écrans faits avec les contrôles du kit participent déjà au rechargement à chaud. Utilisez une fabrique pour ajouter une nouvelle sorte de vue de la plateforme, comme la carte d’un SDK natif. L’auteur du composant déclare la fabrique une seule fois, hors des modules propres à une cible, et fournit l’implémentation de chaque plateforme prise en charge. N’importe quel écran peut ensuite utiliser le composant. Donnez à chaque instance une clé stable.

L’hôte garde les objets de la plateforme et leurs callbacks. La modification d’une propriété prise en charge met à jour la vue existante. Une modification de structure remplace l’écran. Sous macOS, iOS et Android, l’hôte peut déplacer une vue native inchangée dans le nouvel arbre, même si l’ajout d’un élément frère change sa position. Modifier l’implémentation de la plateforme elle-même demande un build natif.

%%code 3%%

- Mettez les imports de la plateforme dans le module de la cible. Pour les API du navigateur, utilisez `#[cfg(all(target_arch = "wasm32", not(rnkit_vm_guest)))]`. L’hôte web et les écrans de l’interpréteur sont en effet tous deux compilés en WebAssembly.
- Le premier argument est un `NativeProp<T>`. La clé doit être unique pour cette fabrique dans la fenêtre et faire de 1 à 160 octets. Pour plusieurs champs réactifs, utilisez une struct. La valeur doit pouvoir être clonée et prendre en charge serde. Les autres arguments sont transmis une seule fois, à la création du contrôle. Si un écran de remplacement contient une clé en double, l’écran actuel continue. Corrigez la clé et enregistrez de nouveau.
- Appelez `changed.send(value)` sur le thread d’interface. L’appel renvoie false quand l’écran a disparu. Dans un build natif ordinaire, la mise à jour est synchrone. Certains interrupteurs préviennent aussi leurs écouteurs quand une liaison définit la valeur. Les exemples Android et Windows retiennent la valeur affichée, pour qu’une mise à jour de l’état ne déclenche pas un second événement.
- Utilisez `native`, `.with_native` et `.bind_native` dans la fabrique. Appliquez la mise en page, les gestes et le style au résultat, dans l’écran. Gardez la création des objets de la plateforme dans la closure passée à `native` : le kit peut évaluer votre fabrique en validant un écran qui ne s’affichera jamais.
- Mettre à jour une valeur reconfigure le contrôle existant. L’interrupteur ci-dessus prend un `NativeEvent` : remplacer cet écran crée donc un nouvel interrupteur et un nouveau gestionnaire. Changer la fabrique reconstruit l’app. Augmentez la version quand la signification des entrées change. Une mise à jour à distance a besoin de la fabrique correspondante dans l’app installée, même pour un écran atteint plus tard. Gardez la [fiche du build du store](/ota#check-a-store-build) pour vérifier avant la signature les versions des fabriques et les clés d’implémentation.

Une closure attachée directement à un contrôle quelconque du kit ne peut pas être envoyée à l’interpréteur. L’exemple n’applique donc son marqueur de plateforme facultatif que dans les builds natifs.

## Quand la même vue peut rester en vie

Ajouter un bouton de barre d’outils au-dessus d’une carte peut par exemple garder la carte d’origine et sa caméra. L’hôte compare la fenêtre, la fabrique (version comprise), la clé, les arguments sérialisés, la valeur actuelle de la propriété et la mise en page. Donnez à chaque document sa propre clé, ou passez son identifiant en argument. L’hôte ne peut pas détecter un changement de document caché dans une variable globale.

Les closures de création et de configuration initiale restent attachées à une vue réutilisée. Les nouveaux changements de propriété atteignent toujours ses liaisons. La vue peut quitter brièvement son parent : une surface de la plateforme peut donc avoir à gérer un redimensionnement ou un nouveau drawable.

L’hôte crée une vue neuve dans trois cas : un callback comme `NativeEvent` appartient à l’écran précédent, l’écran ajoute des effets comme de la peinture ou des gestes directement à la vue, ou le moteur de rendu ne peut pas la déplacer. Une nouvelle Activity Android crée toujours sa propre vue. Utilisez `NativeProp::session` pour un état d’édition qui doit aussi survivre à un nouveau montage.

## Garder l’état d’édition à travers un remplacement d’écran

Clonez le `NativeProp` avant de le déplacer dans la closure `native` de la plateforme. Dans cette closure, appelez `input.session(&document_id, || std::cell::Cell::new(1.0_f32))` pour obtenir une valeur de zoom partagée. Prenez un identifiant de propriétaire non vide, qui distingue chaque document ou chaque instance d’écran. Regroupez dans une seule struct les valeurs qui vont ensemble.

L’hôte réutilise un même `Rc<T>` quand la fenêtre, la fabrique, la version, la clé d’instance, le propriétaire et le type Rust concordent tous. Un écran refusé ne touche pas à la session actuelle. Gardez hors de la session les objets de la plateforme et les gestionnaires d’événements, pour que le nouveau contrôle attache les siens. Retirer le contrôle ou redémarrer l’app met fin à la session. Ce mécanisme ne conserve pas de données à travers un redémarrage dû à une mise à jour à distance.

## Détacher une surface sous macOS, iOS et Android

Utilisez `native_with_cleanup` de `macos`, `ios` ou `android` quand la vue possède une surface de dessin ou une observation. Renvoyez une paire : la vue, et une closure qui libère ce qui lui est attaché. Le moteur de rendu l’appelle une fois sur le thread d’interface, pendant qu’il tient encore la vue. Déplacer la même vue garde l’attachement en vie. Quand l’hôte a besoin d’une nouvelle vue, il fait le nettoyage avant de monter la remplaçante, même si le système garde l’ancien objet en vie.

Un éditeur peut par exemple posséder le document, le zoom, l’historique et le périphérique GPU. Chaque appel à `attach` renvoie alors une surface qui n’appartient qu’à une vue.

%%code 4%%

Dessinez le document actuel dès que la surface est prête, et redessinez-le quand la taille du drawable change. Arrêtez les callbacks d’image dans l’action de nettoyage. Gardez hors de la session la vue de la plateforme, sa surface et ses callbacks.

Sous Android, la closure de création prend `env` et `context`. Une référence JNI locale expire au retour de cet appel. Capturez une référence globale dans la closure de nettoyage et accédez-y avec `android::sdk::attach`. Une `TextureView` peut perdre sa surface alors que la vue est encore montée. Libérez la surface à la fois dans le callback de destruction et dans le nettoyage, en la prenant dans une `Option` pour que le second appel soit sans effet. Déconnectez les écouteurs avant que l’Activity disparaisse. Voir l’[exemple Android](../../vm/fixtures/native/android.rs).

Pour une carte, lisez pendant le nettoyage la caméra et les coordonnées des annotations dans la vue sortante. Gardez ces valeurs dans la session du document et appliquez-les au montage de la vue suivante. L’[exemple MapKit](../../vm/fixtures/native/map.rs) utilise un cadre initial fixe, pour que le rapport largeur/hauteur de la région soit connu.

## Finir un trait avant le rechargement

Sur une vue enregistrée, appelez `input.hold_reload()` dans le gestionnaire natif d’appui du pointeur. Gardez avec ce contact le `rust_native::ReloadGuard` renvoyé. Libérez-le au relâchement, à l’annulation ou au détachement. Chaque contact peut avoir sa propre garde. Avec un seul stylet, le contact peut posséder à la fois ses points et la garde.

%%code 5%%

L’hôte de développement natif garde attachés la vue et le détecteur d’entrées actuels tant qu’il reste une garde sur une vue montée de la fenêtre. `rnkit dev` réessaie ensuite le dernier écran en attente et prend l’instantané de l’état après la fin du geste. Un enregistrement plus récent remplace la modification en attente. Ne gardez la garde que pendant une entrée active : si vous l’oubliez, le remplacement attend que la vue disparaisse. Les modifications de propriétés sur place peuvent toujours s’appliquer. Tout cela concerne un aperçu natif de la VM en cours d’exécution. Les reconstructions natives, les redémarrages de l’app, les aperçus web et les lancements après une mise à jour à distance ne sont pas concernés.

Sous macOS et iOS, `watch_pointer(&view, true, receive)` envoie à l’hôte des lots d’échantillons en coordonnées locales, y compris les positions regroupées que fournit UIKit. `watch_size(&view, changed)` donne les limites de la vue en points et l’échelle de l’écran. Prenez les deux fonctions dans `macos` ou `ios`. Gardez leurs deux valeurs de retour dans la closure de nettoyage et libérez-les avant de détacher la surface. Ignorez les limites nulles pendant la mise en page. Quand la taille ou l’échelle change, mettez à jour la couche, configurez le drawable en pixels et redessinez le document actuel. Le [test d’intégration Metal](../../vm/fixtures/gpu/metal.rs) donne un exemple complet, avec un texel par point pour des comptes de pixels reproductibles.

Sous Android, `android::watch_pointer(view, true, receive)` livre les événements de mouvement d’Android en unités indépendantes de la densité, positions historiques comprises. Passer `true` demande au parent de laisser le geste à cette vue. La liaison occupe les emplacements des écouteurs de toucher et de survol. Gardez-la jusqu’au nettoyage et libérez-la avant la surface. Suivez les changements de taille du drawable par les callbacks de surface de la plateforme.
