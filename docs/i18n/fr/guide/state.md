<!-- english: af0999648eee -->
# État

État, mémos, effets et modèles partagés. Un changement ne met à jour que les propriétés qui le lisent.

## Choisir un état et une forme de travail

`state(|| initial)` appartient à l’écran ou au composant en cours. Son handle se copie, reste sur son thread et ne possède rien. `.get()` clone la valeur. Utilisez `.with(|v| ...)` pour un court emprunt, `.set(v)` pour remplacer une valeur, `.set_if_changed(v)` pour ignorer une écriture identique et `.update(|v| ...)` pour modifier sur place. Terminez tous les emprunts avant d’écrire. Une réponse tardive peut utiliser `.try_set(v)`.

Si un état ou un mémo contient déjà la valeur dont une propriété a besoin, passez-le directement : `text(title)`, `.enabled(can_save)`, `.gap(spacing)`, `.foreground(accent)`, `.gradient(fill)`, `.text_style(font)`, `.opacity(alpha)` ou `progress("Pages").value(count)`. Le moteur de rendu suit les mêmes lectures qu’avec une closure. Gardez une closure pour mettre en forme ou décider localement. Une entrée à double sens, comme `text_field().value(draft)`, a besoin d’un état modifiable.

Pour partager des données entre les écrans d’une même fenêtre, utilisez un modèle. `#[model]` transforme les champs en handles d’état. `model::<T>()` partage une instance par défaut, et `model_by::<T>(key)` en garde une par clé jusqu’au remplacement de la racine. Une instance temporaire, obtenue avec `scoped_model_by::<T>(key)`, est libérée avec son dernier utilisateur, sauf si `model_by` la retient. Chaque utilisateur doit la demander pour son compte. Une autre fenêtre a son propre magasin.

%%code 1%%

## Méthodes de modèle et enregistrements ordonnés

Utilisez un modèle par portion d’état indépendante. Lisez-le dans un constructeur de vue, un gestionnaire de bouton, une propriété liée ou une tâche d’interface. RNKit cherche le modèle dans la fenêtre qui a créé le callback. Un worker ou un service natif reçoit des données possédées. Gardez `scoped_model_by` dans le constructeur de vue, pour que RNKit sache quand disparaît le dernier utilisateur.

%%code 2%%

Un champ ordinaire devient un `State<T>`. `#[model(transient)]` tient un champ à l’écart des instantanés du rechargement à chaud. L’équivalent pour une valeur locale est `transient_state(String::new)`. Les deux gardent leur valeur tant que leur propriétaire est monté, et repartent de la valeur initiale quand la VM est remplacée.

L’attribut facultatif `#[model(handle)]` garde un handle copiable qui a son propre état, initialisé par `Default`. Une file placée dans un modèle partagé peut finir d’enregistrer après la fermeture d’une feuille enfant. Si la fermeture doit annuler le travail, utilisez `task_queue()` dans la feuille elle-même.

`push` exécute les futures dans l’ordre d’envoi. `is_pending` suit tout le travail en cours. `clear` ne retire que les tâches en file. Une tâche échouée enregistre une erreur et la suivante peut s’exécuter. Si une écriture ultérieure rendait une lecture périmée, comparez `revision()` avant et après celle-ci. Remplacer la racine abandonne la file. Une écriture externe déjà validée peut quand même prendre effet.

## Valeurs calculées

Une expression simple et peu coûteuse a sa place dans la closure de la propriété. Pour mettre en cache un calcul en lecture seule, utilisez `state.map(|value| ...)` avec une seule entrée, et `memo(move || ...)` pour en combiner plusieurs. Les deux renvoient un `Memo<T>` et suivent les valeurs lues à chaque calcul. `.map()` peut s’enchaîner sur un mémo. La closure reçoit une référence : même de grandes entrées ne demandent aucun clone. Le résultat doit être possédé et implémenter `PartialEq`.

Créez chaque mémo une seule fois, dans un écran, un composant ou un constructeur de modèle. Il s’exécute au premier usage et partage son résultat jusqu’à ce qu’une entrée change. Une lecture avant la fin d’un gestionnaire d’entrée voit les dernières valeurs. Quand le résultat reste le même, ses abonnements peuvent changer sans réveiller ceux qui l’utilisent.

Quand un changement doit atteindre un autre système, déclarez un `effect` une fois dans un constructeur de vue. Il s’exécute après le montage, et après la remise des propriétés et des commandes du lot au moteur de rendu. S’il renvoie une closure, elle s’exécute une fois avant la répétition ou au retrait. Un onglet caché peut rester monté. Un effet ne suit que les lectures synchrones faites dans son corps. `untracked` lit un instantané, mais ne lève pas l’interdiction d’écrire pendant le calcul d’une propriété.

%%code 3%%

Un cycle qui exécute un effet plus de 64 fois dans une même mise à jour échoue en indiquant où il est déclaré. Évitez d’écrire, dans un effet, dans l’une de ses dépendances. Pour des valeurs calculées, utilisez `memo`. Une étape asynchrone commence une autre mise à jour.

### Lectures à clé et actions explicites

%%code 4%%

