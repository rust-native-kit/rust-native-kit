<!-- english: 4dd2d2ebbcfc -->
# Travail en arrière-plan

Des tâches asynchrones qui appartiennent à un écran, et des calculs hors du thread d’interface.

L’[aperçu de palette](../../examples/counter/src/work.rs) utilise une seule déclaration pour les cinq hôtes. Essayez `--work` sous macOS, `--rust --work` sous Windows ou `/#work` sur le web. Choisissez rapidement plusieurs aperçus : c’est la dernière sélection qui l’emporte.

%%code 1%%

- Appelez `task(async move { ... })` dans un constructeur de vue, un gestionnaire d’apparition, un événement ou une mise à jour. Le premier poll suit l’événement en cours. La future reprend sur son thread d’interface d’origine et peut contenir de l’état d’interface. Chaque portion synchrone doit être courte. Renvoyez `()` ou `Result<(), E>` avec une erreur affichable. Une tâche lancée par une tâche hérite de la même portée.
- Si vous libérez un handle, l’opération continue. Pour gérer une opération, utilisez `cancel()`, `status()`, `is_finished()` et `error()`. `latest()` remplace la requête précédente du groupe. Retirer un composant annule ses futures en cours avant les gestionnaires de destruction. Un onglet caché mais monté garde son propriétaire. Une annulation ne défait pas les écritures déjà faites dans un autre service.
- Les builds natifs partagent un runtime Tokio multithread, créé au premier besoin. Avant la première tâche, un hôte peut appeler `rust_native::install_runtime(handle)` pour fournir un runtime multithread déjà démarré, avec le temps et les E/S activés. Le travail CPU indépendant passe par `spawn_blocking`. Une limite pour tout le processus, d’une à quatre tâches et de 64 demandes en file, laisse les opérations de fichiers asynchrones normales indépendantes. Une tâche en cours garde son permis jusqu’à sa fin. Les longues boucles peuvent consulter `worker_cancelled()`. Ces limites sont provisoires.
- Pour un travail portable, utilisez `#[worker]` sur une fonction sûre et synchrone, à un seul argument et à valeurs possédées. Pour plusieurs entrées, passez un tuple ou une struct. Les entrées et les sorties doivent être `Send` sur les hôtes natifs et compatibles avec Serde sur le web. La constante générée offre aussi `.call(input)` pour les tests unitaires. Un code uniquement natif peut donner à `compute` une simple fonction ou une closure `Send`.
- Le build web produit `rnkit-worker.js`. Servez-le à côté du HTML généré et du dossier `pkg/`. Un worker reçoit un module Wasm compilé, un nom d’export et un tampon transférable. Les vecteurs d’octets bruts évitent la sérialisation, les autres types passent par Postcard. Deux workers au plus servent une page. Annuler un travail en cours arrête ce worker. Un worker bloqué ou une file pleine signale une erreur. Le thread d’interface ne reprend jamais le calcul d’un worker.
- Les répartiteurs de la plateforme regroupent les réveils, interrogent au plus 32 signaux prêts par tour, vérifient un budget de 2 ms entre deux polls et regroupent les rendus par fenêtre. Ce budget ne peut pas interrompre un poll lent. Un moteur de rendu de test personnalisé peut exécuter un tour avec `rust_native::dispatch::drain()`, puis appeler `Runtime::flush()`. Une boucle d’événements personnalisée installe avec `dispatch::install` une notification utilisable depuis tout thread, qui met `drain` en file sur le thread d’interface d’origine.

## Les enfants au bord

Un rayon arrondit la boîte, pas ce qu’elle contient. Ajoutez `.clip()` pour couper les enfants le long du bord arrondi.

%%code 2%%

Les plateformes Apple coupent aussi l’ombre de la même boîte. Mettez `.elevation(...)` sur une boîte qui l’entoure.
