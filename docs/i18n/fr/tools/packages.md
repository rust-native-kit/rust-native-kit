<!-- english: 2afb3a43e8b6 -->
# Paquets natifs

Livrez des sources Swift, Kotlin, C# ou JavaScript dans un paquet Rust.

Pour HTTP, les requêtes en cache partagées, WebSocket, gRPC ou le trafic de débogage, commencez par les [paquets réseau de RNKit](../guide/networking.md). Dans une app RNKit générée, une fonctionnalité Cargo suffit pour activer l’un de ces clients.

Un élément fait de vues du kit n’a besoin de rien de tout cela : [Créer son propre élément](../guide/parts.md) montre comment l’écrire, le tester et le publier. Une dépendance Rust ordinaire n’a besoin que de Cargo. Un paquet qui contient des images les liste sous `[package.metadata.rnkit] images` et les nomme avec `asset!("assets/...")`. Les apps les embarquent automatiquement, voir [Des images dans un paquet](../guide/images.md#images-inside-a-package). Pour un paquet avec des sources natives, regardez [l’observateur pour cinq plateformes](../../tools/rnkit-build/tests/fixtures/observer). Pour essayer l’exemple dans une app générée, ajoutez ces sections à son manifeste et adaptez le chemin relatif à votre copie du SDK.

%%code 1%%

%%code 2%%

Dans le navigateur, regardez l’attribut `data-extension` de `main#app`. Pour retirer l’extension, arrêtez le serveur et relancez sans `--features observer`. Sous macOS et iOS, cherchez `RnkitObserver attached` dans le journal de l’application. Android utilise l’étiquette de journal `RnkitObserver`. Sous Windows, l’extension ajoute « · Observer » au titre de la fenêtre.

`check` lance la vérification des types de Cargo pour l’hôte choisi. La commande rapproche les [métadonnées de Cargo](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) des artefacts compilés de la cible et suit les dépendances normales, chacune avant ce qui en dépend. Une dépendance partagée sous plusieurs alias n’est enregistrée qu’une fois. Le plan indique un chemin vers chaque paquet retenu. `build`, `run`, `dev` et la partie hôte de `test` compilent aussi les sources de la plateforme. Une vérification réussie ne prouve ni la signature d’une entrée native, ni la disponibilité d’un SDK à l’exécution.

L’**auteur du paquet** déclare une seule table `[package.metadata.rnkit.extension]` ou un tableau de tables. Voici la partie Android d’un paquet qui ne s’exécute que si l’app choisit sa fonctionnalité caméra.

%%code 3%%

- La table de chaque plateforme accepte des `sources` relatives au paquet et une `entry` facultative. Un module web a besoin d’une entrée prise dans cette liste. Mettez `optional = true` au niveau de l’extension pour autoriser l’absence d’une plateforme. Le plan liste les identifiants ignorés. Une cible obligatoire non prise en charge, un identifiant en double, des entrées contradictoires, un chemin invalide ou des versions de dépendances incohérentes échouent avant l’édition de liens native.
- Une extension Android qui appelle depuis Rust des classes JVM par leur nom peut déclarer `keep_classes = ["org.example.CameraBridge", "org.example.Camera$Listener"]`. Préférez des noms JVM exacts. N’utilisez une branche de paquet comme `org.example.camera.**` que pour des bindings générés qui en ont besoin. RNKit garde ces classes et leurs membres quand l’extension est active.
- Un paquet Android peut ajouter des entrées à l’application dans le manifeste. `services = [{ name = "org.example.Messages", action = "org.example.EVENT" }]` déclare un service que seule l’app peut démarrer, et une table `meta_data` contient de simples valeurs. `providers = [{ name = "org.example.Files", authority = "example.files" }]` déclare un content provider que les autres apps n’atteignent que par une adresse donnée par la vôtre. Son autorité est celle de l’app, un point, puis la vôtre : deux apps qui utilisent le paquet peuvent ainsi coexister sur un appareil. Une valeur sous `android.meta_data` dans le Cargo.toml de l’app l’emporte sur celle d’un paquet.
- `artifacts` accepte des coordonnées Maven à version fixe sous Android et des paires paquet/version NuGet sous Windows. Les [bindings de bibliothèques Android](../../platforms/android/rnkit-android-libraries/Cargo.toml) choisissent leurs entrées Maven selon les fonctionnalités Cargo actives. Les paquets Swift peuvent lister des `frameworks` Apple. Pour des besoins de build plus complexes, fournissez les adaptateurs de SDK natifs dans les sources de l’extension ou dans l’hôte modifiable.
- L’app déclare les autorisations dans son [Cargo.toml](../guide/permissions.md) ou dans le manifeste de l’hôte. Elle garde la main sur les demandes et la gestion des autorisations à l’exécution.
- `rnkit dev` surveille les manifestes des extensions locales retenues et leurs sources natives déclarées, même hors du dossier de l’app. Utilisez `--watch` pour d’autres fichiers locaux d’un paquet. Le rapport de build se trouve dans `target/rnkit/<target>/<profile>/extensions.json`, hors du site publié. Les fichiers d’hôte générés appartiennent à ce build et ne remplacent jamais les fichiers modifiables du projet.

| Cible | Contrat d’entrée et de nettoyage |
| --- | --- |
| iOS, macOS | Un type Swift expose une fonction statique `install` sur le main actor, qui prend l’UIView ou la NSView racine et renvoie une closure de nettoyage sur le main actor |
| Android | Un objet Kotlin ou une méthode statique Java `install(Activity)` renvoie un `AutoCloseable` pour chaque activité du lanceur |
| Windows | Une méthode statique `Install(Window)` renvoie un `IDisposable` pour cette fenêtre WinUI |
| Web | L’export nommé `install(root)` renvoie une fonction de nettoyage. Une page conservée dans le cache avant/arrière garde son enregistrement |

L’hôte appelle directement les entrées typées et, lors d’une fermeture ordinaire, libère les enregistrements actifs dans l’ordre inverse. Un arrêt brutal du processus ne garantit pas l’appel des fonctions de nettoyage. Le code d’une extension a les privilèges de l’app : relisez le code natif et les dépendances avant de construire un paquet que vous ne connaissez pas.
