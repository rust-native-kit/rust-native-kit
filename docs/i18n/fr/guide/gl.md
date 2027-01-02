<!-- english: b6753f7ca1e3 -->
# Votre propre moteur

Le paquet `rnkit-gl` est une vue dans laquelle votre propre moteur dessine avec OpenGL ES 3, sous iOS et Android. Utilisez-le pour une carte, un jeu, de l’encre ou les images d’un codec. Pour les lignes et les formes d’une app ordinaire, [`canvas`](./drawing.md) est plus simple.

%%code 1%%

Le paquet possède le contexte, les framebuffers et l’horloge de l’écran. Il ne sait rien de ce que vous dessinez.

## Dessiner

%%code 2%%

`draw` s’exécute quand la scène ou la taille change, pas à chaque image. Le framebuffer est lié et le viewport défini. La vue est transparente là où rien n’est dessiné.

Toutes les vues d’un même type de moteur partagent un moteur et un contexte, si bien qu’une texture n’est chargée qu’une fois. `surface` est le numéro de la vue. Rangez sous ce numéro ce qui n’appartient qu’à elle, et oubliez-le dans `close`.

| Réponse de `draw` | |
| --- | --- |
| `Frame::Done` | La vue montre toute la scène |
| `Frame::Again` | Elle montre tout, mais un second dessin serait meilleur |
| `Frame::Partial` | Il manque une partie. L’image suivante continue avec elle |
| `Frame::Lost` | Le moteur n’est plus utilisable. Le kit en ouvre un nouveau |

`Partial` évite qu’une grande scène bloque l’écran : chargez ce qui tient en quelques millisecondes et répondez `Partial` jusqu’à ce que tout soit là.

## Bouger avec l’écran

Pour une scène en mouvement, renvoyez `true` depuis `Engine::moves`. La vue transmet alors l’instant de chaque image par `tick`, en millisecondes. Laissez l’écran y faire évoluer la scène, et renvoyez `false` dès que plus rien ne bouge. Une vue qui demande sans arrêt vide la batterie.

## Des pixels sans vue

`rnkit_gl::pixels::<Paint>(page, width, height).await` dessine une scène en mémoire, pour une miniature ou un fichier. Le moteur y répond avec `Engine::pixels` : quatre octets par pixel à partir du coin supérieur gauche, les couleurs multipliées par l’alpha. Appelez-la depuis une fonction [`#[api]`](./api-functions.md) `async`.

## Quand le système reprend le contexte

Android et iOS peuvent retirer le contexte, surtout quand l’app est derrière d’autres. Le kit appelle `lost` et libère le moteur, puis en ouvre un nouveau et redessine. Après `lost`, ne supprimez ni textures ni programmes : leurs numéros n’appartiennent plus à personne, ou déjà au contexte suivant.

## Threads

iOS appelle le moteur sur le thread principal. Android a un thread par type de moteur. C’est là que va la scène, et c’est pourquoi elle est `Send`. Ne placez pas le moteur lui-même dans une variable statique.

Les autres systèmes affichent une vue vide, et `pixels` répond `None`.
