<!-- english: d5d0882bd968 -->
# Multijoueur

%%code 1%%

Cette commande démarre un serveur et deux fenêtres sur votre ordinateur. Déplacez-vous dans l’une et observez l’autre.

## Qui décide

C’est le serveur qui fait foi. Le client affiche vos mouvements immédiatement, puis se corrige si le serveur n’est pas d’accord. Les autres joueurs apparaissent avec un léger retard, pour que leurs mouvements restent fluides.

| Fichier | Ce qu’il contient |
| --- | --- |
| `rules/src/lib.rs` | Les règles. Le serveur et les clients exécutent le même code. |
| `server/src/main.rs` | Qui peut entrer, ce que chaque joueur peut voir, ce qui est sauvegardé |
| `src/multiplayer.rs` | La connexion, et la façon d’afficher les autres |

Modifiez `Position::apply` dans les règles pour changer la façon de se déplacer. Côté serveur, ne mettez pas dans `view` ce qu’un joueur ne doit pas voir, comme un adversaire derrière un mur. Un client ne peut pas afficher ce qu’il n’a jamais reçu.

## Simuler une mauvaise connexion

%%code 2%%

La première commande perd et retarde des paquets, la seconde coupe brièvement la connexion. Toutes deux font jouer deux clients sans fenêtre et comparent ce qu’ils voient.

## Par Internet

%%code 3%%

Le serveur affiche une empreinte, ainsi que la commande à lancer sur l’autre ordinateur. Les connexions utilisent QUIC avec TLS 1.3, donc tout est chiffré. Pour être joint de l’extérieur, le serveur a besoin d’une adresse publique ou du port UDP 7777 ouvert. Les joueurs ne peuvent pas se connecter directement entre eux.

`server/data` contient la clé secrète et toutes les sauvegardes. Gardez-en une copie, et ne la mettez pas dans un dépôt public. Si la clé est perdue, les jeux publiés ne trouvent plus leur serveur.

| Qui est-ce ? | Pour | À utiliser |
| --- | --- | --- |
| L’appareil | Les petits jeux sans compte | `Gate::devices()`, comme dans un nouveau projet |
| Un ticket | Les jeux qui ont leur propre connexion | Votre serveur de connexion l’émet avec `TicketKey::issue` |
| Un jeton existant | Les services qui en ont un | `Gate::default().check_with(..)` |

Ne mettez jamais le secret d’une `TicketKey` dans le jeu.

Un joueur qui perd la connexion garde sa place pendant 20 secondes et la retrouve sans rien faire. Une connexion qui envoie trop de données est coupée, et une seule adresse ne peut pas prendre toutes les places de la file d’attente de connexion. Réglez `OnlineConfig::places` pour un serveur ouvert avec des clés d’appareil.

## Combien de joueurs

Lors d’un test sur un réseau domestique, 256 joueurs se sont déplacés à 60 pas de simulation par seconde sur un Mac mini avec M4 pendant 20 secondes. Personne n’a été déconnecté. Un pas a pris 1,35 ms au 99e centile. Les règles se limitaient au déplacement : mesurez donc votre propre jeu.

%%code 4%%

Le moteur n’a pas encore été testé sur Internet avec un grand nombre de joueurs, et personne en dehors du projet n’en a audité la sécurité. Prévoyez les deux avant un lancement d’envergure.
