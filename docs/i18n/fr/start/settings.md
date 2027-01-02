<!-- english: 73d4237673f4 -->
# Réglages de l’app

Nom, icône, schémas d’URL, images, polices et taille de fenêtre se règlent dans le Cargo.toml de l’application.

Le [manifeste du compteur](../../examples/counter/Cargo.toml) contient les réglages d’affichage communs. Le build de l’hôte appelle [rnkit](../../tools/rnkit) automatiquement, et [rnkit-build](../../tools/rnkit-build) lit le manifeste de l’application sur la machine de build. Aucun de ces outils ne fait partie des dépendances à l’exécution.

%%code 1%%

Dans les builds iOS, RNKit active par défaut [`CADisableMinimumFrameDurationOnPhone`](https://developer.apple.com/documentation/bundleresources/information-property-list/cadisableminimumframedurationonphone). L’app peut ainsi demander toute la plage ProMotion sur les iPhone compatibles. C’est iOS qui choisit la fréquence réelle. Pour y renoncer, mettez `high_refresh_rate = false` sous `[package.metadata.rnkit.ios]` et reconstruisez l’app.

Si ce Mac a les certificats de plusieurs équipes, mettez dans `team` l’identifiant à dix caractères de votre équipe de développement Apple. La variable d’environnement `RNKIT_IOS_TEAM` est prioritaire.

Avec `rnkit run` et `rnkit dev`, l’appareil prend le premier processeur compatible de sa liste de préférences. Les builds autonomes visent ARM64 par défaut. Voir [les processeurs Android visés](../release.md#android-cpu-targets) pour un APK à plusieurs ABI, un App Bundle et les contrôles des pages de 16 Kio.

Les nouveaux hôtes Android activent [l’optimisation R8](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization) pour les APK et les app bundles release. Mettez `shrink = false` pour comparer avec une version non optimisée. Sans ce réglage, c’est le choix fait dans Gradle par l’hôte qui s’applique. Les builds de débogage ne changent pas. Le [guide de publication](../release.md) traite des tables de symboles et de JNI.

Le nom affiché ne peut pas être vide. Les schémas d’URL facultatifs sont des noms distincts, en minuscules et sans `://`. L’icône facultative est un PNG carré, d’au plus 4096 pixels de côté, dont le chemin part du Cargo.toml de l’application. Pour iOS, utilisez une image opaque d’au moins 1024 × 1024. Une app sans ce réglage reçoit l’[icône de RNKit](../../tools/rnkit-build/assets/icon.png). Un hôte qui nomme une icône dans ses propres fichiers la garde.

%%code 2%%

`config` affiche du JSON. `doctor` vérifie les métadonnées, les icônes, les dossiers des hôtes choisis, les déclarations du lanceur Android et le modèle web. Il signale aussi les outils de build, le certificat de signature et les téléphones jumelés de cet ordinateur. Les adaptateurs d’hôte appellent `config --target <name> --out-dir <build-directory>` pour préparer les fichiers dans un dossier généré qui leur est réservé. Ne lui donnez pas un dossier de sources. La CLI refuse un dossier non vide qu’elle n’a pas marqué.

| Hôte | Intégration au build |
| --- | --- |
| iOS et iPadOS | [build.sh](../../examples/counter/hosts/ios/build.sh) transmet la famille d’appareils demandée à Xcode avant de planifier le build. La phase de build Rust du projet génère les données du plist et compile au besoin le catalogue d’icônes de l’exemple. Si vous ouvrez Xcode directement, gardez Targeted Device Family en accord avec `supports_tablet`. Un désaccord arrête le build. |
| Android | Gradle fusionne dans l’hôte le nom généré, l’icône de lanceur facultative, l’orientation et les filtres d’URI. Les schémas et l’orientation s’appliquent à l’unique activité MAIN/LAUNCHER. Des déclarations contradictoires dans l’hôte font échouer le build. |
| macOS | Le script du bundle fusionne le nom affiché, l’icône et les schémas avec les informations de bundle de l’app. La fenêtre principale lit son titre dans le bundle. |
| Windows | MSBuild compile le titre et la liste de schémas générés, et inclut l’ICO facultatif. L’enregistrement des protocoles sur l’ordinateur d’un utilisateur revient à l’installateur de cet hôte non empaqueté. |
| Web | Le script de build insère le titre, le lien du manifeste et l’icône facultative à l’emplacement `<!-- rnkit:head -->` d’une copie du modèle d’hôte. Servez `target/counter-web`. L’enregistrement de schémas natifs ne concerne pas cet exemple. |

Les fichiers des hôtes restent les vôtres. Le build y superpose ce que fixe `Cargo.toml`, sans jamais les modifier. Un nouveau projet peut [diriger une URL entrante](../guide/navigation.md#opening-a-linked-screen) vers un onglet conservé. L’exemple de configuration du compteur enregistre son schéma indépendamment de la démo de routage. Les autres projets d’hôte doivent relier leurs propres phases de build.

## Identifiant et version

%%code 3%%

`id` nomme l’app dans tous les stores et ne peut plus changer après le premier envoi. Ses parties ne contiennent que des lettres et des chiffres, les seuls caractères acceptés partout. `ios.id`, `macos.id` et `android.id` le remplacent sur une plateforme. Windows tire son [identité](release-app.md#windows) du Partner Center.

Avec `build`, la version du paquet et ce numéro vont dans l’app sur toutes les plateformes. Sans ces deux réglages, les valeurs de `hosts` restent en vigueur : une app existante ne change donc pas.

Changer l’identifiant crée une autre app. Elle s’installe à côté de l’ancienne et n’en voit pas les données.

## Écran de lancement

%%code 4%%

`background` peut être une seule couleur. L’image est un PNG carré et `size` sa largeur en points. Elle s’affiche sous iOS, sous Android et dans un navigateur jusqu’à l’arrivée du premier écran. macOS et Windows n’ont pas d’écran de lancement.

Gardez-le affiché pendant que le premier écran charge ses données :

%%code 5%%

Tous les chemins doivent aboutir à `splash::hide()`. Dans un navigateur, `keep` ne fait rien.

## Icône Android en couches

Android découpe l’icône selon la forme choisie par le téléphone et la teinte aux couleurs de l’utilisateur.

%%code 6%%

`background` est une couleur ou un PNG. Gardez l’essentiel de chaque image dans les deux tiers centraux. De `monochrome`, seule la transparence compte. C’est aussi la petite icône des notifications.

## Environnements

Installez une version de test à côté de la vraie, avec son propre serveur.

%%code 7%%

%%code 8%%

`RNKIT_ENV=dev` fait la même chose. Lisez les valeurs avec `rust_native::app` :

%%code 9%%

`app::id()` et `app::environment()` donnent le reste. Toute personne qui a l’app peut lire ces variables : n’y mettez pas de secret. Le rechargement à chaud garde les valeurs de l’app installée.

## Services push

`google_services`, sous `[package.metadata.rnkit.android]`, est le chemin du fichier `google-services.json` de Firebase. `profile`, sous `[package.metadata.rnkit.macos]`, est le profil de provisionnement d’une app Mac signée. Les deux sont expliqués dans [Notifications push](../guide/push.md).

## Liens web

%%code 10%%

Un lien comme `https://example.com/note/7` ouvre alors l’app, et `on_open_url` le reçoit. Le site doit donner son accord, avec un fichier pour chaque système.

`https://example.com/.well-known/apple-app-site-association`, servi en JSON et sans redirection :

%%code 11%%

`https://example.com/.well-known/assetlinks.json` :

%%code 12%%

La Play Console affiche l’empreinte de la clé avec laquelle Google signe. Un environnement qui a un `id_suffix` a besoin de sa propre entrée.

Un hôte iOS créé avant cette version a besoin des deux fonctions avec `NSUserActivity` de l’[App.swift actuel](../../tools/rnkit-build/templates/hosts/ios/App.swift). Le build vous le signale. Sous macOS, le droit (entitlement) pour les liens web exige un profil Developer ID ou App Store : ajoutez-le vous-même sous `macos.entitlements`. Windows demande un MSIX et un [fichier sur le site](https://learn.microsoft.com/en-us/windows/apps/develop/launch/web-to-app-linking).

## Taille de la fenêtre au lancement

La table facultative `[package.metadata.rnkit.window]` règle la fenêtre initiale des applications macOS et Windows générées.

%%code 13%%

Donnez des paires largeur et hauteur positives, jusqu’à 65 535. Les limites sont incluses et chaque champ est facultatif. Toutes les dimensions décrivent le contenu en points ou en DIP, sans le cadre natif ni la barre de titre. Le système peut imposer ses propres limites. Utilisez `environment().size()` pour connaître les dimensions réelles. Sous Windows, une fenêtre fixe ne peut pas non plus être agrandie.

Une nouvelle app commence avec `size = [960, 640]` et `min_size = [360, 480]`. Sans taille explicite, AppKit mesure la racine une fois avant de l’afficher et agrandit la zone de contenu initiale de 400 × 280 dans la limite de l’écran visible. Les changements suivants laissent la taille choisie par l’utilisateur. WinUI s’ouvre à sa taille native, sauf si une demande ou une limite impose un redimensionnement. Les limites sont converties pour le moniteur actuel. Les hôtes mobiles et web ignorent cette table.

Passez par la CLI pour que ces réglages s’appliquent. `rnkit init` n’écrit les points d’entrée qu’une fois. Pour adopter cette fonction dans une app plus ancienne, fusionnez les changements de [l’entrée macOS](../../tools/rnkit-build/templates/hosts/macos/entry.rs), ou ceux de [l’entrée Rust de Windows](../../tools/rnkit-build/templates/hosts/windows/entry.rs) et de [son hôte C#](../../tools/rnkit-build/templates/hosts/windows/Program.cs). Conservez votre propre logique de démarrage et d’activation. Les anciennes fonctions `macos::run` et `windows::mount_window` restent disponibles pour les hôtes personnalisés.
