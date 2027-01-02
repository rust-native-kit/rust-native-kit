<!-- english: 854105088990 -->
# DevTools

Observez l’app en cours d’exécution, trouvez le code derrière chaque vue et confiez des changements à un assistant IA.

Appuyez sur `d` dans le terminal de `rnkit dev`, ou lancez `rnkit devtools` dans la même app depuis un autre terminal. DevTools s’ouvre dans un navigateur et suit l’app sur toutes les plateformes, y compris sur un vrai téléphone.

## Choisir une vue

Passez la souris sur l’image de l’app et cliquez. Un cadre montre la taille de la vue et sa distance à ce qui l’entoure. Les marges intérieures sont en vert et les espacements en violet. Double-cliquez pour zoomer, et appuyez sur `0` pour revoir tout l’écran.

Le côté droit affiche :

- **Size and padding** : la taille et les marges, sous forme de boîte.
- **Look** : les couleurs, les coins, la bordure, la police. Cliquez sur une couleur pour la copier en Rust.
- **State it follows** : l’état suivi. Pointez un nom pour voir toutes les vues qui suivent le même état.
- **Code** : la ligne qui a créé la vue.
- **Press** : exécute l’action d’un bouton dans l’app.

Le côté gauche liste ce qui est à l’écran. Les lignes et colonnes qui ne contiennent qu’une vue restent cachées tant que vous n’activez pas **Show layout wrappers**.

## Réseau

Ouvrez **Network** pour suivre les [clients RNKit](./guide/networking.md). Chaque ligne est une tentative HTTP terminée, un événement de socket, un message gRPC ou un appel terminé. Les lignes d’un même flux partagent un identifiant d’appel. Choisissez un protocole, n’affichez que les problèmes, ou mettez la vue en pause pendant que vous comparez des requêtes. À la reprise, elle rattrape le tampon du processus. **Clear view** efface les lignes de ce panneau, sans toucher à l’application ni aux autres inspecteurs.

L’hôte enregistre au plus 256 événements. Les nombres d’octets décrivent les données utiles vues par le client. Un délai dépassé, une annulation ou un statut d’échec peut avoir zéro octet. Pour comprendre des lectures répétées après une navigation, suivez chaque tentative. Le libellé est un nom d’opération constant : n’y mettez aucune donnée personnelle. L’enregistreur exclut les URL, les en-têtes, les identifiants, les corps et les détails d’erreur en texte libre. Il ne voit pas les appels faits en dehors de ces clients. Les builds sans assertions de débogage n’enregistrent rien.

Les mêmes événements sont disponibles par `rnkit inspect --target web network
--json` ou par l’outil MCP `rnkit_network`, qui renvoie au plus les 32 derniers.

## Rejouer un appui

Appuyez sur quelque chose dans l’app : l’appui apparaît sous **Recent presses**. Cliquez dessus pour voir l’écran avant et après, avec un éclair sur chaque vue modifiée, et pour lire combien de propriétés ont été mises à jour et combien de vues recréées.

## Voir les couches

Appuyez sur `L` pour éclater l’écran en couches, et faites glisser pour le tourner. Vous voyez ce qui se trouve au-dessus de quoi.

## Transmettre à une IA

Choisissez une vue, écrivez ce qui doit changer et appuyez sur Entrée. Un numéro marque l’endroit. Ajoutez autant de notes que vous voulez. **Copy for AI** les copie avec l’emplacement dans le code, les valeurs actuelles et l’état derrière chaque vue.

Un assistant [relié à l’app](start/ai.md) lit les notes lui-même. Dites-lui : « regarde mes notes ».

## Touches

| Touche | Ce qu’elle fait |
| --- | --- |
| Flèches | Se déplacer dans la liste |
| `Esc` | Choisir ce qui entoure la vue |
| `F` | Zoomer sur la vue |
| `0` | Afficher tout l’écran |
| `L`, `V` | Les couches, et retour à l’écran |
| `N` | Écrire une note |
| `/` | Chercher une vue |

## Lire les données brutes

%%code 1%%

Pour une seule instance, utilisez les identifiants d’exécution, de fenêtre et de vue de la session en cours.

%%code 2%%

Un seul enregistrement peut être actif par runtime. Les limites normales sont de 2 048 événements et 15 secondes, et les limites maximales de 8 192 événements et 60 secondes. Les événements les plus anciens sont évincés en premier. `dropped` compte tous ceux qui l’ont été. Un `gap` non vide compte ceux qui ont été perdus depuis le curseur demandé. Un nouvel enregistrement efface le précédent.

### Suivre un écran pendant une reconnexion

Notez avec `rnkit look` le conteneur défilant, le champ qui a le focus et un bouton voisin. Interrompez le serveur de test en laissant cet écran ouvert, et suivez les tentatives de connexion dans Network. Rétablissez le serveur, puis comparez les mêmes contrôles dans la même exécution. Un nouvel identifiant de conteneur peut expliquer une position de défilement perdue. Avant de remplacer toute une page en réponse à un changement de statut, cherchez quelle entrée de `switch_view` a changé.

