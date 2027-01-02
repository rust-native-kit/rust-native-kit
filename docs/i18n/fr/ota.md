<!-- english: 1396217d5fab -->
# Mises à jour à distance

Corrigez une app publiée sans nouveau build pour le store. L’app télécharge la mise à jour (OTA, over-the-air) en arrière-plan et l’utilise au lancement suivant.

Les mises à jour sont désactivées tant que vous ne les activez pas. Elles sont expérimentales : avant de les distribuer, essayez sur chaque plateforme une mise à jour complète et une mise à jour qui échoue.

Gardez le `Cargo.lock` du build du store avec ses sources. Les premières versions, jusqu’à 0.1.3, utilisaient le format d’écran 4. Les versions 0.1.4 et 0.1.5 sont sorties avec le format 5. Les versions 0.1.6 et 0.1.7 ont utilisé le format 6, pour les tiroirs, les feuilles configurées et les polices d’éditeur. Les versions 0.2 et 0.3 utilisent le format 7, pour les limites natives, les courbes d’animation, la superposition du clavier et les poignées de feuille flottantes. Distribuez un [nouveau build par le store](./start/upgrade#store-builds-and-ota) avant d’envoyer des mises à jour au format 7 : un hôte au format 6 les refuse. Pour un build plus ancien, rétablissez son lockfile avant d’empaqueter un correctif. Une nouvelle résolution des dépendances peut choisir un pont plus récent, même si l’app nomme un ancien kit. Comparez le format réel à la fiche du build du store.

## Ce qu’une mise à jour peut changer

| Dans une mise à jour | Dans un nouveau build du store |
| --- | --- |
| Les écrans, les textes, les couleurs et la mise en page | Les images et les autres fichiers empaquetés |
| Les gestionnaires et le reste de votre code Rust | Les autorisations, les entitlements et le projet natif |
| La navigation entre les écrans | Le code et les paquets natifs, et une nouvelle version du kit |

Une fonction marquée [`#[api]`](/guide/api-functions) appartient au build du store. Une mise à jour peut appeler celles que l’app contient. L’app refuse une mise à jour qui a besoin d’une fonction absente ou modifiée.

Une mise à jour peut aussi changer la mise en page, les entrées et les gestionnaires d’événements d’une [vue de plateforme enregistrée](/native/#hot-reload-for-a-platform-view). `rnkit ota pack` liste les fabriques `#[native_view]` nécessaires avec leurs versions, et peut [les comparer à un build du store](#check-a-store-build). Avant d’afficher le premier écran, l’app vérifie toutes les fabriques importées, même celles d’écrans ultérieurs. Ajouter ou modifier une fabrique native exige un nouveau build du store.

Les mises à jour fonctionnent sous iOS, Android, macOS et Windows. Un site web n’en a pas besoin : publiez-le de nouveau.

L’app du store s’exécute en code machine. Une app mise à jour exécute les nouveaux écrans dans un interpréteur, plus lent pour les calculs lourds. Intégrez le même correctif à votre prochain build du store.

Suivez les règles de chaque store. Apple et Google limitent tous deux ce qu’une app peut changer après son examen.

## Comment ça marche

1. Vous construisez et signez la mise à jour sur votre machine avec `rnkit ota pack`.
2. Vous placez les fichiers sur votre propre serveur HTTPS. RNKit n’exploite aucun service.
3. Après un démarrage, l’app demande à votre serveur s’il existe une version plus récente, vérifie sa signature et l’enregistre.
4. Le lancement suivant l’utilise. Une nouvelle mise à jour est à l’essai jusqu’à ce qu’elle ait tourné dix secondes. Si l’app échoue pendant ce temps, elle revient à la dernière mise à jour qui fonctionnait, ou à la version du store.

Après l’essai, la mise à jour reste. Fermer l’app trop tôt ne la supprime pas.

Un pourcentage de déploiement permet d’envoyer d’abord une mise à jour à une partie de vos utilisateurs.

## Activer les mises à jour dans une version native

Ajoutez les tables suivantes au Cargo.toml de l’app. Utilisez l’identité de votre app et les 64 caractères hexadécimaux affichés par `rnkit ota public` pour la racine hors ligne. N’incluez que des cibles activées pour cette app. Chaque URL désigne un dossier de votre propre serveur HTTPS. Il doit servir directement `latest.json` et `patches/`, sans redirection, identifiants ni chaîne de requête.

%%code 1%%

Lancez `rnkit doctor --target ios` pour vérifier la configuration, puis `rnkit build ios` pour construire cette version. Le build n’active l’interpréteur et le client de mise à jour que pour les cibles release configurées. Android reçoit au besoin l’autorisation INTERNET dans la couche de manifeste générée. Les sessions de développement utilisent leur transport de VM local, et les déploiements web les ressources normales du site. Sans les tables OTA, les contrôles automatiques restent désactivés.

L’hôte natif ouvre son magasin privé hors ligne. Après avoir monté la racine, il programme un callback d’interface au bout de 32 ms. C’est une approximation de la première présentation, qui ne prouve pas l’affichage d’une image physique. Un nouveau correctif doit ensuite tourner sans incident pendant dix secondes après ce callback. Il est alors confirmé, et un correctif confirmé n’est plus remis à l’essai. Une sortie avant la confirmation ressemble à un plantage, même s’il s’agit d’une fermeture rapide mais normale : le lancement suivant essaie donc le correctif une fois de plus. Une deuxième sortie avant la confirmation le rejette. Un échec d’entrée dans la VM monte immédiatement la racine empaquetée et retire la version en échec, même après confirmation. Le lancement suivant peut utiliser le correctif confirmé précédent. Un retour en arrière n’annule pas les changements dans la base de données de l’application.

Après un démarrage natif ou une confirmation réussie, un worker consulte le flux une fois. L’installation garde un numéro de groupe aléatoire de 0 à 99. Un déploiement de 20 couvre les valeurs de 0 à 19. Un déploiement de zéro suspend les nouveaux téléchargements, et les versions déjà préparées ou actives restent en place. Publiez l’artefact signé avant son index. Pour remplacer une mauvaise version, distribuez un numéro de version de code plus élevé. Gardez les graines de signature hors de l’app et hors du flux.

## Vérifier un build du store

Une version native avec OTA, construite par `rnkit build`, écrit une fiche locale des fonctions et des vues de plateforme enregistrées dans l’app. Pour un build iOS pour appareil avec la version de code 100, c’est le fichier `target/rnkit/ota/hosts/ios/100.json`. Un build pour simulateur iOS n’y touche pas. Pour Android, la fiche ne contient que les enregistrements présents dans toutes les ABI configurées.

**Archivez le JSON avec le binaire que vous envoyez au store.** Nettoyer le projet supprime la copie locale, et reconstruire la même cible avec la même version de code peut la remplacer. Le fichier contient la clé publique racine et les clés d’enregistrement complètes. Gardez-le dans un stockage de builds de confiance, hors du flux.

`rnkit ota pack` cherche automatiquement la fiche qui correspond à la cible et au `code_version` empaqueté dans Cargo.toml. La commande vérifie la mise à jour compilée avant de lire la graine de signature ou de créer le dossier de publication. `rnkit ota verify` authentifie le correctif fourni et compare ses imports à la même fiche. Les contrôles couvrent l’identifiant de l’app, la racine publique, la plateforme, l’API de l’hôte, la version de code, les versions du pont et du bytecode, et chaque clé `#[api]` et `#[native_view]` importée. Cela comprend le code Rust partagé couvert par [la clé du paquet](/guide/api-functions#updates-over-the-air). La fiche peut contenir d’autres fonctions que la mise à jour n’appelle jamais.

Pour vérifier des versions archivées dans la CI, passez `--store-build` aux deux commandes. Un chemin explicite remplace la recherche automatique. Répétez l’option pour chaque build qui doit accepter la mise à jour. Avec les fichiers de signature de l’[exemple local](#make-a-local-release-candidate), lancez

%%code 2%%

Un fichier explicite absent, une fiche illisible ou un build incompatible fait échouer la commande. Sans fiche automatique ni chemin explicite, la CLI affiche un avertissement et continue avec les contrôles de signature et de vérification existants. Cela permet de prendre en charge d’anciens SDK et des hôtes personnalisés. Une signature valide ne suffit pas à savoir quelles fonctions natives contient une app installée. L’app vérifie encore la mise à jour sur l’appareil.

## Préparer une version candidate locale

Gardez deux graines Ed25519 distinctes hors de l’arborescence de l’application. Chaque fichier contient exactement 32 octets aléatoires. Sous Unix, n’en donnez l’accès qu’au propriétaire. Gardez la graine racine hors ligne. N’échangez entre l’environnement d’autorité et celui de publication que les clés publiques et le certificat. Les commandes suivantes montrent tout le déroulement pour un test local. Mettez dans `ROOT_FILE` et `SIGNER_FILE` les chemins des graines correspondantes, et prenez un dossier de sortie neuf.

%%code 3%%

Gardez la clé publique racine fixée dans le binaire natif. Pour renouveler la clé, augmentez l’époque du signataire. Utilisez des versions de code croissantes pour l’ensemble des versions natives et des correctifs. Le numéro d’API de l’hôte représente les fonctions natives dont le code invité a besoin. Changer le code natif, les entitlements, les ressources ou l’API de l’hôte exige un nouveau build natif.

Si les métadonnées sont configurées, `pack` et `verify` lisent l’identifiant de l’app, l’API de l’hôte et la racine publique dans Cargo.toml. Les valeurs contradictoires passées en option sont refusées. La vérification porte par défaut sur la version empaquetée. Pour une autre installation, indiquez sa version avec `--installed`.

## Cycle de vie dans un hôte personnalisé

Les hôtes générés s’occupent de ces étapes automatiquement. Dans un hôte personnalisé, mettez en place le même comportement, comme suit.


1. Ajoutez `rnkit-ota` avec la fonctionnalité `host` à la crate de l’hôte natif. Ajoutez `https` pour le client bloquant facultatif. Gardez les outils de signature hors de l’hôte.
2. Construisez `Host` avec l’identifiant de l’app, la cible, l’API de l’hôte, la version de code empaquetée et la clé publique racine fixée, de 32 octets. Appelez `Store::open` avec un dossier privé et persistant, réservé à une application et à une cible. Le magasin gère ses propres fichiers, y compris la suppression des correctifs numérotés devenus inutiles.
3. Sur le thread d’interface, appelez `Store::activate()` une fois avant de monter la première racine. Gardez le `Launch` renvoyé aussi longtemps que la racine. Montez l’app empaquetée comme d’habitude. Si le magasin ne peut pas être ouvert, continuez avec la racine empaquetée. Un correctif qui ne démarre pas peut laisser la place à une image confirmée auparavant ou à l’app empaquetée.
4. Appelez `Launch::first_frame_presented()` après la première image visible. Sur le même thread d’interface, appelez `Launch::confirm()` après dix secondes sans incident. Seul un nouveau correctif en a besoin : `Launch::on_trial()` le dit, et `confirm()` ne fait rien pour un correctif confirmé lors d’un lancement précédent. Si le processus se termine avant la confirmation, le lancement suivant essaie le correctif une fois de plus. La deuxième sortie de ce genre le rejette.
5. Si un événement intégré échoue, utilisez `Launch::reject_failed()` pour enregistrer l’échec, même si la mise à jour était déjà confirmée. Appliquez les commandes de rendu de repli avant d’accepter d’autres entrées.
6. Après le démarrage, lancez `store.check_https(base_url, bucket)` sur un worker, ou utilisez `check_with` pour fournir votre propre téléchargement. Donnez à l’installation un numéro de groupe stable, de 0 à 99. Le client vérifie l’index signé, le déploiement, la cible, la version et le format avant de télécharger un artefact de taille limitée. Le magasin revérifie la signature et l’empreinte de l’image au lancement. L’expiration ne concerne que les nouveaux téléchargements : une installation existante peut donc démarrer hors ligne.

N’utilisez que du code d’application de confiance. Les mises à jour partagent avec la VM l’ABI du code invité et ses limites. Une version doit être testée sur sa vraie cible native. Aucun service de distribution ni aucun déploiement n’est configuré par défaut.

Pour éprouver une version candidate dans le moteur de rendu de test du SDK, utilisez un projet iOS avec la version de code 101, l’API d’hôte 1 et un déploiement actif. Lancez la commande depuis la copie du SDK, avec le chemin absolu du dossier de la candidate et sa clé publique.

%%code 4%%


Avec OpenSSL dans le PATH, lancez les tests HTTPS locaux, qui utilisent un certificat temporaire et ne modifient pas les certificats de confiance du système. Ils éprouvent dans le moteur de rendu de test un essai complet de dix secondes, un téléchargement tronqué, l’échec d’un événement et un redémarrage hors ligne sur le dernier écran confirmé.

%%code 5%%
