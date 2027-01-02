<!-- english: 0b9e1954b2e7 -->
# Fonctions de l’appareil

Presse-papiers, partage, stockage et autres fonctions du système, depuis le code commun.

Appelez-les depuis un bouton ou un autre événement. La réponse arrive dans l’écran qui a posé la question, et elle est ignorée si cet écran s’est fermé.

%%code 1%%

| Fonction | iOS | Android | macOS | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `clipboard`, `storage`, `open_link`, `toast`, `choose`, `pick_date`, `pick_time` | oui | oui | oui | oui | oui |
| `share` | oui | oui | oui | non | si le navigateur le permet |
| `platform`, `development`, `today` | oui | oui | oui | oui | oui |
| `secrets` | oui | oui | oui | oui | non |
| `data_dir`, `SecretStore` (code natif) | oui | oui | oui | oui | non |
| `pick_file`, `files().read` | oui | oui | oui | non | oui |
| `files().copy` | oui | oui | oui | non | non |
| `take_photo` | oui | oui | non | non | si le navigateur le permet |
| `notify` | oui | oui | oui | non | si le navigateur le permet |
| `Notice` immédiate | oui | oui | oui | non | si le navigateur le permet |
| `Notice` différée | oui | oui | oui | non | non |
| `permission` | oui | oui | oui | non | si le navigateur le permet |
| `open_settings` | oui | oui | oui | oui | non |
| `connection` | oui | oui | oui | oui | en ligne ou non |
| `keep_awake` | oui | oui | oui | oui | si le navigateur le permet |
| `locate` | oui | oui | oui | oui | oui |
| `authenticate` | oui | oui | oui | oui | non |
| `Haptic` | oui | oui | non | non | non |
| `StatusBar` | oui | oui | non | non | non |

`Answer::Unsupported` signifie que l’appareil ou la plateforme n’a pas cette fonction. `Answer::Denied` signifie que l’utilisateur a refusé.

## Choisir un fichier de n’importe quelle taille

`pick_file` et `files().read` donnent le nom et les octets. La taille n’est pas limitée, et l’écran continue de répondre pendant la lecture. Les octets occupent toutefois autant de mémoire : pour une vidéo ou un gros document, demandez plutôt un chemin.

%%code 2%%

Un type est une extension ou un type MIME. Là où la plateforme le permet, l’utilisateur ne peut rien choisir d’autre. Vérifiez donc ce que vous avez reçu.

La copie se trouve dans le dossier des fichiers temporaires et appartient à votre app. Déplacez-la pour la garder : le kit supprime les copies de plus d’un jour.

## L’hôte actuel

Utilisez `device::platform()` quand l’affichage dépend de l’hôte. Par exemple, `device::platform().mobile()` couvre iOS et Android. Un écran dans la VM de rechargement à chaud voit son hôte réel. Un build web normal renvoie `device::Platform::Web`. L’enum est non exhaustif.

`device::today()` renvoie la date locale. `date.weekday()` vaut zéro le dimanche et six le samedi. Si un écran peut rester ouvert toute la nuit, relisez la date au retour dans l’app. `device::development()` indique si les assertions de débogage de l’hôte sont actives. Le contrôle d’accès, lui, doit se faire dans le code natif et sur le serveur.

## Stockage natif

