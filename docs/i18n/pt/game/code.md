<!-- english: d00d3449595a -->
# Como um jogo funciona

Um jogo é uma struct que implementa `GameScene`. `update` é chamado a cada passo do relógio do jogo.

%%code 1%%

Todo projeto novo já tem uma struct dessas, a `ProjectScene`. Ela também cuida da troca de cenas, dos diálogos, do inventário e do som. Acrescente os seus campos a ela.

## Dois relógios

As regras rodam 60 ou 120 vezes por segundo de jogo. Já a tela desenha quando pode. Entre dois passos, a engine interpola as posições, então o movimento fica suave com qualquer taxa de atualização.

É por isso que `update` não recebe o tempo desde o último quadro. `ctx.delta()` é a duração de um passo e nunca muda. Um pulo tem a mesma altura em um celular lento e em um computador rápido.

## ScenePlayer

O player guarda uma cena em execução. O que você muda nele não altera o arquivo salvo.

| Você quer | Chame |
| --- | --- |
| Encontrar um objeto | `doc.find("Door")` uma vez, no início |
| Ler onde ele está | `player.node(id)` |
| Movê-lo | `player.move_by(id, offset)`, `player.set_local(id, transform)` |
| Escondê-lo | `player.set_visible(id, false)` |
| Empurrar um corpo | `player.apply_impulse(id, impulse)` |
| Saber quem encostou em quem | `player.collisions()`, `player.touching(id)`, `player.contacts(id)` |
| Mudar luz, água ou uma superfície | `player.set_light(..)`, `player.set_water(..)`, `player.set_surface(..)` |
| Saber se um botão foi apertado | `player.ui().clicked(button)` |

No Studio, **Copy Rust** copia a linha que encontra o objeto selecionado.

## Comunicação com o app

`Command` é o que chega de fora ao jogo, e `Event` é o que o jogo manda para fora. [Um jogo dentro de um app](./apps.md) usa os dois.

%%code 2%%

## Operações demoradas

`Later` executa uma requisição enquanto o jogo continua. Serve para compras, placares e chamadas ao seu servidor.

%%code 3%%

Se ele for descartado, a requisição é interrompida.

## Teste o jogo

`SceneTest` roda uma cena sem janela, na velocidade máxima do computador.

%%code 4%%

Aperte botões com `click_button`, toque com `tap` e leia eventos com `take_events`. `rnkit game test` roda todos os testes do projeto.

Alguém mostrou um bug a você? Grave os comandos no Studio com **Input → Record** e reproduza-os em um teste:

%%code 5%%

## Por baixo, o Bevy

A engine é construída sobre o [Bevy](https://bevy.org), e `rnkit_game::bevy` é a mesma versão que ela usa. Você pode acrescentar sistemas com `ScenePlayer::configure` e plugins gráficos em `GameScene::install`. A maioria dos jogos não precisa de nenhum dos dois.
