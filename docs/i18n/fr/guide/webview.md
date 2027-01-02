<!-- english: c25815b49d5c -->
# Pages web dans l’app

Le paquet `rnkit-webview` affiche une page web ou votre propre HTML dans une partie d’un écran, avec la vue web de chaque plateforme.

| Plateforme | Vue |
| --- | --- |
| iOS, macOS | `WKWebView` |
| Android | `android.webkit.WebView` |
| Windows | `WebView2` |
| Web | Un `<iframe>`, aux possibilités plus réduites. Voir [Dans un navigateur](#in-a-browser) |

Pour envoyer un utilisateur vers un site, `device::open_link` suffit, sans aucun paquet. Google interdit sa page de connexion dans une vue web.

%%code 1%%

## Afficher une page

%%code 2%%

Une page n’a pas de taille propre : donnez-en une à la vue. La source est une fonction : quand un état qu’elle lit change, la vue charge la nouvelle page. `WebSource::html(html)` affiche du HTML de l’app, et `.base(url)` indique d’où partent ses liens relatifs.

`page` est une petite valeur que vous copiez dans les gestionnaires. Elle offre `back`, `forward`, `reload` et `stop`, qui renvoient `WebError::NotShown` tant que la vue n’est pas à l’écran.

## Suivre la page

| `WebEvent` | Quand |
| --- | --- |
| `Started { url }` | Une page commence à se charger |
| `Finished { url, back, forward }` | Elle est chargée. Les deux indicateurs disent si l’on peut reculer ou avancer |
| `Failed { url, message }` | La page elle-même ne s’est pas chargée. Une image manquante n’est pas signalée |
| `Title(text)` | Le titre a changé |
| `Message { text, origin }` | La page a envoyé un message |
| `Outside(url)` | Un lien que la règle ne garde pas à l’intérieur |

## Choisir les liens qui restent

- `Links::all()` garde toutes les adresses web à l’intérieur. C’est le comportement par défaut.
- `Links::only(["example.com", "*.example.com"])` garde ces hôtes à l’intérieur. `*.` couvre les sous-domaines, mais pas l’hôte lui-même.
- `.report_only()` vous remet les autres liens sous forme de `WebEvent::Outside`, sans les ouvrir.

Un lien hors de la règle s’ouvre dans le navigateur s’il commence par `http`, `https`, `mailto`, `tel` ou `sms`. Les autres adresses sont seulement signalées, car une page pourrait s’en servir pour démarrer n’importe quelle app. Un lien qui demande une nouvelle fenêtre s’ouvre dans la même vue.

## Parler à la page

`evaluate` exécute du JavaScript et renvoie la dernière valeur en JSON :

%%code 3%%

La page envoie un texte avec `rnkit.postMessage("saved")`, et vous recevez `WebEvent::Message`. Toute page ouverte par la vue peut l’appeler : vérifiez donc `origin` avant de réagir à un message.

Quand un script lève une exception, vous obtenez `WebError::Script` sous iOS, macOS et Windows, et pour votre propre HTML dans un navigateur. Android répond `null`. Les messages sous Android exigent un Android System WebView qui prend en charge les écouteurs de messages web. Sur une version plus ancienne, la page n’a pas d’objet `rnkit`.

## Dans un navigateur

Un navigateur ne laisse pas un site agir dans un autre. Pour une adresse d’un autre site, `back`, `forward`, `stop` et `evaluate` renvoient `WebError::Unsupported`. `Title`, `Failed` et la règle des liens ne fonctionnent pas, et `reload` revient à la première adresse. Une telle page envoie ses messages avec `parent.postMessage("saved", "https://your-app.example")`. Un site peut aussi refuser d’être affiché dans un cadre.

Votre propre HTML tourne dans un bac à sable, sans accès à votre site. `evaluate`, le titre, les messages et la règle des liens y fonctionnent.

## Quand l’écran se ferme

La vue arrête la page et rend sa mémoire. Sous Android, la page se met aussi en pause pendant que l’app est derrière d’autres. Les autres systèmes le font d’eux-mêmes.

Les cookies restent dans le stockage de l’app, séparés de ceux du navigateur. Sous Windows, ils se trouvent sous `%LOCALAPPDATA%\rnkit`. Windows 11 contient le runtime WebView2. Un Windows plus ancien peut avoir besoin de [l’installateur de Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/).