Pour les préférences d’interface, `device::storage` propose des opérations asynchrones d’enregistrement, de chargement et de suppression. `device::secrets` fournit de petits secrets à un écran sur les appareils pris en charge. Gardez les clés de base de données et les autres identifiants réservés à l’hôte dans un [service natif](api-functions.md#open-a-native-service-once). Les API synchrones ci-dessous peuvent attendre le disque ou l’accord du système.

%%code 3%%

Utilisez un identifiant d’app stable et un nom d’identifiant secret distinct pour chaque base de données. `data_dir` crée un sous-dossier d’Application Support sur les plateformes Apple, du dossier de l’app exclu des sauvegardes sous Android, ou de Local AppData sous Windows. `SecretStore` utilise le Keychain sur les plateformes Apple, l’Android Keystore avec des enregistrements chiffrés privés sous Android, et le Gestionnaire d’identification sous Windows. Une app web apporte sa propre stratégie de stockage.

- `get` renvoie `Ok(None)` pour un élément absent. Un coffre inaccessible renvoie une erreur. `StorageError::NoAccess` signifie que le système a refusé l’accès dans la session actuelle. Sous Windows, vérifiez que le processus tourne dans la session de bureau de l’utilisateur connecté.
- `set` remplace une valeur, et `remove` réussit aussi pour un élément absent.
- `database_key` crée une clé aléatoire de 32 octets, encodée en hexadécimal minuscule, seulement pour une nouvelle base. Si la clé de données existantes manque, la fonction renvoie `StorageError::Missing`. Affichez l’erreur et retrouvez la clé d’origine avant de rouvrir la base.
- Une application Android existante peut activer une [migration des anciennes clés](../native/android.md#native-dependencies-and-storage) pour des préférences chiffrées compatibles.
- `get_or_create_key` sert à la création initiale. L’initialisation met en série les appels concurrents d’un même processus. Coordonnez vous-même plusieurs processus indépendants.

Dans le simulateur, le Keychain exige une signature Xcode. Sous macOS, une identité de développement peut éviter que la demande d’accès revienne après chaque reconstruction native. Voir [la signature de développement](../native/apple.md#development-signing).

## Notifications de l’appareil

%%code 4%%

Une deuxième notification du même nom remplace la première. Un appui ouvre l’app, et le lien parvient à [`on_open_url`](navigation.md#opening-a-linked-screen). Pour qu’un appui qui démarre l’app fonctionne, un hôte iOS créé avant cette version a besoin de l’appel à `rnkit_device_ready` de l’[App.swift actuel](../../tools/rnkit-build/templates/hosts/ios/App.swift) et de sa ligne dans `App.h`. Déclarez `notifications` dans les [autorisations](permissions.md), ou `scheduled_notifications` si vous utilisez `after`. Pour économiser la batterie, Android livre une notification différée à quelques minutes près. Elle survit à un redémarrage du téléphone.

## Prévenir avant de demander

%%code 5%%

Un système ne pose sa question qu’une fois. Après un refus, seuls les réglages du système permettent de changer la réponse.

## Réseau et écran

`device::connection()` renvoie un état qui suit la façon dont l’appareil atteint le réseau : `Offline`, `Wifi`, `Cellular`, `Wired` ou `Other`. Il vaut `None` tant que le système n’a pas répondu. Android exige `connection = true` dans les autorisations. Une connexion ne garantit pas que votre serveur répond.

`device::keep_awake(true)` garde l’écran allumé, par exemple pour une recette. Appelez la fonction avec `false` dans `on_dispose`.

## Retour haptique

Appelez `Haptic::Light.play()` dans le gestionnaire d’un appui. Cela demande un impact léger sous iOS et `KEYBOARD_TAP` sous Android. Utilisez `Haptic::Selection.play()` quand la valeur choisie change. Ne demandez qu’un retour par interaction. Un tiroir ou une barre d’onglets configurés avec `.haptics(true)` demandent déjà le leur.

%%code 6%%

Ce que ressent l’utilisateur dépend du matériel et des réglages haptiques de l’appareil. Vérifiez l’intensité sur un vrai téléphone.

## Barre d’état

La barre du système, en haut d’un téléphone, montre l’heure, le réseau et la batterie. Ses caractères suivent l’apparence claire ou sombre. Choisissez-les vous-même quand l’écran derrière la barre a une autre couleur, ou cachez la barre pour une image ou une vidéo en plein écran.

%%code 7%%

| Appel | La barre |
| --- | --- |
| `StatusBar::new().apply()` | suit l’apparence |
| `StatusBar::new().light().apply()` | caractères clairs, pour un écran sombre |
| `StatusBar::new().dark().apply()` | caractères sombres, pour un écran clair |
| `StatusBar::new().hidden().apply()` | cachée |

La barre garde sur tous les écrans ce qui a été appliqué en dernier. Sous Android, un balayage depuis le bord supérieur montre un instant une barre cachée. Un ordinateur et un navigateur n’ont pas cette barre et ignorent l’appel.

## Vos propres toasts

`device::toast` affiche une ligne dans le style du système. Un `toaster()` affiche n’importe quelle vue et vous laisse choisir d’où elle vient.

%%code 8%%

## Autorisations

Déclarez dans `Cargo.toml` ce que l’app utilise. Le [guide des autorisations](permissions.md) liste tous les noms et montre comment ajouter n’importe quelle autre entrée.

%%code 9%%

Sans leur ligne, `take_photo`, `locate` et `authenticate` répondent `Answer::Unsupported` sur les plateformes Apple, et l’app ne contient pas leur code.
