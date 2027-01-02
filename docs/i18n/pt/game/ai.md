<!-- english: 298fe8d6a130 -->
# Inimigos e pathfinding

## Patrulhas

Escolha **Create → Add patrol**. Os números na cena são as paradas. Arraste-os para o lugar certo e defina **Wait** onde o personagem deve esperar. Com **Target**, ele percebe, persegue e ataca o alvo.

Para contornar paredes, escolha **Avoid tile walls** em 2D ou, em 3D, adicione **Floor navigation** e escolha o chão. Em 3D, o caminho sobe escadas e rampas e passa de um andar a outro. **Navigation link** acrescenta um pulo, uma escada de mão ou uma porta que pode ser trancada.

![O caminho que contorna uma parede de tiles, desenhado no Studio](/game/studio-tile-route.webp)

## Comportamento em linhas simples

Adicione **Brain** a um objeto que já tem uma patrulha.

%%code 1%%

A cada passo, ele lê as linhas de cima para baixo e executa a primeira que se aplica. `distance` é a distância até o alvo, e `home`, a distância até o ponto de partida. Os outros valores quem cria é você:

%%code 2%%

| Linha | O que faz |
| --- | --- |
| `first`, `repeat 3`, `within 2` | Usar a primeira que der certo, repetir três vezes, desistir depois de dois segundos |
| `patrol`, `stand`, `return` | Percorrer as paradas, ficar parado, voltar |
| `chase 1.5`, `flee 8` | Ir até o alvo ou fugir dele |
| `wait 0.8`, `play attack` | Esperar, mandar um sinal ao animator |
| `set anger 1`, `say hit`, `ask gate` | Guardar um valor, avisar o jogo, esperar a resposta dele |

![As linhas de um guarda no Studio](/game/studio-brain.webp)

Com o jogo rodando, o Studio destaca a linha que está em execução.

## Muitas unidades

Para um jogo de estratégia, `ai::crowd` seleciona unidades com um retângulo, reserva a cada uma um lugar no destino e as move sem que fiquem umas por cima das outras.

%%code 3%%

## Fases geradas por uma seed

%%code 4%%

A mesma seed gera a mesma masmorra em qualquer dispositivo. Todas as células abertas são conectadas, e `start` e `end` ficam longe um do outro. `Plan::caves` cria cavernas. `Dice` também sorteia recompensas com `weighted` e pode ser salvo com o jogo.
