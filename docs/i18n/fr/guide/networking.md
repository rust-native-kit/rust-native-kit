<!-- english: 8094855fa242 -->
# Réseau

Activez les clients que votre app utilise. Mettez les requêtes dans `src/api.rs`, partagez les données dans un `#[model]` et lisez le résultat dans un écran. Dans un hôte de débogage, HTTP, WebSocket et gRPC signalent leur activité à [DevTools](../devtools.md).

| Besoin | Fonctionnalité Cargo | Paquet | Premier appel |
| --- | --- | --- | --- |
| JSON, données binaires, envoi ou téléchargement | `http` | [rnkit-http](https://crates.io/crates/rnkit-http) | `ApiClient::new` |
| Réutiliser une lecture entre écrans ou charger des pages | `query` | [rnkit-query](https://crates.io/crates/rnkit-query) | `QueryCache::new` ou `pager` |
| Des trames texte, binaires ou JSON sur un socket bidirectionnel | `websocket` | [rnkit-websocket](https://crates.io/crates/rnkit-websocket) | `Socket::new` |
| Un service protobuf existant | `grpc` | [rnkit-grpc](https://crates.io/crates/rnkit-grpc) | `GrpcClient::new` |
| Lire en Rust des diagnostics en nombre limité | `network` | [rnkit-network](https://crates.io/crates/rnkit-network) | `rust_native::network_events` |

Un écran isolé peut utiliser [resource](./state.md) sans cache. Une bibliothèque centrale peut dépendre directement d’une seule de ces crates. Elle importe alors `rnkit_http::ApiClient` ou `rnkit_grpc::GrpcClient`. Dans une app RNKit, les noms des clients viennent de `rust_native::prelude::*`.

## Activer les fonctionnalités

Gardez la version et les fonctionnalités écrites par `rnkit init`. Pour les deux premiers exemples, modifiez l’entrée existante à la racine du workspace. Dans l’app, gardez `rust-native-kit.workspace = true`.

%%code 1%%

Lancez une fois `cargo check` pour mettre à jour le lockfile. Vérifiez ensuite avec la commande `rnkit check --target macos
--locked --json`, ou avec une autre cible activée. Ajouter une dépendance, changer de fonctionnalités ou modifier une fonction native demande un nouveau build de l’hôte. Pour une app déjà distribuée, publiez ces changements dans un nouveau binaire avant de viser ses écrans avec une [mise à jour à distance](../ota.md). Remplacer un écran peut jeter des requêtes temporaires : gardez les données durables dans l’hôte.

### L’hôte et l’écran

- Placez dans l’hôte les clients, les identifiants, les clients générés et les handles de services natifs. Mettez `#[api]` sur des fonctions libres. Renvoyez des données possédées et de petites erreurs sérialisables. Le [guide des fonctions d’API](./api-functions.md) traite de serde et des callbacks.
- Protégez avec `#[cfg(not(rnkit_vm_guest))]` les imports, les variables statiques et les fonctions auxiliaires réservés à l’hôte. La macro s’occupe du corps de la fonction marquée. Les types de ses arguments et de son résultat doivent exister des deux côtés. Les builds web sont eux aussi compilés en WebAssembly.
- Appelez les méthodes natives asynchrones dans `task`, `resource`, `query`, une action ou un service : l’hôte RNKit y entre dans un runtime Tokio. Un client Rust autonome a besoin d’un runtime Tokio avec les E/S et le temps activés. Les clients web tournent sur la boucle d’événements du navigateur.
- En production, utilisez HTTPS et WSS. Dans un simulateur ou l’émulateur Android standard, `rust_native::dev::local_server(8080)` et `rust_native::dev::local_socket(8080)` trouvent l’ordinateur de développement. Sur un vrai appareil, prenez une adresse qu’il peut joindre. Vérifiez [l’accès à Internet sous Android](./permissions.md), les règles locales de transport et les [règles CORS](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS) du navigateur.

## HTTP

Dans `src/api.rs`, définissez un client par origine. L’exemple attend une chaîne JSON comme `"North"`. Remplacez l’origine et la route par celles de votre service.

%%code 2%%

`ApiClient::from_url` accepte une chaîne connue à l’exécution. Les chemins relatifs, même avec une barre oblique au début, restent sous le chemin de base. Utilisez `.query("q", term)` pour encoder un paramètre. Le client refuse les chemins absolus vers d’autres origines, les identifiants dans les URL, les fragments et les chemins qui sortent du préfixe. Ne mélangez pas les identifiants fournis par le serveur avec des chemins bruts.

| Appel | Comportement |
| --- | --- |
| `get`, `head`, `post`, `put`, `patch`, `delete` | Commence une requête qui emprunte le client |
| `header`, `bearer`, `auth` | Définit un en-tête explicite, un jeton bearer ou une session renouvelable |
| `body(value)` | Sérialise un corps JSON. Une chaîne devient une chaîne JSON entre guillemets |
| `upload(bytes)` | Envoie exactement ces octets. Définissez le type de contenu exigé par l’endpoint |
| `json::<T>().await` | Exige un succès, désérialise le JSON et signale `ApiError::Decode` si les données sont invalides |
| `bytes().await` | Renvoie un `Vec<u8>` |
| `send().await` | Accepte un succès, même une réponse 204 vide, et jette le corps reçu |
| `response().await` | Lit dans l’hôte le statut de succès, les en-têtes et les octets. Convertissez-les en DTO avant de les renvoyer |

Par défaut : 30 secondes par tentative, 10 secondes pour une connexion native, 16 Mio par réponse et aucune nouvelle tentative. `retry(n)` permet jusqu’à cinq tentatives de plus sur GET et HEAD, après une erreur de transport, un dépassement de délai ou un HTTP 502–504. Après un dépassement de délai, une écriture peut avoir été validée par le serveur : vérifiez-le avec lui avant de la renvoyer. Les requêtes natives désactivent les redirections. Les requêtes web suivent le [comportement de Fetch](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API) sur la plateforme. C’est le navigateur qui décide du délai de connexion et de l’accès aux en-têtes de réponse.

Traduisez `ApiError::Status(code)` en une décision propre à votre produit. Traitez séparément les délais dépassés, l’absence de réseau, le décodage et `ResponseTooLarge`. L’enum est non exhaustif. Affichez un texte traduit dans l’écran. Un transport réussi peut encore produire une erreur de décodage.

### Renouvellement de session

Créez une `BearerSession::new(&token, refresh)` par compte connecté. `refresh` est une fabrique asynchrone qui renvoie `Result<String, ApiError>`. Pour le renouvellement, utilisez un client indépendant ou une requête sans cette session. Dans l’hôte, appelez `BOOKS.get("me").auth(&session).json::<Profile>().await`. Un 401 sur GET ou HEAD autorise un renouvellement et un rejeu. Des lectures simultanées avec le même jeton partagent un renouvellement réussi. Les écritures ne sont jamais rejouées automatiquement. À la déconnexion, appelez `session.clear()` et jetez les données du compte. Un renouvellement tardif ne peut pas ranimer une session effacée. Gardez les jetons hors de l’état des écrans, des URL, des noms de diagnostic et des journaux.

### Transferts

Pour une URL de stockage signée et de confiance, créez un `ApiClient::signed_urls()` séparé. Ce client accepte les URL HTTP(S) absolues et refuse `bearer` et `auth`. Ne donnez que les en-têtes exigés par le signataire.

%%code 3%%

Cet exemple pour un petit fichier fait passer les octets par la frontière des écrans. Pour une URL signée privée ou un gros transfert, passez plutôt un identifiant de fichier, et obtenez l’URL et les octets dans l’hôte. Les clients gardent le corps en mémoire. La progression donne le sens, les octets, le total s’il est connu et le numéro de la tentative. Prévoyez un total inconnu, et remettez l’affichage à zéro à la tentative suivante. Dans un navigateur, la progression d’un envoi indique la remise au tampon : attendez la réponse pour confirmer le succès.

## Requêtes en cache

Le modèle suivant utilise les deux fonctions HTTP ci-dessus. Ajoutez `mod api;` et importez le modèle là où il sert. Gardez petite la clé réactive de l’écran.

%%code 4%%

Un écran lit `let title = model::<Library>().title(selected_id);` et se lie à `title.with(...)` ou à `title.get()`. Traitez `AsyncState::Idle`, `Pending`, `Ready(value)` et `Failed(error)`. Placez `switch_view` autour de la partie qui change. Garder montés le conteneur défilant et les champs de saisie préserve la position et le focus quand l’état de la connexion change.

- Le handle de modèle par défaut garde 64 entrées en cache pendant 30 secondes. Pour un cache personnalisé, utilisez `QueryCache::new(ttl)` ou `QueryCache::bounded(ttl, capacity)` dans un propriétaire partagé. Des instantanés de la taille d’une page peuvent utiliser `Rc` dans l’interface.
- Mettez dans la clé **toutes** les dimensions d’une lecture. Un livre privé peut dépendre du compte, de l’espace, du livre, des filtres, de la date et de la langue. Utilisez un seul chargeur par espace de clés. Un simple identifiant numérique ne suffit que pour l’exemple public.
- Des clés égales partagent une lecture en attente. Chaque écran possède l’état de son résultat. Quand le dernier écran en attente disparaît, le travail est abandonné. Les échecs ne sont jamais mis en cache. `fetch(key, loader)` est la forme ponctuelle. `peek(&key)` lit une valeur fraîche sans s’abonner.
- L’expiration concerne les lectures suivantes. `refresh_on_focus` cherche des données périmées quand l’app redevient active, sans minuteur périodique. `query.reload()` et `cache.invalidate(&key)` relancent la lecture pour les écrans montés. `set(key, value)` publie une valeur confirmée. À la déconnexion, videz le cache et, en même temps, changez le compte actif ou démontez ses écrans.
- `optimistic` affiche immédiatement la valeur de remplacement. En cas d’échec ou d’annulation, la dernière valeur confirmée revient, sauf si une opération plus récente l’a remplacée. Mettez en série dans une `task_queue` les écritures qui dépendent l’une de l’autre. Abandonner une requête ne défait pas une modification que le serveur a déjà acceptée.

### Pagination par curseur

Écrivez un chargeur qui prend `Option<Cursor>` et renvoie `Result<QueryPage<Item, Cursor>, E>`. Créez `let pages = pager(api::load_page);` et appelez `pages.load_more()` à la première apparition, puis à la fin de la liste. Lisez `pages.rows()`, `pages.status()` et `pages.has_more()`. Un appel en attente bloque les doublons. Une page en échec garde les éléments précédents et le curseur pour un nouvel essai. À la fin, renvoyez `next: None`. Un curseur répété arrête le chargement. Quand le filtre ou le compte change, appelez `pages.reset()`, puis rechargez la première page.

## WebSocket

Activez `websocket`. L’abonnement natif suivant accepte une chaîne JSON par trame. L’écran fournit un callback qui appartient à l’écran ou au composant de l’abonnement.

%%code 5%%

Démarrez une seule fois dans le propriétaire, par exemple avec `task(api::watch_titles(callback(move |event| latest.set(Some(event)))));`. `Callback::forward` est une fonction native. Elle libère le flux quand ce propriétaire disparaît ou que le code invité est remplacé. Dans le navigateur, lisez le flux dans une tâche asynchrone de l’écran avec `futures_util::StreamExt`, et épinglez-le (pin) avant d’appeler `next().await`. Utilisez `socket.frames()` pour du texte simple ou des données binaires. Un flux garde son socket en vie.

- `connect().await` attend la première négociation et renvoie l’erreur initiale. `start()` renvoie aussitôt un handle. Cloner le handle partage la connexion. Démarrer deux fois ouvre deux connexions.
- `states()` donne l’état actuel puis les changements. Des mises à jour rapides peuvent être regroupées. `state()` lit un instantané. Utilisez `set_active(false)` pour mettre en pause et `set_active(true)` pour reprendre. `close()` est définitif.
- La reconnexion est facultative. Un échec passager est signalé aux abonnés avant le nouvel essai. Après une reconnexion, rétablissez les abonnements de l’application et resynchronisez. Une fermeture normale avec le code 1000 est définitive.
- `send(&message)` encode du JSON. `send_text` et `send_bytes` envoient des trames. Une écriture réussie signifie que le transport l’a acceptée. C’est au serveur de définir des accusés de réception. Une écriture sans connexion échoue et n’est jamais rejouée après la reconnexion.
- Par défaut : 10 secondes pour la négociation ou l’écriture, 1 Mio par message et une file de 32. Réglez `timeout`, `max_message_bytes` ou `capacity` avant de démarrer. Traitez `QueueFull`, `Lagged(n)`, `Decode` et `TooLarge`. Resynchronisez un consommateur en retard.

## gRPC

Activez `grpc` et gardez le code tonic 0.14 généré dans votre crate de protocole. RNKit fournit le transport. Les définitions de services, l’authentification, les métadonnées, la compression et la reprise des flux restent à la charge de l’application. Avec le service de santé généré de `tonic-health = "0.14"` dans les dépendances de l’hôte, une requête unaire s’écrit par exemple ainsi.

%%code 6%%

Dans une vraie app, prenez une origine configurée. Réutilisez un même `GrpcClient` pour des appels répétés : ses clones partagent le canal natif. Si plusieurs fenêtres utilisent le même serveur, initialisez-le dans un service. `GrpcEndpoint::new(origin)` ajoute `connect_timeout(seconds)`, `keep_alive(interval_seconds, timeout_seconds)` et `keep_alive_while_idle(bool)` avant `connect_lazy()`. La connexion ne s’établit qu’au premier besoin. Une origine doit être en HTTP(S), sans chemin, requête ni identifiants.

Sur les hôtes natifs, les clients générés utilisent HTTP/2. La fonction unaire joint un délai gRPC. Pour un long flux, choisissez une autre règle d’annulation. Convertissez les messages générés en valeurs sérialisables de l’app avant de les envoyer à un écran. Arrêtez le lecteur quand son propriétaire disparaît. Un statut qui franchit la frontière de l’API devient `GrpcError::Status(code)`.

Sur le web, dirigez le client vers un [endpoint ou un proxy gRPC-Web](https://github.com/grpc/grpc-web). Autorisez dans CORS les en-têtes de requête et de réponse nécessaires. Utilisez des appels unaires ou le flux serveur que cet endpoint prend en charge. Le keepalive HTTP/2 natif et l’accès brut à `channel()` n’existent qu’en natif. Testez le vrai mode de flux du serveur et la mise en tampon du proxy.

## DevTools

Dans un hôte de débogage, les clients enregistrent leur activité automatiquement. Démarrez `rnkit dev` et ouvrez **Network** dans [DevTools](../devtools.md). La fonctionnalité `network` ne sert qu’à lire ou à effacer les enregistrements directement par la façade.

%%code 7%%

L’enregistreur garde au plus 256 événements récents par processus : l’opération, le protocole, la durée, le nombre d’octets observés, l’issue et, s’il existe, le statut. Un `label` statique peut distinguer des opérations HTTP. Choisissez des noms courts, sans information sur le compte. gRPC donne le nom de la méthode. Les URL, les en-têtes, les corps de requête et de réponse, les raisons de fermeture et les erreurs en texte libre sont exclus. Les autres journaux de votre application sont indépendants.

Pour vos propres outils, appelez `rust_native::network_events(after, limit)` en partant de zéro. Parcourez les pages avec `next`, puis interrogez à partir de `cursor`. `dropped` compte les entrées écrasées. `clear_network_events()` vide le tampon du processus. Les profils release, sans assertions de débogage, ne gardent rien. La VM d’écran n’enregistre jamais elle-même le trafic de l’hôte. L’outil MCP `rnkit_network` renvoie les 32 derniers événements.

## Avant de distribuer

Testez une requête en échec, l’expiration, l’annulation par la navigation, des lectures simultanées, la reconnexion et une déconnexion du compte pendant un renouvellement. Vérifiez qu’une reconnexion ne remplace pas de vues sans rapport. Testez les endpoints natifs et web que vous distribuez. Assurez-vous que le profil release désactive les assertions de débogage. Gardez la CLI, l’app installée et le lockfile sur la même [ligne de versions](../start/upgrade.md).
