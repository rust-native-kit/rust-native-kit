<!-- english: 4e8a1adcf347 -->
# Multijoueur

Écrivez le serveur dans le langage de votre choix. Le moteur s’occupe du côté du jeu : parler au serveur, afficher les autres et montrer vos propres mouvements sans attendre. Chaque partie s’utilise seule, et aucune n’impose la forme de vos messages.

%%code 1%%

## Se connecter

%%code 2%%

| | Livraison | Chiffré |
| --- | --- | --- |
| `Link::websocket` | Tout, dans l’ordre | Oui |
| `Link::udp` | Rapide. Certains se perdent ou arrivent dans le désordre. | Non |
| `Link::quic` | Rapide et chiffré. Certains se perdent ou arrivent dans le désordre. | Oui |
| `Link::open` | Comme vous l’écrivez, avec gRPC ou toute bibliothèque fondée sur Tokio | Comme vous l’écrivez |

`Link::quic(Quic::new("play.example.com:7000"))` demande `rnkit game add --quic` et un serveur avec un certificat, comme un site web. Chaque message est un datagramme QUIC, et la plupart des langages ont une bibliothèque pour cela. Le serveur doit utiliser le même nom de protocole : `rnkit-game`, sauf si vous en choisissez un avec `.protocol(...)`. Pour un serveur sur votre propre ordinateur, passez son certificat à `.trust(...)`.

Une connexion coupée se rétablit d’elle-même. `Open` arrive à chaque fois : profitez-en pour redire qui vous êtes. Ce qui est envoyé avant `Open` est perdu.

## Afficher les autres

`Peers` sait qui est là et attribue une place à chacun. Placez dans la scène un objet par place. Même avec 20 nouvelles par seconde, l’intervalle est comblé et s’affiche avec un dixième de seconde de retard.

%%code 3%%

`Vec3` n’est qu’un exemple. Gardez ce que votre serveur envoie et dites comment deux valeurs se mélangent.

## Montrer vos mouvements aussitôt

`Predicted` applique l’entrée immédiatement et lui donne un numéro. Envoyez les deux. Le serveur répond avec son état et le numéro de la dernière entrée qu’il contient. Celles qu’il n’a pas encore vues sont réappliquées par-dessus : une correction ne fait rien perdre.

%%code 4%%

On commence par `Predicted::new(Vec2::ZERO, walk)`. Si chacun décide de sa propre position, vous n’en avez pas besoin : envoyez la vôtre et affichez les autres.

## Faire calculer la même partie à tous

Pour un combat, une course ou un jeu de balle à peu de joueurs, n’envoyez que les entrées. `Together` calcule toute la partie sur chaque appareil. Tant que l’entrée d’un autre n’est pas arrivée, il suppose que la dernière continue. Si c’était autre chose, il revient à ce tick et recalcule à partir de là, avant l’image suivante. Personne n’attend un serveur, et tous finissent avec le même état.

%%code 5%%

On commence par `Together::new(me, 2, [0, 0], fight).delay(2)`. Le serveur transmet seulement les messages et n’a pas besoin de connaître les règles.

- `settled` est le dernier état qui ne peut plus changer. Décidez-y qui a gagné et jouez-y les sons qui doivent être exacts.
- Le même état et les mêmes entrées doivent donner le même résultat sur chaque appareil. N’utilisez ni horloge ni nombres aléatoires extérieurs à l’état. Les nombres décimaux peuvent varier selon le type d’ordinateur : calculez en entiers quand un téléphone joue contre un PC.
- L’état est copié à chaque tick, gardez-le donc petit. Avec beaucoup de joueurs ou un grand monde, envoyez plutôt les positions.

## Ce qui doit arriver

En UDP, ou quand la connexion se coupe puis revient, `Sent` garde chaque message jusqu’à ce que l’autre côté l’ait reçu. `Received` remet chaque message une seule fois, dans l’ordre. Le serveur n’a besoin que des numéros.

%%code 6%%

`Newest` sert au cas inverse : il ignore ce qui arrive après plus récent.

## À retenir

- Vérifiez sur le serveur ce qu’un joueur a le droit de faire. Un jeu modifié peut envoyer n’importe quoi.
- Une question qui n’attend qu’une réponse n’a pas besoin de connexion. [`Later`](./code.md) interroge un serveur en HTTP ou gRPC pendant que le jeu continue.
- Utilisez `wss://` dès qu’il y a des noms ou des mots de passe.
