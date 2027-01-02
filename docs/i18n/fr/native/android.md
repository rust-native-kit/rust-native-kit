<!-- english: 66a9e9a6812d -->
# Bindings Android

Le SDK Android, AndroidX et Material, appelables depuis Rust.

`platforms/android/rnkit-android-sdk` est généré à partir d’`android.jar` par `tools/rnkit-codegen`. La base combinée des API 37.0 et 36 lie 99 485 des 99 559 déclarations. Les 74 autres sont des membres protégés de classes finales, qu’aucune classe n’atteint. [`api.tsv`](../../platforms/android/rnkit-android-sdk/api.tsv) liste toutes les déclarations avec leur nom Rust ou la raison de son absence, et fixe ces noms pour les versions suivantes du SDK. La table marque les 2 319 déclarations que seule une sous-classe atteint : les membres protégés et les constructeurs de classes abstraites.

Utilisez la colonne `since` avec `rnkit_android_sdk::with_api(env, 30, || manager.get_current_window_metrics())`. La fonction vérifie `SDK_INT` avant d’entrer dans la closure et renvoie `UnsupportedApi { required, actual }` sur un appareil plus ancien. Gardez la recherche et la construction de classes dans la closure. Les contrôles d’autorisations, les fonctions facultatives et les extensions du SDK restent à part. Un appel direct au SDK suppose toujours que le membre existe.

Avec la fonctionnalité `android-os`, `api_version(env)` lit une fois les versions majeure et mineure du SDK. Avant 36, elle renvoie la version majeure et zéro. Pour les API ajoutées en 36.1, utilisez `with_api_range(env, (36, 1).., || ...)`. Quand le SDK enregistre une suppression, la colonne `removed` de la table donne une borne supérieure exclue. Les anciens bindings de FingerprintManager sont par exemple conservés pour `(23, 0)..(37, 0)`. La table contient les déclarations des deux JAR. Un appareil peut n’en prendre en charge qu’une partie.

Un écouteur d’interface local installé dans une fabrique de contrôle ou une closure de configuration Android appartient à cette vue. Retirer le contrôle ou déconnecter l’Activity le révoque. Un écouteur détaché renvoie la valeur Java par défaut de son type de retour. Les proxys partagés, le travail fait hors de ces closures et l’écran logique ont leurs propres durées de vie. `Subclass::state` renvoie désormais une garde qui se déréférence vers la valeur. Pour comparer des identités, empruntez `&*guard`. Une implémentation d’argument JNI doit respecter le contrat unsafe d’`Arg`. Une référence locale temporaire ne peut pas sortir de sa trame JNI.


- Chaque paquet Java qui a des fonctions est une fonctionnalité Cargo. Il y en a 297, ce qui garde la crate sous les 300 fonctionnalités qu’accepte crates.io. Les types compilent toujours, les membres avec leur fonctionnalité. Les trois paquets qui n’ont que des constantes, `android.telephony.ims.stub`, `dalvik.annotation.optimization` et `javax.xml`, n’ont pas de fonctionnalité : leurs constantes compilent toujours.
- Une référence est le handle JNI lui-même : `&TextView` n’a ni enveloppe ni compteur de références. Utilisez `global()` pour en garder une au-delà de l’appel natif en cours.
- Les retours `@NonNull` sont des `&T` et les autres des `Option<&T>`. Les exceptions déclarées sont un `Result`. Les autres remontent jusqu’à la frontière et sont relancées en Java. `catch` en arrête une plus tôt.
- Chacune des 1 099 interfaces a un trait `_Impl` avec `implement` et `implement_local`. Les 477 qui n’ont qu’une méthode abstraite acceptent aussi une closure par `from_fn` et `from_fn_local`. Une petite classe intégrée et `java.lang.reflect.Proxy` portent les appels : une app n’écrit donc pas de Java.
- Avec la fonctionnalité `extend`, Rust étend chacune des 2 114 classes qui ne sont pas finales et ont un constructeur. Le binding écrit la classe quand l’app la demande, sous forme de fichier dex sous Android et de fichier class sur une VM de bureau, et Java la charge depuis la mémoire. Là non plus, une app n’écrit pas de Java.

%%code 1%%

