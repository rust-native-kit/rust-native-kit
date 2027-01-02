<!-- english: d1d9155c22c2 -->
# Física

Adicione **Rigid body** a um objeto.

| Movimento | Para quê |
| --- | --- |
| Dynamic | Cai, é empurrado |
| Fixed | Chãos e paredes |
| Kinematic | Segue o próprio movimento e carrega outros objetos: elevadores, portas |

**Sensor** detecta outros objetos sem bloqueá-los: moedas, chegadas, armadilhas. Objetos 2D e 3D nunca colidem entre si.

## Impulsos e contatos

%%code 1%%

`contacts` só tem custo quando você chama.

## A forma de colisão

| Forma | Para quê | Tempo para 400 objetos |
| --- | --- | ---: |
| Box | Quase tudo | 0,55 ms |
| Ball | Objetos pequenos em grande quantidade | 0,66 ms |
| Cylinder | Barris, colunas | 1,60 ms |
| Hull of the model | Pedras, móveis | 3,32 ms |
| Every triangle | Solo fixo com cavernas e depressões | |

Os tempos são a mediana de um passo a 60 Hz em um MacBook Pro com M1 Pro, com os objetos sobre um chão irregular de 8.192 triângulos.

**Auto fit** ajusta o colisor à forma ou à imagem. Para uma mesa ou um carro, adicione filhos com um **Collider**. Eles passam a fazer parte do corpo mais próximo acima na hierarquia.

## Juntas

Adicione **Joint** e escolha a que o objeto se conecta. Se não escolher nada, ele fica preso ao mundo.

| Junta | Para quê |
| --- | --- |
| Hinge | Portas, rodas, pêndulos |
| Slider | Elevadores, gavetas |
| Ball | Correntes, ragdolls |
| Fixed | Partes que se soltam ao quebrar |
| Rope | Uma distância máxima |
| Spring | Suspensões, elásticos |

Hinge e Slider aceitam limites e motor. Qualquer junta pode ter uma **Break force**, em newtons.

%%code 2%%

Um motor com velocidade 0 funciona como freio.

## Quando a física se comporta mal

- **O objeto atravessa o chão.** Ele e o chão precisam de um corpo da mesma dimensão, e **Layers** e **Mask** têm de combinar nos dois. `rnkit game doctor` verifica isso.
- **O objeto é rápido e atravessa uma parede.** Ligue **CCD** nele.
- **Pause** no Studio e selecione o objeto. Linhas laranja mostram onde há contato e com que força.

Pilhas grandes são calculadas em até quatro threads. O resultado não muda com o número de threads.
