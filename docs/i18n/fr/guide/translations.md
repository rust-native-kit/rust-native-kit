<!-- english: 62cf0fdf916c -->
# Traductions

Affichez une app dans la langue de l’utilisateur. Activez la fonctionnalité dans `Cargo.toml` :

%%code 1%%

Mettez un fichier par langue dans `locales` :

%%code 2%%

%%code 3%%

Chaque entrée devient une fonction :

%%code 4%%

- Appelez `words()` dans l’écran et les entrées dans des closures. Le texte change alors avec la langue.
- Une entrée inconnue ou un argument manquant ne compile pas. Un fichier de langue qui contient une entrée ou un nom entre accolades absent de la base non plus.
- La base remplace un texte manquant. C’est `en`, ou celle que vous nommez : `translations!("locales", base = "ko")`.
- Une table avec `other` est un pluriel. Ses formes sont `zero`, `one`, `two`, `few`, `many` et `other`, et `count` en choisit une selon les règles de la langue.
- Les noms des arguments suivent l’ordre alphabétique, après `count`. Pour écrire des accolades, utilisez <span v-pre>`{{`</span> et <span v-pre>`}}`</span>.
- `pt-BR` utilise `pt-BR.toml`, puis `pt.toml`, puis une autre région du portugais, puis la base.

## Laisser l’utilisateur choisir

%%code 5%%

L’app retient le choix. Une deuxième fenêtre déjà ouverte l’adopte au prochain démarrage.

Avec `languages` dans `Cargo.toml`, les réglages d’iOS et d’Android 13 ou plus récent proposent une langue pour cette app seule. L’app suit ce choix d’elle-même.
