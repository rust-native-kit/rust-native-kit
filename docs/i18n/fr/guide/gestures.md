<!-- english: 30af491a8b3e -->
# Gestes

Appui, appui long, panoramique, pincement, et la façon de les combiner.

`view()`, les lignes, les colonnes, les superpositions et le canevas facultatif prennent en charge `GestureExt`. Pour une action principale, utilisez un bouton : il apporte le focus, le clavier et l’accessibilité natifs. Un appui ou un observateur brut laisse le défilement disponible. Un glissement, un pincement, un balayage ou une rotation réserve sa surface à la manipulation. Placez les contrôles de saisie natifs en dehors d’une surface qui capte leur mouvement.

%%code 1%%

- L’[exemple de l’étoile](../../examples/counter/src/orbit.rs) utilise le même arbre de gestes sur tous les hôtes. Lancez-le avec `--orbit` sous macOS, `-orbit` sous iOS, `screen=orbit` sous Android, `--rust --orbit` sous Windows et `#orbit` dans le navigateur.
- Pour les actions simples, utilisez `.on_tap`, `.on_double_tap`, `.on_long_press` et `.on_drag`. Les trois premières prennent des callbacks sans argument. Un second appui l’emporte sur l’appui simple en attente. Un court glissement ne déclenche pas en plus un appui.
- `together!` permet la reconnaissance simultanée. `race!` retient le premier gagnant. `prefer!` attend les options prioritaires. `sequence! { long_press(), drag() }` mesure le glissement à partir du point où l’appui long a été reconnu. Vos propres implémentations de `Gesture` peuvent participer. Gardez les effets dans `deliver`, pour que les candidats rejetés restent silencieux.
- Les événements donnent le centre, la translation cumulée, l’échelle, l’angle en radians dans le sens horaire et la vitesse en unités logiques par seconde. Le calcul repart d’une nouvelle base quand le nombre de contacts change. Pour mêler stylet et toucher, utilisez `.input(Touch)` pour naviguer et `.on_pointer` avec `PointerKind::Pen` pour l’encre. Un observateur par point voit la transformation à cet échantillon. Un observateur par lot voit le résultat après traitement de la livraison native.
- Lancez `cargo run --release -p rnkit-gesture --example input_cost` pour mesurer la reconnaissance en Rust seul. La mesure exclut la distribution des événements par la plateforme, la mise en page, la peinture et la latence d’affichage.
