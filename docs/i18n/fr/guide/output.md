<!-- english: 7118c683ecca -->
# Impression et images du presse-papiers

Le paquet `rnkit-output` affiche la fenêtre d’impression, place des images dans le presse-papiers, les y lit et fait une capture de l’app, sous iOS et Android. Pour le texte, utilisez [`device::clipboard`](./device.md), qui fait partie du kit.

%%code 1%%

Les autres systèmes répondent `OutputError::Unsupported`.

## Imprimer

%%code 2%%

`path` est un PDF de l’appareil. L’utilisateur choisit l’imprimante, les pages et le nombre de copies dans la fenêtre du système. Android permet aussi d’y enregistrer le fichier.

Gardez le fichier jusqu’à la réponse de `print`. Elle arrive quand la fenêtre est fermée et que plus rien ne lit le fichier. Elle ne dit pas si l’utilisateur a imprimé : les systèmes ne l’indiquent pas.

## Images du presse-papiers

%%code 3%%

`copy_picture` prend un fichier PNG. Le nombre indique combien de pixels contient une unité d’écran. Une autre app iOS affiche ainsi une image à 2.0 à la moitié de ses pixels, bien nette.

`copied_picture` convertit en PNG ce qu’une autre app a placé dans le presse-papiers. `own` indique que l’image vient de votre app, ce qui vous permet de coller l’original à la place. iOS demande l’accord de l’utilisateur avant de remettre l’image d’une autre app. Android réduit une image de plus de 4096 pixels de côté.

Sous Android, les autres apps lisent l’image copiée par un content provider que le paquet ajoute à l’app. Il ne donne accès qu’à cette image.

## Une capture de l’écran

`screen_picture().await` donne ce que montre la fenêtre de l’app à cet instant, sans les barres et les fenêtres du système par-dessus. Une vidéo ou une vue protégée peut y apparaître en noir.
