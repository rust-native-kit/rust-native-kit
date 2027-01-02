<!-- english: 7a4db8cfcad3 -->
# Personnages et commandes

Choisissez **Create → Add player and floor**, ou commencez avec `rnkit game init --player`. Pour transformer une image ou un modèle en joueur, sélectionnez l’objet et choisissez **Make player from selection**.

| Mode | Pour |
| --- | --- |
| Platformer | Vue de côté. Court, saute et dashe. |
| Top-down | Huit directions, sans gravité |
| Walker | 3D, caméra derrière le personnage, sur un côté fixe ou à la première personne |

## Soigner les sensations de jeu

| Réglage | Ce qu’il fait |
| --- | --- |
| Speed, Acceleration | La vitesse, et le temps pour l’atteindre |
| Jump height, Time to apex | La gravité découle des deux |
| Coyote time | Un saut compte encore juste après le bord |
| Jump buffer | Un saut demandé juste avant d’atterrir compte aussi |
| Air jumps, Dash speed | Zéro les désactive |
| Step height, Max slope | Ce qu’il peut gravir |
| Camera lag, Yaw, Pitch, Distance | Comment la caméra suit |
| View, Look speed | `first_person` passe à la première personne. La souris, le stick droit ou un glissement du doigt tournent la caméra. |

Les échelles, les plateformes mobiles, l’eau et les courants fonctionnent sans code. En eau profonde, un personnage 3D nage.

## Lire et piloter depuis le code

%%code 1%%

Mettez **Control** sur **Game code** pour un personnage piloté par vos règles.

## Clavier, manettes et tactile

| | Clavier | Manette |
| --- | --- | --- |
| Se déplacer | Z Q S D (W A S D en QWERTY), flèches | Stick gauche |
| Regarder | Souris | Stick droit |
| `Action::JUMP` | Espace | Le bouton du bas |
| `Action::ATTACK` | J, bouton gauche de la souris | Le bouton de gauche |
| `Action::DODGE` | Maj gauche | Le bouton de droite |
| `Action::INTERACT` | E | Le bouton du haut |
| `Action::GUARD` | L | Bouton de tranche gauche |
| `Action::AIM` | Q, bouton droit de la souris | Bouton de tranche droit |
| `Action::MENU` | Échap | Start |
| `Action::INVENTORY` | I | Select |

`Action::new(slot)` en crée d’autres. `ActionMap` change le rôle de chaque touche.

%%code 2%%

Pour un téléphone, choisissez **Create → Add touch controls**. Le stick et les boutons sont des éléments ordinaires de l’écran : déplacez-les, colorez-les et vérifiez-les au format d’un téléphone. Les deux pouces peuvent agir en même temps.

## Vibration

`ctx.feel(Feel::Heavy)` fait vibrer le téléphone, et une manette si l’on en utilise une. Vous avez le choix entre `Select`, `Light`, `Medium`, `Heavy` et `Success`. Un bouton peut avoir sa propre vibration, sous **Vibration**.

## Voitures

Ajoutez **Vehicle** à un corps rigide de la taille d’une voiture. Quatre enfants nommés de `Wheel 1` à `Wheel 4` tournent et braquent. **Drive**, **Top speed**, **Grip** et **Spring travel** déterminent le comportement de la voiture. La touche de saut sert de frein à main.

%%code 3%%
