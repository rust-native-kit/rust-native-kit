<!-- english: c718dc529e2c -->
# Travailler avec un assistant IA

Laissez Claude Code, Cursor ou un autre assistant écrire votre app, la regarder et vérifier son propre travail.

Une nouvelle app est prête pour cela. Pour une app existante, lancez cette commande dans son dossier :

%%code 1%%

Elle ajoute un guide et une connexion, sans toucher aux lignes que vous avez écrites dans ces fichiers.

| Fichier | À quoi il sert |
| --- | --- |
| `AGENTS.md` | Le guide : comment écrire un écran, les erreurs fréquentes et comment vérifier le travail |
| `CLAUDE.md` | Renvoie Claude Code au guide |
| `.mcp.json` | Relie Claude Code à l’app en cours d’exécution |
| `.cursor/mcp.json` | Relie Cursor à l’app en cours d’exécution |

## Essayer

1. Lancez `rnkit dev web`, ou une autre plateforme, et laissez la commande ouverte.
2. Démarrez votre assistant dans le dossier de l’app. Il peut vous demander s’il a le droit d’utiliser les outils `rnkit`.
3. Demandez-lui quelque chose de visible : « Mets le bouton de l’écran d’accueil en vert et montre-moi l’écran. »

L’assistant modifie le code, l’app ouverte se recharge et l’assistant regarde le résultat.

## Demander une fonction réseau

Les instructions générées dans le projet décrivent les cinq [paquets réseau](../guide/networking.md) facultatifs. Une bonne demande précise le contrat du serveur et ce qu’il faut vérifier.

> Utilise l’endpoint existant pour le titre. Mets la requête dans `src/api.rs` et le cache dans un modèle partagé par les deux écrans de livre. Inclus le compte dans la clé. Garde le conteneur défilant monté pendant l’actualisation. Vérifie que deux lectures simultanées n’envoient qu’un GET, qu’un nouvel essai après une coupure fonctionne et que la déconnexion efface les données. Montre le résultat de `rnkit_network` sans identifiants.

Avant d’écrire du code, consultez `rnkit api QueryCache::query --common --json`. Le résultat indique la fonctionnalité Cargo requise, la signature, l’emplacement dans les sources, un exemple et un lien vers le guide. Vérifiez les cibles activées de l’app. Un appel gRPC depuis un navigateur exige un endpoint gRPC-Web. Un flux en arrière-plan a besoin d’un propriétaire et d’une règle d’annulation. N’inventez ni endpoints, ni réponses de succès, ni code de liaison avec la plateforme.

## Ce que l’assistant peut faire

| Outil | Dans un shell | Ce qu’il fait |
| --- | --- | --- |
| `rnkit_look` | `rnkit look --picture screen.jpg` | Montre l’écran : une image, et chaque vue avec son texte, sa position, ses couleurs, son état et sa ligne de code |
| `rnkit_press` | `rnkit press "Save"` | Appuie sur un bouton et dit ce qui a changé |
| `rnkit_type` | `rnkit type "Email" "a@b.c"` | Saisit du texte dans un champ |
| `rnkit_set` | `rnkit set "Volume" 40` | Règle un interrupteur, un curseur ou un sélecteur |
| `rnkit_network` | `rnkit inspect --target web network --json` | Montre les métadonnées HTTP, WebSocket et gRPC récentes de l’hôte de débogage. Choisissez la cible en cours d’exécution |
| `rnkit_logs` | `rnkit logs` | Lit les messages, les paniques et le résultat du dernier rechargement |
| `rnkit_notes` | `rnkit notes` | Lit les notes que vous avez laissées dans DevTools |
| `rnkit_api` | `rnkit api button --common` | Trouve la vraie signature d’une fonction |
| `rnkit_context` | `rnkit context` | Liste les plateformes et les fichiers source de l’app |

Un assistant sans MCP peut utiliser les commandes du shell. Windows ne fournit pas encore d’image : l’assistant y lit la liste.

## Montrer ce que vous voulez dire

Appuyez sur `d` dans le terminal de `rnkit dev` pour ouvrir [DevTools](../devtools.md). Choisissez une vue, écrivez « moins d’espace ici » et dites à l’assistant : « regarde mes notes ». Il reçoit la vue, sa ligne de code et les valeurs actuelles.

## Un autre assistant

N’importe quel client MCP peut démarrer `rnkit mcp` dans le dossier de l’app. Le dialogue passe par l’entrée et la sortie standard.

%%code 2%%

Si plusieurs apps tournent en même temps, ajoutez `"--target", "web"` aux arguments. Pour un chat sans outils, collez [llms.txt](https://rnkit.dev/llms.txt) ou la version longue, [llms-full.txt](https://rnkit.dev/llms-full.txt).

## Confidentialité

Les outils ne fonctionnent que pendant `rnkit dev`, et seulement sur votre ordinateur. L’assistant voit les textes et les images de l’app : utilisez des comptes et des données de test. Un build release ne contient aucun de ces outils.
