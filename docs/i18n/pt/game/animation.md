<!-- english: 26d7ece91307 -->
# Animação

## Estados

Adicione **Animator** a um modelo ou a um sprite. Um estado toca um clipe do modelo ou células da sprite sheet, como `4-7`. As transições dizem quando mudar.

| Escreva | Significado |
| --- | --- |
| `speed: 0 Idle, 2 Walk, 6 Run` | Blend conforme a velocidade, com as passadas sincronizadas |
| `0.4 hit, 0.9 step` | Momentos do clipe em que o jogo recebe um aviso |
| `speed > 0.3`, `grounded <= 0.5` | Compara um valor |
| `attack` | Espera um sinal do jogo |
| `end`, `after 0.5` | Quando o clipe termina ou chega à metade |

`speed`, `rise` e `grounded` vêm do personagem ou do corpo. Os outros valores quem define é você.

%%code 1%%

Os estados seguem o relógio do jogo, então um teste ou um servidor passam pelos mesmos momentos que a tela.

**Body parts** permite que os braços ataquem enquanto as pernas correm. Escolha o osso onde essa parte começa.

## Mãos, olhos e pés

Coloque um objeto onde uma mão deve ficar, adicione **Hand or look goal** e informe o nome do osso. `Reach` dobra o braço, `Look` vira a cabeça, e `Foot on the ground` apoia os pés em escadas e rampas.

## Objetos que se movem sozinhos

**Tween** move, gira e muda a escala entre duas posições: elevadores, portas, serras. Com o corpo em **Kinematic**, ele carrega quem estiver em cima. Desligue **Start playing** e abra uma porta pelo código:

%%code 2%%

`play_back()` fecha a porta a partir de onde ela estiver.

## Bonecos 2D articulados

Monte as partes de um corpo 2D em uma hierarquia, adicione **Puppet** e escreva os clipes.

%%code 3%%

Se o boneco for filho de um personagem, os clipes `idle`, `walk`, `jump`, `fall`, `climb` e `swim` são escolhidos automaticamente.

## Cutscenes

Adicione **Cutscene** e escreva uma linha para cada momento, começando pelo segundo em que ele acontece.

%%code 4%%

Os planos de câmera são objetos da cena. O tempo para enquanto alguém fala. Pular uma cutscene deixa o jogo no mesmo estado que assistir até o fim.
