<!-- english: d77e4cacef45 -->
# Achats intégrés

Le paquet `rnkit-store` vend des produits et des abonnements par le store de la plateforme : StoreKit 2 sous iOS et macOS, Google Play Billing sous Android et le Microsoft Store sous Windows. Le web n’a pas de store de ce genre : chaque appel y répond `StoreError::Unsupported`. C’est aussi le cas avant macOS 12.

## Mise en place

%%code 1%%

Créez les produits dans App Store Connect, la Play Console et le Partner Center. Signez-y d’abord les contrats pour apps payantes, sinon les stores ne renvoient aucun produit.

- **iOS, macOS** : activez In-App Purchase pour l’identifiant. Testez avec un compte sandbox ou TestFlight.
- **Android** : envoyez une fois un build signé sur un canal de test, et ajoutez-vous comme testeur de licence. Le paquet apporte l’autorisation de facturation.
- **Windows** : l’app doit venir du store sous forme de MSIX. Nommez les produits par leur Store ID.

## Afficher des produits et en acheter un

%%code 2%%

Affichez `product.price` tel quel : le store a déjà choisi la devise. Sur Google Play, un abonnement peut avoir plusieurs forfaits de base, qui se trouvent dans `product.offers`. Passez le jeton de l’un d’eux à `Order::offer`.

`account` rattache l’achat à un compte de votre service. Utilisez un UUID aléatoire que votre serveur garde pour ce compte. Apple n’accepte rien d’autre.

## Être prévenu des autres achats

Les renouvellements, les achats faits sur un autre appareil et les paiements restés en suspens arrivent plus tard. Écoutez-les dès le premier écran de l’app :

%%code 3%%

Un même achat peut arriver plusieurs fois, y compris après que `purchase` l’a renvoyé. Votre serveur doit traiter la seconde fois comme un non-événement.

## Terminer chaque achat

Appelez `finish` quand l’utilisateur a reçu ce qu’il a payé, et `consume` pour ce qui s’épuise, comme des pièces. Sans l’un ou l’autre, Google Play rembourse au bout de trois jours. D’ici là, l’achat revient à chaque démarrage par `listen` et `purchases` : un plantage entre-temps ne fait donc rien perdre.

`purchases` renvoie ce que l’utilisateur possède actuellement. Ajoutez à l’app un bouton « Restaurer les achats » qui appelle `restore`. Apple l’exige et affiche une connexion.

## Vérifier la preuve sur votre serveur

Une app peut être modifiée sur l’appareil de la personne qui l’utilise. La réponse du store dans l’app suffit pour dessiner un écran, pas pour donner ce qui vous coûte de l’argent. Envoyez `purchase.proof` à votre serveur et laissez-le décider :

| `store` | Ce que fait le serveur |
| --- | --- |
| `app_store` | Vérifie la signature de `jws` jusqu’au certificat racine d’Apple, avec l’App Store Server Library d’Apple. Compare l’identifiant de bundle, le produit et `appAccountToken` |
| `google_play` | Interroge la Google Play Developer API sur `token`, et compare le produit et le compte. `signature` signe `purchase` avec la clé de votre app |
| Microsoft | L’achat ne contient pas de preuve. Passez un ticket de votre serveur à `microsoft_store_key` et interrogez le Microsoft Store avec la clé renvoyée |

Mémorisez chaque transaction, pour qu’une même preuve ne débloque pas deux comptes. Un abonnement peut aussi se terminer, être remboursé ou entrer en période de grâce pendant que l’app est fermée. Abonnez votre serveur aux App Store Server Notifications et aux notifications en temps réel de Google Play.

## Ce qui n’est pas inclus

Le passage d’un abonnement à un autre sur Google Play, les offres promotionnelles signées par un serveur, les demandes de remboursement et les paiements hors des stores.
