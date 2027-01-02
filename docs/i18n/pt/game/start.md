<!-- english: 047db96bfa63 -->
# Seu primeiro jogo

Você precisa do Rust 1.97.1 ou mais recente. No Mac, instale o Xcode. No Windows, as ferramentas de build de C++ do Visual Studio.

%%code 1%%

Na primeira vez, a engine inteira é compilada, e isso leva alguns minutos. Depois, só o seu código é recompilado. Abre-se uma janela com um chão e um personagem: ande com W, A, S e D e pule com a barra de espaço.

## Escolha um ponto de partida

| Comando | O que vem no projeto |
| --- | --- |
| `rnkit game init walk --dimension 3d --player` | Um personagem, um chão e uma câmera que acompanha |
| `rnkit game init walk --dimension 3d --player --landscape` | O mesmo, com colinas, grama e um lago |
| `rnkit game init hop --player` | Um jogo de visão lateral, com um personagem que corre, pula e dá dash |
| `rnkit game init hop --player --tiles` | O mesmo, sobre um chão de tiles que você pinta |
| `rnkit game init room --multiplayer` | Dois jogadores, regras compartilhadas e um servidor |
| `rnkit game init empty` | Só uma forma, o resto é com você |

Junto com `--player`, use `--touch` para ter um direcional e botões na tela. Com `--hz 120`, as regras são calculadas 120 vezes por segundo, em vez de 60.

## Faça uma mudança

Abra a cena no Studio, o editor da engine. Ele é instalado na primeira vez que você usa o comando.

%%code 2%%

1. Selecione **Player** na lista à esquerda.
2. Mude **Jump height** à direita e aperte Return.
3. Aperte **Run game**. O jogo já abre com a mudança, mesmo sem salvar.
4. Aperte **Stop game**. Se gostou do resultado, aperte **Save**.

`--with-game` compila e executa o código Rust do projeto. Não use essa opção ao abrir um projeto em que você não confia.

## Crie uma regra

As regras ficam em `src/lib.rs`. `ProjectScene::update` é chamado uma vez a cada passo do relógio do jogo. Este trecho abre uma porta enquanto o personagem está em cima de uma placa:

%%code 3%%

A placa é um **Rigid body** com **Fixed** e **Sensor**. A porta tem um **Tween** que a move para cima, com **Start playing** desligado.

Busque os objetos pelo nome uma única vez, no começo da cena, e guarde o resultado:

%%code 4%%

## Teste

%%code 5%%

O comando roda a cena sem abrir janela. Todo projeto novo já vem com um teste de um segundo. Com `--player`, vem mais um, em que o personagem anda, dá meia-volta e pula duas vezes.

## Distribua

%%code 6%%

O comando mostra onde o app foi gerado. Para celulares, ícones e lojas, veja [Publicar um jogo](./release.md).

## Se algo não funcionar

%%code 7%%

`FIX` aponta um arquivo e o que mudar nele. `NOTE` avisa sobre algo opcional.