- `class` a une fonction pour chaque méthode qu’une sous-classe peut redéfinir, 20 521 en tout, chacune écrite pour la classe qui déclare la méthode en premier. Le corps reçoit la valeur Rust, l’objet et les arguments. `this.above()` correspond à `super` en Java, et `this.protected()` donne les membres protégés. Les constructeurs de la classe parente gardent leurs noms et prennent la valeur Rust comme argument supplémentaire.
- Un corps ne capture rien, car Java appelle une simple fonction. Ce dont il a besoin se trouve dans la valeur Rust. Un corps qui capture ne compile pas.
- Java libère la valeur Rust après avoir collecté l’objet. `extend` prend une valeur que tous les threads peuvent utiliser. `extend_local` garde la valeur sur le thread qui a créé l’objet.
- Une méthode qu’une sous-classe a rendue finale ne peut pas recevoir de corps : c’est une erreur de type, pas une erreur sur l’appareil.
- La classe peut avoir des interfaces que la classe parente n’a pas. `class.implement::<Checkable>()` donne les fonctions pour les méthodes d’`android.widget.Checkable`. Une liste peut alors cocher une ligne écrite en Rust, et un adaptateur écrit en Rust est `Filterable`.
- Une méthode sans corps est refusée à la définition de la classe, avec son nom : il s’agit d’une méthode abstraite d’une classe parente, ou d’une méthode d’une interface ajoutée qui n’a pas de corps par défaut. Le générateur liste ces méthodes d’après l’API publique, et l’appareil dit si une classe parente répond déjà à l’une d’elles.

%%code 2%%

Android crée lui-même, à partir d’un nom, les composants du manifeste : une Activity, un service, un receiver, un provider. Une classe que Rust écrit pendant que l’app tourne n’a pas de nom qu’Android puisse charger. On lui dit donc de demander : le manifeste nomme l’unique classe Java de ce dépôt comme fabrique des composants, et cette classe charge la bibliothèque Rust et l’interroge en premier.

%%code 3%%

%%code 4%%

- `rust_native::android::activity` est l’Activity d’un écran du kit. Elle garde l’état de l’écran quand Android remplace l’Activity, par exemple après une rotation.
- [`Components.java`](../../platforms/android/rnkit-android-sdk/java/dev/rnkit/Components.java) est le même pour toutes les apps. Ajoutez son dossier aux sources Java de l’hôte. Un nom que Rust ne liste pas reste une classe de l’app : des composants Kotlin et Rust peuvent donc cohabiter dans un même manifeste.
- Android dispose de cette fabrique à partir de l’API 28. Avec les API 26 et 27, les noms auxquels seul Rust répond ne démarrent pas.
- Une vue nommée dans un fichier de layout et l’objet `Application` sont toujours créés à partir de classes de l’app.

%%code 5%%

La troisième commande exécute les bindings `java.*` sur une VM Java de la machine de build avec `-Xcheck:jni`, y compris les classes que Rust étend et la macro `components!`. Sans JDK, les tests le signalent et réussissent. La dernière commande régénère la crate et la compare à celle du dépôt. Deux générations donnent les mêmes octets, et les noms restent les mêmes sans la table d’une exécution précédente.

## AndroidX et Material

La crate facultative [rnkit-android-libraries](../../platforms/android/rnkit-android-libraries) utilise les mêmes handles JNI que la plateforme. Activez la fonctionnalité Cargo du paquet que vous appelez, comme `androidx-core-graphics` ou `com-google-android-material-color`. L’AAR correspondant doit être présent dans l’hôte Android. Le compteur debug utilise `androidx.core:core:1.18.0` et `com.google.android.material:material:1.13.0` pour comparer les appels Rust générés aux appels Kotlin. Son manifeste debug choisit la fabrique de composants de RNKit. Les deux APK contiennent AndroidX RecyclerView 1.3.2 pour l’exemple d’historique. Les contrôles facultatifs des bindings Material ne s’exécutent que dans l’APK debug.

Le générateur lit chaque `classes.jar` imbriqué, vérifie la version intégrée de l’artefact, écarte les propriétaires synthétiques et restreints, parcourt les classes englobantes et enregistre les niveaux `@RequiresApi`. Les règles de visibilité fixées excluent aussi les déclarations Java cachées et les points d’entrée Kotlin internes trouvés dans ces deux versions. Avant de mettre à niveau l’une des dépendances, comparez ces règles aux nouvelles archives de sources. [LibraryVisibility.java](../../tools/rnkit-codegen/scripts/LibraryVisibility.java) liste les déclarations Java marquées `@hide` sans exécuter la bibliothèque.

