<!-- english: 7a4db8cfcad3 -->
# Personagens e controles

Escolha **Create → Add player and floor** ou comece com `rnkit game init --player`. Para transformar uma imagem ou um modelo no jogador, selecione-o e escolha **Make player from selection**.

| Modo | Para quê |
| --- | --- |
| Platformer | Uma visão lateral. Corre, pula e dá dash. |
| Top-down | Oito direções, sem gravidade |
| Walker | 3D, com a câmera atrás, em um lado fixo ou em primeira pessoa |

## Ajuste o game feel

| Configuração | O que faz |
| --- | --- |
| Speed, Acceleration | A velocidade e quanto tempo leva para chegar a ela |
| Jump height, Time to apex | A gravidade é calculada a partir dos dois |
| Coyote time | O pulo ainda vale logo depois de passar da beirada |
| Jump buffer | Apertar o pulo pouco antes de tocar o chão também vale |
| Air jumps, Dash speed | Com zero, ficam desligados |
| Step height, Max slope | O que o personagem consegue subir andando |
| Camera lag, Yaw, Pitch, Distance | Como a câmera acompanha |
| View, Look speed | `first_person` é a visão em primeira pessoa. A câmera gira com o mouse, o analógico direito ou arrastando na tela. |

Escadas de mão, plataformas móveis, água e correntezas funcionam sem código. Em água funda, um personagem 3D nada.

## Controle pelo código

%%code 1%%

Se quem controla o personagem são as suas regras, defina **Control** como **Game code**.

## Teclado, controle e toque

| | Teclado | Controle |
| --- | --- | --- |
| Mover | W A S D, setas | Analógico esquerdo |
| Olhar | Mouse | Analógico direito |
| `Action::JUMP` | Espaço | O botão de baixo |
| `Action::ATTACK` | J, botão esquerdo do mouse | O botão da esquerda |
| `Action::DODGE` | Shift esquerdo | O botão da direita |
| `Action::INTERACT` | E | O botão de cima |
| `Action::GUARD` | L | Botão de ombro esquerdo |
| `Action::AIM` | Q, botão direito do mouse | Botão de ombro direito |
| `Action::MENU` | Escape | Start |
| `Action::INVENTORY` | I | Select |

`Action::new(slot)` cria outras ações. `ActionMap` muda a tecla de cada uma.

%%code 2%%

Para um celular, escolha **Create → Add touch controls**. O direcional e os botões são elementos comuns da tela: você pode movê-los, mudar a cor e conferir tudo na proporção de um celular. Dá para usar os dois polegares ao mesmo tempo.

## Vibração

`ctx.feel(Feel::Heavy)` faz vibrar o celular e também o controle, se houver um em uso. As opções são `Select`, `Light`, `Medium`, `Heavy` e `Success`. Cada botão pode ter a sua vibração em **Vibration**.

## Carros

Adicione **Vehicle** a um corpo rígido do tamanho de um carro. As rodas são quatro filhos com os nomes `Wheel 1` a `Wheel 4`, que giram e esterçam. O comportamento é definido por **Drive**, **Top speed**, **Grip** e **Spring travel**. A tecla de pulo é o freio de mão.

%%code 3%%
