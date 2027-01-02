<!-- english: b4798b1bc65a -->
# Ce qui reste compatible

Ce sur quoi une app peut compter quand elle passe à une version plus récente.

Rust Native Kit n’est pas encore en 1.0. Les versions d’une même ligne, comme 0.4.0 et 0.4.7, vont ensemble : une app de cette ligne compile avec toutes ses versions suivantes. Une nouvelle ligne, comme 0.5, peut changer l’API. Son [guide de mise à niveau](./upgrade) nomme chaque changement. À partir de 1.0, la ligne sera le premier nombre.

## Ce qui est garanti

- Tous les éléments documentés de `rust-native-kit`, ses fonctionnalités et les noms de son prelude. Un nom n’est ajouté au prelude que dans une nouvelle ligne, car il pourrait masquer un module de votre app.
- Les éléments documentés de `rnkit-test` et des paquets que vous ajoutez vous-même, comme `rnkit-media`.
- Les réglages de `Cargo.toml` sous `[package.metadata.rnkit]`.
- Les commandes et les options de `rnkit`, ainsi que les champs de leur sortie JSON. Un champ peut être ajouté.
- Les fonctions qu’appellent les fichiers de `hosts`. [`rnkit upgrade`](./upgrade#native-projects) fusionne les changements de ces fichiers.
- Le pont entre une app publiée et ses [mises à jour](../ota).

## Ce qui ne l’est pas

- Les éléments absents de la documentation, `__private` et les paquets que seul le kit utilise.
- Les bindings générés des plateformes. Ils suivent les SDK d’Apple, de Google, de Microsoft et du web.
- L’apparence d’un contrôle natif. Le système en décide et la change.
- Le texte des messages et des journaux.

## Des types qui peuvent grandir

Des types comme `Permission` sont `non_exhaustive` : une version ultérieure peut ajouter une valeur. Donnez une branche `_` au `match` qui porte sur l’un d’eux.

%%code 1%%

## Suppression

Un élément destiné à disparaître est d’abord déprécié pendant au moins une ligne, et le compilateur nomme son remplaçant.

## Comment c’est vérifié

À chaque push, l’API publique est comparée à celle de la dernière version, et les apps d’exemple de cette version sont construites et testées avec le nouveau code. Le code Rust de cette documentation est compilé lui aussi. Voir les [vérifications](../../.github/workflows/checks.yml).
