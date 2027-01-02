<!-- english: 775bf9117d23 -->
# Ligne de commande

| Commande | Ce qu’elle fait |
| --- | --- |
| `rnkit init my-app` | Crée une app |
| `rnkit doctor` | Montre ce dont chaque plateforme a besoin et propose de l’installer |
| `rnkit devices` | Liste les téléphones, les simulateurs et les émulateurs |
| `rnkit dev ios` | Lance l’app et la recharge à chaque enregistrement. Voir les [touches](../start/run.md#keys-while-rnkit-dev-runs) |
| `rnkit run ios` | Lance l’app une fois |
| `rnkit build ios` | Construit une version à publier |
| `rnkit build ios --ios-device --signed` | Construit et signe pour un store. Voir [Publier une app](../start/release-app.md) |
| `rnkit doctor ios --release` | Vérifie ce qu’un store exige |
| `rnkit dev ios --env dev` | Utilise un [environnement](../start/settings.md#environments). Fonctionne avec toutes les commandes |
| `rnkit test` | Exécute les tests |
| `rnkit devtools` | Ouvre [DevTools](../devtools.md) pour l’app en cours d’exécution |
| `rnkit look` | Liste ce que montre l’app en cours d’exécution. `--picture screen.jpg` enregistre une image |
| `rnkit press "Save"` | Appuie sur un bouton de l’app en cours d’exécution et dit ce qui a changé |
| `rnkit logs` | Montre ce que l’app en cours d’exécution a affiché |
| `rnkit ai` | Prépare l’app pour les [assistants IA](../start/ai.md) |
| `rnkit target add web` | Ajoute une plateforme à une app |
| `rnkit upgrade` | Met à jour ensemble la CLI, l’app, les crates de son dépôt et ses projets natifs. `--check` montre ce qui est en retard. Voir [Passer à la version 0.4](../start/upgrade). |
| `rnkit clean` | Montre la place occupée par les builds, puis les supprime après confirmation |

Ajoutez `--help` à n’importe quelle commande pour voir ses options.

## Pour les éditeurs, les scripts et la CI

Cherchez dans l’API et lisez les informations du projet depuis un éditeur, un script ou la CI.

%%code 1%%

Utilisez `rnkit api --summary` pour examiner les catalogues natifs. Le rapport d’une cible montre les principales raisons pour lesquelles un chemin Rust manque. Le JSON contient `byKind`, `unboundReasons` avec une ligne de source en exemple, et un compte `calls` séparé pour les méthodes, constructeurs, fonctions, setters, accès par index ou par nom, opérateurs et subscripts. Les types, les propriétés générales, les champs et les règles d’héritage restent dans `rows`. Une classe finale peut par exemple avoir un constructeur public sans que l’on puisse en hériter. Une correspondance indique un chemin Rust : pour la vérifier sur le système voulu, lancez un build de la cible et essayez votre appel. Les couches se recouvrent, surtout les en-têtes Swift et Apple, ou les membres web et leurs surcharges. N’additionnez pas leurs totaux.

La CLI construit son index commun à partir de la façade Rust publique. Un résultat peut contenir une signature Rust, les conditions de compilation, des exemples correspondants et la ligne où l’hôte choisi crée un contrôle. Pour un nom surchargé, vérifiez le propriétaire et la déclaration. Les liens vers les exemples trouvent le nom dans le texte sans résoudre le type du récepteur.

La recherche native lit les tables versionnées d’une cible. Si la copie du dépôt qui a servi à compiler la CLI a été déplacée, indiquez avec `--kit-path` une copie du kit de confiance. L’option `--simulator` applique les différences Swift d’iOS. Une déclaration « mapped » a un binding dans la table. Un résultat « review » a un candidat dont la surcharge reste à vérifier. Une déclaration « unbound » porte la raison donnée par le générateur. La disponibilité à l’exécution dépend toujours de l’appareil, du système et des fonctionnalités activées. Le résultat JSON garde cet état séparé. Utilisez `--limit` et la position `next` renvoyée pour parcourir les pages d’une recherche.

Quand une app RNKit est choisie, vérifiez `lock.status` dans `rnkit api --json` et `rnkit context --json`. Une version verrouillée différente ou ambiguë affiche aussi un avertissement dans le terminal. La CLI décrit sa propre version de l’API commune. Deux copies locales peuvent différer tout en portant le même numéro de version.

Une recherche sans résultat, à la première page, peut renvoyer jusqu’à trois suggestions d’orthographe avec leur emplacement. Essayez `rnkit api Button.on_perss`, puis cherchez `Button::on_press`. Les suggestions laissent le nombre de résultats à zéro. Celles de l’API native utilisent un préfixe sélectif et ne contiennent que des candidats déjà liés.

## Trouver les appels réseau

%%code 2%%

Les résultats réseau contiennent `features`, un lien vers le `guide`, ainsi que la signature et les conditions. Les points d’entrée courants donnent aussi une expression `usage`. Avant d’utiliser une API facultative, vérifiez le manifeste Cargo de l’app. L’[inspection du réseau](../devtools.md#network) lit les métadonnées de l’hôte de débogage, sans session de profilage.

## Interroger un projet depuis un éditeur ou la CI

%%code 3%%

- `context` liste les cibles configurées, les chemins des hôtes choisis et les versions de `rust-native-kit` trouvées dans Cargo.lock. Plusieurs versions sont signalées ensemble. L’analyse lit les métadonnées et les noms de fichiers, ignore les liens symboliques et les résultats de build, et s’arrête à 128 fichiers. Elle ne compile jamais de code. Vérifiez `truncated` et la `source` du lockfile avant de vous fier au résultat.
- `doctor` valide les réglages du projet et signale les outils de chaque cible. Chaque entrée de `checks` a un `name`, une `suggestion` et `required`. `buildsHere` est false pour une plateforme qui exige un autre système. Une telle plateforme ne fait pas échouer le rapport, sauf si vous la choisissez. Ajoutez `--tools` pour échouer si des outils manquent, ou `--install` pour les installer sans question. Utilisez `--target ios --ios-device` pour le SDK des appareils. La présence d’un outil ne prouve ni la compatibilité du compilateur, ni que la signature est prête.
- Si la vérification des types échoue, `check --json` peut donner jusqu’à 32 codes du compilateur, des emplacements relatifs et des liens d’explication. La commande ordinaire affiche le diagnostic complet du compilateur.
- `build --json` donne la cible, le triplet Rust, l’étape, la durée et le chemin relatif de l’artefact. `check --release` et `build --release` refusent tous deux les dépendances de développement RNKit actives, même indirectes. Les builds qui écrivent dans le même hôte de plateforme s’exécutent l’un après l’autre.
- `test --json` donne les comptes du système de test standard de Rust et un résultat séparé pour le build de l’hôte. Ceux d’un système personnalisé peuvent manquer. Un filtre qui ne correspond à aucun test standard échoue avec `NO_MATCHING_TESTS`.

Ces commandes JSON écrivent un seul résultat sur stdout. Vérifiez le code de sortie du processus. Les outils de build peuvent écrire leur progression ou des diagnostics sur stderr.
