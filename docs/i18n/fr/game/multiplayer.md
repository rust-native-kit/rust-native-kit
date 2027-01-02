<!-- english: d428f4f96ee7 -->
# Multijoueur

Écrivez le serveur dans le langage de votre choix. Le moteur s’occupe du côté du jeu : parler au serveur, afficher les autres et montrer vos propres mouvements sans attendre. Chaque partie s’utilise seule, et aucune n’impose la forme de vos messages.

%%code 1%%

## Se connecter

%%code 2%%

| | Livraison | Chiffré |
| --- | --- | --- |
| `Link::websocket` | Tout, dans l’ordre | Oui |
| `Link::udp` | Rapide. Certains se perdent ou arrivent dans le désordre. | Non |
| `Link::open` | Comme vous l’écrivez, avec gRPC ou toute bibliothèque fondée sur Tokio | Comme vous l’écrivez |

Une connexion coupée se rétablit d’elle-même. `Open` arrive à chaque fois : profitez-en pour redire qui vous êtes. Ce qui est envoyé avant `Open` est perdu.

## Afficher les autres

`Peers` sait qui est là et attribue une place à chacun. Placez dans la scène un objet par place. Même avec 20 nouvelles par seconde, l’intervalle est comblé et s’affiche avec un dixième de seconde de retard.

%%code 3%%

`Vec3` n’est qu’un exemple. Gardez ce que votre serveur envoie et dites comment deux valeurs se mélangent.

## Montrer vos mouvements aussitôt

`Predicted` applique l’entrée immédiatement et lui donne un numéro. Envoyez les deux. Le serveur répond avec son état et le numéro de la dernière entrée qu’il contient. Celles qu’il n’a pas encore vues sont réappliquées par-dessus : une correction ne fait rien perdre.

%%code 4%%

On commence par `Predicted::new(Vec2::ZERO, walk)`. Si chacun décide de sa propre position, vous n’en avez pas besoin : envoyez la vôtre et affichez les autres.

## Ce qui doit arriver

En UDP, ou quand la connexion se coupe puis revient, `Sent` garde chaque message jusqu’à ce que l’autre côté l’ait reçu. `Received` remet chaque message une seule fois, dans l’ordre. Le serveur n’a besoin que des numéros.

%%code 5%%

`Newest` sert au cas inverse : il ignore ce qui arrive après plus récent.

## À retenir

- Vérifiez sur le serveur ce qu’un joueur a le droit de faire. Un jeu modifié peut envoyer n’importe quoi.
- Une question qui n’attend qu’une réponse n’a pas besoin de connexion. [`Later`](./code.md) interroge un serveur en HTTP ou gRPC pendant que le jeu continue.
- Utilisez `wss://` dès qu’il y a des noms ou des mots de passe.
