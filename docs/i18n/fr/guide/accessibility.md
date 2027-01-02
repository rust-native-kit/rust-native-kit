<!-- english: 89e3434de2fc -->
# Accessibilité

Des noms, des rôles et des identifiants pour les technologies d’assistance et les tests.

La [liste de lecture](../../examples/counter/src/reading.rs) utilise des champs de texte et des boutons natifs. Le texte visible du bouton peut rester court, tandis que son nom accessible désigne le livre.

%%code 1%%

Les noms et les indications acceptent des textes littéraux et des closures réactives. Gardez le texte visible dans le nom, pour la commande vocale. Donnez à un titre un niveau de 1 à 6. Pour les tests, utilisez un identifiant stable, non traduit et sans donnée d’utilisateur. Il est indépendant du nom prononcé. Une description statique n’ajoute aucun abonnement à un état, et un nom qui change réutilise le contrôle déjà monté. Dans les tests Rust, appelez `renderer.with_test_id("save-book")` et examinez `accessibility()` sur le contrôle.

| Hôte | Comportement natif |
| --- | --- |
| [UIKit](https://developer.apple.com/documentation/uikit/uiaccessibility) et [AppKit](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol) | Nom, indication ou aide, et identifiant. UIKit applique le trait de titre. AppKit applique le rôle de titre à partir de macOS 26. |
| [Android](https://developer.android.com/guide/topics/ui/accessibility/principles) | Le nœud natif garde sa classe et ses actions. Un éditeur garde sa valeur et prend l’indication prononcée pour nom. Les contrôles du kit exposent l’identifiant de test comme nom de ressource du nœud et l’indication comme texte d’infobulle. Une vue fournie par vous garde son propre delegate et gère elle-même ces champs. |
| [WinUI](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.automationproperties) | Nom d’automatisation, texte d’aide, identifiant et niveau de titre. |
| [Web](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) | Les contrôles natifs utilisent les noms et descriptions ARIA. Les titres portent leur niveau. Les tests utilisent `data-testid`. Quand un texte simple doit être prononcé autrement, l’hôte ajoute un [texte masqué visuellement](https://www.w3.org/WAI/WCAG22/Techniques/css/C7) et ne cache que la copie visible à l’arbre d’accessibilité. |

UIKit suit Dynamic Type pour les textes simples ou stylés, les titres de boutons, les champs, les zones de texte et les lignes de texte natives. Une taille explicite, une limite de lignes ou une hauteur de ligne contraint toujours le contenu : laissez de la place aux grands caractères. L’exemple iOS teste le changement de taille du contenu alors que les contrôles sont montés.

L’hôte et la technologie d’assistance décident quand prononcer une indication. Pour une action, utilisez un bouton natif : donner un nom à un groupe quelconque n’en fait pas un contrôle utilisable au clavier. Dans vos tests, vérifiez sur chaque cible l’agrandissement du texte, l’ordre du focus et ce que dit le lecteur d’écran.