- `resource(key, load)` charge au montage et après un changement de clé. Les clés implémentent `PartialEq + Clone`. Une nouvelle requête remplace l’ancienne. `.reload()` redemande la même clé, une fois par lot.
- `async_action(load)` est d’abord inactif. `.run(input)` renvoie false si une requête est en attente ou si le propriétaire a disparu. `.restart(input)` la remplace. Pour des requêtes indépendantes, utilisez `task` avec l’ordre qui convient à votre application.
- Les deux acceptent des futures qui renvoient `Result<T, E>`. `.with(...)` fonctionne sans cloner aucun des deux types. Un échec du chargeur conserve `E`. Un échec de l’infrastructure des tâches donne `Interrupted`. Une requête en cours n’a pas de valeur précédente.
- `.cancel()` ramène une opération en attente à l’état inactif. Le retrait abandonne le travail en attente. L’annulation peut écarter une réponse périmée même si son réveil était déjà en file. Un serveur distant a peut-être déjà traité la requête : protégez les écritures visibles de l’extérieur avec la déduplication ou les transactions du service.
- Le chargeur est construit et interrogé par l’exécuteur d’interface. Gardez courtes les parties synchrones et confiez les calculs lourds à `compute`.

Un handle de mémo, comme un handle d’état, reste sur son thread d’interface.

%%code 5%%

## Exemples

Quand la valeur dont une propriété a besoin est déjà dans un état ou un mémo, liez-la avec `text(title)` ou `button("Save").enabled(can_save)`. L’[exemple de note](../../scripts/fields/README.md) éprouve aussi l’édition de texte native avec un test Rust commun.

Lisez le [guide de l’état et de l’asynchrone](../../crates/rust-native-kit/src/state.md) pour l’état des composants, les modèles limités à un salon, les sélecteurs en cache et le nettoyage. La [bibliothèque des saisons](../../examples/counter/src/lookup.rs) utilise `resource(key, load)` pour ne garder que le dernier résultat de recherche, et `async_action(save)` pour ignorer un second enregistrement tant que le premier est en attente. Ouvrez `#lookup` sur le web ou utilisez `--lookup` dans l’exemple macOS. Le catalogue et les délais de réponse volontaires sont locaux.

`cargo run --release -p rust-native-kit --example memo_cost` compare les abonnements et les changements sans rapport avec 1, 256 et 4 096 éléments. La mesure porte sur Rust avec un moteur de rendu de test, sans la mise en page ni l’affichage du système.

## Règles du runtime

- Chaque `Runtime` possède une fenêtre. `mount` remplace la racine. Les constructeurs de vue s’exécutent quand leur instance est attachée. Une fonction auxiliaire ordinaire a la même durée de vie que son appelant.
- Un `state` appartient à l’écran ou au composant qui le construit. `State<T>` est un handle copiable, réservé au thread d’interface. Utilisez `get` pour cloner, `with` pour lire par référence, `set` pour remplacer et `update` pour modifier sur place. Terminez les emprunts avant d’écrire. Après le retrait, `try_with` renvoie `None` et `try_set` renvoie la valeur inutilisée.
- Une closure de propriété s’abonne aux états qu’elle lit. Les écritures programment les propriétés concernées une fois par lot. Le recalcul ajuste les dépendances, puis compare le résultat à la dernière valeur de l’hôte. Une valeur inchangée n’est pas réécrite.
- `press` applique les changements automatiquement. Utilisez `batch` pour plusieurs entrées et `flush` après des écritures ou des requêtes faites hors d’un événement. Un lot retarde le rendu sans annuler les modifications d’état. Hors d’un événement, le code de l’app utilise `updater()`.
- L’[exemple de modèle partagé](../../crates/rust-native-kit/tests/models.rs) utilise `#[model]` sur une struct nommée. Chaque champ ordinaire devient un `State` indépendant, initialisé par `Default`. Mettez `#[model(transient)]` sur un champ qui doit repartir à neuf à chaque remplacement de la VM d’écran, et `#[model(handle)]` pour un handle composite copiable comme `TaskQueue`. `model::<T>()` partage une instance dans la racine montée. `model_by::<T>(key)` distingue les clés par type et par valeur. Remplacer la racine libère ses modèles. Pour des salons qui doivent expirer plus tôt, chaque utilisateur appelle `scoped_model_by::<T>(key)` dans son constructeur, et le modèle est libéré avec le dernier d’entre eux. Un appel à `model_by` retient cette clé jusqu’au remplacement de la racine. Copier un handle d’état ne prolonge pas sa durée de vie. L’exemple utilise des handles individuels pour les messages existants. Le [handle de liste](lists.md) peut insérer, retirer et réordonner des enregistrements par clé.
- Un [écran à résultat](../../crates/rust-native-kit/tests/screen.rs) utilise `#[screen(result = T)]` et un handle `navigation()` local. Renvoyez `nav.finish(value)` depuis un bouton, ou appelez `.send()`. La première requête acceptée termine l’écran à la fin du lot. `.on_result(...)` reçoit `Some(value)` si l’écran aboutit, ou `None` s’il est annulé. Voir [Navigation](navigation.md) pour les piles et les présentations natives.