Dans la VM de rechargement à chaud, l’horloge de la trace d’écran indique pour l’instant zéro. Utilisez les numéros d’ordre et les comptes des événements pour vérifier les créations et les retraits. Arrêtez explicitement un profilage en cours avec `rnkit inspect stop`. Mesurez la latence de l’écran dans un build natif. Les durées réseau utilisent l’horloge de l’hôte du client et ne dépendent pas de cette trace.

## Intégration dans un éditeur

Lancez `rnkit inspect rpc --target web` depuis le projet et échangez des requêtes [JSON-RPC 2.0](https://www.jsonrpc.org/specification) en UTF-8 par l’entrée et la sortie standard. Écrivez un objet par ligne, avec pour identifiant une chaîne ou un entier non signé, et des paramètres nommés. Le pont traite les requêtes une par une, dans l’ordre. Il ignore les notifications et n’accepte pas les lots. Limitez une requête de diagnostic à 8 Kio et sa réponse à 512 Kio.

%%code 3%%

Utilisez le `result.run` renvoyé dans tous les appels suivants. La version 3 du protocole a ces méthodes.

| Méthode | Paramètres obligatoires | Paramètres facultatifs |
| --- | --- | --- |
| `session.open` | aucun | aucun |
| `window.list` | run | after, limit |
| `tree.snapshot` | run, window | after, limit, revision |
| `view.inspect` | run, window, view | aucun |
| `state.dependencies` | run, window, view | aucun |
| `profile.start` | run | duration_ms, capacity |
| `profile.stop` | run | aucun |
| `trace.since` | run | after, limit |
| `network.since` | run | after, limit |
| `screen.read` | run, window | after, limit, revision |
| `screen.image` | run, window | aucun |
| `input.press` | run, window, view | aucun |
| `input.edit` | run, window, view, text | aucun |
| `input.adjust` | run, window, view, value | aucun |

Demandez des pages de 1 à 128 éléments. Si `next` n’est pas nul, passez-le comme `after` de la page suivante. Pour un arbre, passez aussi la révision de la première réponse. Sur `STALE_SNAPSHOT`, jetez les pages partielles. Sur `STALE_VIEW` ou `STALE_WINDOW`, actualisez la fenêtre ou l’instance concernée. Sur `STALE_RUN`, recommencez avec `session.open`. Un rapport de dépendances contient les totaux et au plus 128 liaisons et 512 arêtes. Vérifiez les totaux avant de conclure que toutes les lectures sont listées. `screen.image` peut répondre `IMAGE_PENDING` pendant qu’une plateforme dessine encore : redemandez un instant plus tard. Windows répond `IMAGE_UNSUPPORTED`. Voir les [types échangés](../crates/rnkit-inspect-protocol/src/lib.rs) et le [test du client](../tools/rnkit/check-stdio.cjs).

Avec `network.since`, lisez `result.page.events`. Passez `result.page.next` comme `after` tant qu’il reste des pages, puis `result.page.cursor` à l’interrogation suivante. `dropped` compte les événements évincés du tampon limité. À chaque nouvelle exécution, repartez de zéro. Le tampon réseau est indépendant du profileur et ne demande aucun appel à `profile.start`.

## Accès local

DevTools et l’aperçu web n’écoutent que sur cet ordinateur. Le [transport vers un iPhone jumelé](sdk.md#choose-a-development-device) utilise le tunnel de développement privé. L’adresse contient la clé d’une session : ne la partagez pas, et n’ouvrez pas le port par un tunnel public.

DevTools, `rnkit look` et les outils d’IA montrent ce que montre l’app : les textes, les images et ce que vous avez tapé dans un champ. Utilisez des données de test quand vous partagez votre écran ou laissez un assistant lire l’app. `rnkit build` et `rnkit run` ne contiennent rien de tout cela.

## Reproduire la mesure du runtime

Depuis la copie du framework, utilisez le même optimiseur et les mêmes assertions pour les deux comparaisons instrumentées.

%%code 4%%

Le [benchmark](../crates/rust-native-kit/examples/inspection_cost.rs) utilise un moteur de rendu qui n’affiche rien, deux écritures d’état par appui, un seul texte et le même arbre monté. Il donne la médiane et le p95 sur des lots de 1 000 appuis, avec l’enregistreur inactif, actif et arrêté. Ces chiffres excluent le transport, la mise en page et le dessin de l’interface.

## Comprendre une reconstruction native

Un import privé et nommé, comme `use rust_native::fit_box;`, peut rester dans une mise à jour d’écran si seuls des constructeurs d’écrans et de composants l’utilisent. Par prudence, la clé native prend en compte les fonctions auxiliaires partagées, les réexportations, les imports avec joker, les résolutions de traits possibles et les modules aux dépendances enfants non résolues. La CLI regroupe les enregistrements rapprochés avant de reconstruire et nomme, quand elle le peut, la déclaration et la ligne modifiées. Une mise à jour d’écran garde le processus. Un lancement natif en démarre un nouveau. S’il manque l’accusé de réception d’un code invité local, ramenez l’app au premier plan et appuyez sur `r` pour envoyer le code invité complet, ou sur `R` pour redémarrer.
