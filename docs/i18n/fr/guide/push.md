<!-- english: 6a80d11d9462 -->
# Notifications push

Votre serveur envoie un message par le service de chaque plateforme, et un appui dessus ouvre un écran de l’app. Le paquet `rnkit-push` obtient le jeton dont votre serveur a besoin, signale les messages pendant que l’app tourne et lui remet le lien d’un message touché comme n’importe quel autre lien.

| Plateforme | Service | Ce que contient le jeton |
| --- | --- | --- |
| iOS, macOS | Apple Push Notification service | Un jeton d’appareil, et s’il appartient au bac à sable |
| Android | Firebase Cloud Messaging | L’identifiant d’installation Firebase |
| Windows | Windows Push Notification Services | Une adresse de canal. Seulement pour un MSIX avec une identité du Partner Center |
| Web | Web Push | Un abonnement du navigateur |

Une notification que l’appareil programme lui-même ne demande aucun paquet. Voir [`device::Notice`](./device.md).

## Mise en place

%%code 1%%

- **iOS** : `push = true` ajoute la capacité push. Activez Push Notifications pour l’identifiant dans le portail développeur d’Apple, et créez une clé APNs avec laquelle votre serveur signera. `rnkit build ios --signed` pour l’App Store, en ad hoc ou en entreprise utilise le service de production. Tous les autres builds utilisent le bac à sable. Pour choisir vous-même, définissez `"aps-environment"` sous `[package.metadata.rnkit.ios.entitlements]`.
- **macOS** : macOS ne démarre pas une app qui revendique le push sans profil. Les builds de développement répondent donc par une erreur d’Apple. Pour `rnkit build macos --signed`, créez un profil Developer ID avec les notifications push et mettez `profile = "Notes.provisionprofile"` sous `[package.metadata.rnkit.macos]`.
- **Android** : ajoutez une app avec votre identifiant dans la console Firebase et téléchargez `google-services.json`. Le build y lit l’entrée qui porte l’identifiant de l’app : un seul fichier sert donc à tous les [environnements](../start/settings.md) que vous y avez ajoutés. Les appareils ont besoin des services Google Play.
- **Windows** : réservez l’app dans le Partner Center et définissez `identity`, `publisher` et `publisher_name` sous `[package.metadata.rnkit.windows]`. Un build qui ne vient pas d’un MSIX avec cette identité répond `PushError::Unsupported`. Microsoft décrit ce canal pour les apps UWP et recommande aux apps de bureau le gestionnaire de notifications du Windows App SDK. Celui-ci ne fonctionne pas dans toutes les apps autonomes, or c’est ce que le kit construit.
- **Web** : créez une paire de clés VAPID avec votre bibliothèque Web Push et mettez la clé publique dans `PUSH_WEB_KEY`. La clé privée reste sur votre serveur. Le push exige `https`, ou `localhost`. Sur un iPhone, l’utilisateur doit d’abord ajouter l’app à l’écran d’accueil.

## Obtenir le jeton

%%code 2%%

`register` demande l’autorisation : la première fois, appelez-la donc depuis un bouton. Ensuite, appelez-la à chaque démarrage et renvoyez le jeton à votre serveur, car un service peut le remplacer. `Token` se sérialise en JSON avec le nom de son service :

%%code 3%%

`unregister` arrête les messages vers cet appareil, par exemple après une déconnexion. `show_while_open(false)` cache les messages pendant que l’app est ouverte et se contente de les signaler, par exemple pour la conversation affichée. Un navigateur les affiche dans tous les cas.

## Envoyer un message

Mettez l’adresse d’un écran dans `link`. Un appui y ouvre l’app, par [`on_open_url` et les routes](./navigation.md) qui servent aux autres liens. Utilisez l’un des `schemes` ou des `domains` de l’app.

**APNs** : envoyez à `api.push.apple.com`, ou à `api.sandbox.push.apple.com` quand `sandbox` est vrai. Le topic est l’identifiant de l’app. `link` se place à côté de `aps`.

%%code 4%%

**FCM** : utilisez l’API HTTP v1, avec l’identifiant d’installation dans `fid`. N’envoyez que `data`. L’app affiche alors elle-même le message, avec sa propre icône, de la même façon qu’elle soit ouverte ou fermée.

%%code 5%%

Avec une partie `notification`, c’est Firebase qui affiche le message d’une app fermée. Le lien de `data` fonctionne toujours. Mettez `android.notification.icon` à `rnkit_notification` pour l’icône monochrome de l’app.

**WNS** : envoyez le toast au canal avec l’en-tête `X-WNS-Type: wns/toast`. Windows ouvre lui-même le lien, qui doit donc utiliser l’un des `schemes` de l’app.

%%code 6%%

**Web Push** : chiffrez ce JSON avec votre bibliothèque. `link` est une adresse du même site. `tag` remplace un message précédent qui a le même tag.

%%code 7%%

Tout autre texte placé à côté de `link` chez Apple et Android, ou sous `data` sur le web, arrive dans `message.data`. Le service qui transporte un titre et un corps peut les lire : n’y mettez rien qui doive rester privé.

## Ce qui n’est pas inclus

- Les messages qui réveillent une app fermée sans rien afficher. Android n’exécute aucun code Rust de votre app pour un message reçu pendant qu’elle est fermée.
- Les images, les boutons et les réponses dans une notification.
- `Event::Message` pour un message que le système a affiché pendant que l’app était en arrière-plan.
