<!-- english: 81c4fc80910a -->
# Publier une app

Signez une app pour un store ou pour d’autres ordinateurs, et vérifiez-la avant l’envoi.

## Vérifier d’abord

%%code 1%%

La commande nomme ce qu’un store refuserait ou ce que les utilisateurs remarqueraient : l’identifiant du projet de départ, l’icône du kit, une clé manquante ou une variable qui pointe vers votre propre ordinateur. Une ligne avec `!` est un conseil, une ligne avec `✗` bloque la publication. Tant qu’il en reste une, la commande se termine par une erreur.

Indiquez l’environnement que vous publiez : `rnkit doctor ios --release --env staging`.

## Augmenter la version

%%code 2%%

`version` est ce que voient les utilisateurs. `build` compte les envois, et un store n’accepte chaque numéro qu’une fois. Voir [Réglages de l’app](settings.md#identifier-and-version).

## Signer

%%code 3%%

Sans `--signed`, le résultat reste non signé, comme avant.

### iOS

%%code 4%%

Xcode signe l’app et crée au besoin le certificat ou le profil manquant. Connectez-vous une fois dans Xcode, sous Settings, Accounts. Sur un serveur, donnez-lui plutôt une clé d’App Store Connect :

| Variable | Valeur |
| --- | --- |
| `RNKIT_APPLE_KEY` | Chemin du fichier `.p8` |
| `RNKIT_APPLE_KEY_ID` | Identifiant de la clé |
| `RNKIT_APPLE_KEY_ISSUER` | Émetteur de la clé |

Envoyez le `.ipa` avec [Transporter](https://apps.apple.com/app/transporter/id1450874784). RNKit n’envoie rien.

Chaque build iOS contient un [manifeste de confidentialité](https://developer.apple.com/documentation/bundleresources/privacy-manifest-files) avec les fonctions système que le kit utilise. Ajoutez-y ce que votre app collecte, avec les noms d’Apple :

%%code 5%%

Un `PrivacyInfo.xcprivacy` dans le projet Xcode de l’hôte remplace celui qui est généré.

### Android

Créez la clé d’envoi une seule fois et gardez-en une copie. Google Play n’accepte les envois suivants qu’avec la même clé.

%%code 6%%

%%code 7%%

Le mot de passe ne va jamais dans un fichier. Définissez `RNKIT_ANDROID_STORE_PASSWORD`, et `RNKIT_ANDROID_KEY_PASSWORD` si la clé a le sien. Un hôte qui définit lui-même `signingConfig` fonctionne aussi : laissez alors la table de côté. Dans les deux cas, RNKit vérifie la signature du résultat.

### macOS

Pour une app distribuée hors de l’App Store, nommez un certificat Developer ID donné par `security find-identity -v -p codesigning` :

%%code 8%%

Apple doit aussi contrôler l’app, sinon macOS met les utilisateurs en garde. Enregistrez le compte avec `xcrun notarytool store-credentials notes`, puis construisez avec `RNKIT_NOTARY_PROFILE=notes`. RNKit attend la réponse et la joint à l’app.

### Windows

%%code 9%%

Le Partner Center affiche ces trois valeurs. Le Microsoft Store signe lui-même le paquet : un MSIX non signé y suffit. Pour les autres téléchargements, mettez dans `RNKIT_WINDOWS_CERTIFICATE` un fichier `.pfx` dont le sujet est le `publisher`, et dans `RNKIT_WINDOWS_CERTIFICATE_PASSWORD` son mot de passe.

## Garder les symboles

Pour chaque version publiée, copiez le dSYM d’iOS, le `mapping.txt` d’Android et la bibliothèque non allégée de ses symboles. Sans eux, un [rapport de plantage](../guide/crashes.md) est difficile à lire.
