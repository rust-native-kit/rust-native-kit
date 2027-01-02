<!-- english: cd5f2a846b7a -->
# Luz e paisagem

![Bolas de metal e de plástico, uma escada e pedrinhas diante de uma parede, sob um céu azul](/game/materials.webp)

## Céu e sol

Um projeto 3D novo tem um objeto **World** com **Environment** e **Picture**, e um **Sun**. Gire o sol para levar o céu, a luz e os reflexos do meio-dia ao pôr do sol.

| Environment | O que faz |
| --- | --- |
| Sky from the sun | Um céu de verdade em vez de uma cor só |
| Ambient light | Luz de todos os lados |
| Fog | A cor, onde começa e onde encobre tudo |
| Light beams | Poeira no ar que deixa a luz visível. Em ambientes fechados, custa cerca de um terço a mais. |

Há luzes pontuais, spots e sóis. **Shadows** faz a cena ser desenhada mais uma vez para cada luz, ou seis vezes se a luz for pontual, então ligue só onde faz diferença. Uma cena aceita até 256 luzes.

%%code 1%%

## A imagem

**Picture** é a última etapa antes da tela: conversão da luz intensa em cor, glow, escurecimento dos cantos, cores, foco e motion blur. `player.set_picture(picture)` muda isso enquanto o jogo roda, por exemplo para desfocar o mundo atrás de um menu. Menus e textos continuam nítidos.

## Colinas, grama e água

- **Create → Add 3D terrain** cria um terreno e ativa um pincel. U levanta, J cava, K suaviza, L nivela e B pinta um entre quatro tipos de solo. **Hills** cria uma paisagem com um clique. A colisão segue exatamente o que se vê.
- **Create → Add grass or scattered models** cobre o terreno. A grama só cresce no primeiro tipo de solo, então ao pintar um caminho ela some dali. Escolha um modelo para espalhar árvores e pedras.
- **Create → Add water** enche um vale. Os corpos boiam, os barcos ficam nivelados e os personagens nadam.

%%code 2%%

## Materiais

Selecione uma forma, escolha uma imagem em **Project** e aperte **Assign**. `brick_color` também encontra `brick_normal` e `brick_arm`. O tamanho do padrão é em metros, então uma parede mais longa tem mais tijolos, e não tijolos maiores.

Com **Reflections**, uma forma reflete o que está na tela, como em uma rua molhada ou no mármore. Para metal em ambientes fechados, escolha **Create → Add reflection probe for a room** e ajuste a caixa às paredes.

![Bolas de metal em uma sala vermelha que refletem as paredes](/game/room.webp)

**Create → Add decal on a surface** aplica placas, musgo e marcas de queimado em qualquer superfície.

## Partículas

Fumaça, faíscas e chuva são um **Effect** em um objeto. Nele você define quantidade, direção, duração e as cores inicial e final. O efeito tem seus próprios números aleatórios, então nunca interfere nas regras do jogo.

## 2D

- Sprite sheets com uma grade, e mapas de tiles com colisão. Mapas maiores que a memória são lidos em pedaços conforme a câmera se move.
- **Point light** e **Spot light** também existem em 2D. Paredes e tiles projetam sombras.

## Desempenho

Ofereça `SceneQuality` em um menu do jogo. Ele ajusta sombras, grama, reflexos e efeitos de uma vez. O padrão é High nos computadores e Balanced nos celulares.

%%code 3%%

Menus e textos mantêm a resolução completa. **Draw distance** esconde objetos pequenos e distantes ou troca um modelo por outro mais simples.