La [table des bibliothèques](../../platforms/android/rnkit-android-libraries/api.tsv) contient 615 types (341 de Core et 274 de Material), 7 129 membres appelables ou réservés aux sous-classes, 107 implémentations d’interfaces et 198 classes avec des sous-classes Rust. Les 83 fonctionnalités de paquet s’activent séparément. Utilisez `androidx-core` ou `material` pour tout un groupe, et `extend` avec le paquet propriétaire pour redéfinir une méthode. Un hôte JNI autonome doit appeler `activity.register_class_loader()` avant le premier callback. L’activité du kit installe son chargeur pour vous.

- Une classe concrète dont la base n’est connue qu’en partie n’expose que les redéfinitions qu’elle déclare elle-même. Les 55 lignes marquées `declared` suivent cette règle. Les bases abstraites au contrat incomplet et les signatures avec des classes cachées restent indisponibles. Chaque ligne non résolue en donne la raison. Cette API ne permet pas de dériver d’une classe finale ou sans constructeur appelable.
- La [hiérarchie de dépendances résolue](../../tools/rnkit-codegen/src/android/libraries/references.tsv) fournit 62 types de référence. Elle préserve des conversions comme celle de MaterialButton en Button puis en View. Elle n’ajoute aucun binding de méthode tierce.
- L’hôte Android debug compare l’[inventaire ABI](../../platforms/android/rnkit-android-libraries/abi.tsv) aux classes installées dans l’APK. Sur les émulateurs de téléphone API 36 et de tablette 36.1, le test a résolu les 7 129 descripteurs de membres et vérifié 829 relations d’assignation. Des tests d’exécution séparés couvrent le sens du texte, les couleurs, un bouton Material avec une redéfinition Rust, un callback de curseur à type effacé avec une conversion contrôlée, et un pool AndroidX qui appelle sa classe parente. L’inventaire est absent de l’APK release.
- Quand vous mettez à jour les dépendances de l’hôte, régénérez l’instantané de référence à partir du vrai classpath d’exécution de Gradle. Relisez les différences avant de remplacer le fichier versionné. Le fichier de classpath contient des chemins locaux et se trouve sous `target`.

%%code 6%%

%%code 7%%

## Un écran dans une autre app

`rust_native::android::open(root, 0, view)` place un écran du kit dans un `FrameLayout` d’une app qui n’est pas faite avec le kit, par exemple en Expo ou en Kotlin. La fonction renvoie une clé. Transmettez le bouton Retour à `system_back(env, key)`, qui dit si l’écran avait de quoi revenir en arrière, et appelez `close(env, key)` quand la vue disparaît.

Copiez aussi les fichiers Kotlin que le kit ajoute à ses propres apps. Choisir un fichier et demander une autorisation exigent une réponse de l’Activity, qui appartient ici à l’autre app. Le kit ajoute alors `dev.rnkit.RnkitResults`, un fragment sans vue, et y reçoit la réponse. L’Activity n’a besoin d’aucun code pour cela.

Un paquet lit quelque chose du système avec `rust_native::android::with_context(|context| ...)`. La fonction répond `None` avant l’ouverture du premier écran et sur tout thread autre que celui de l’interface.

## Dépendances natives et stockage

`rnkit check` et `rnkit build` configurent, pour chaque ABI Android, le compilateur C, le compilateur C++, l’archiveur et ranlib du NDK choisi. Les mêmes réglages s’appliquent à un build natif pendant `rnkit dev`. Les outils que vous imposez explicitement sont respectés. Un simple `cargo check` lancé hors de la CLI utilise l’environnement que vous fournissez. Voir le [guide du NDK Android pour d’autres systèmes de build](https://developer.android.com/ndk/guides/other_build_systems).

L’hôte Android fournit le contexte de l’application et empaquette automatiquement l’extension `RnkitSecrets.kt`. Utilisez le [stockage de l’appareil](../guide/device.md#native-storage) depuis le code Rust commun.

Pour des installations existantes avec une ancienne clé de base de données, n’activez la reprise que si l’ancienne app utilisait l’Android Keystore en AES-GCM avec un tag de 128 bits, et gardait séparément dans SharedPreferences le texte chiffré et l’IV en Base64.

%%code 8%%

`store.database_key(slot, true)` n’importe la valeur que si la base existante n’a pas de clé dans le nouveau magasin. Une ancienne clé absente ou illisible renvoie une erreur. La préférence d’origine reste intacte. Les nouvelles bases, les appels `get` et `set` ordinaires et les autres systèmes ignorent cette option.
