<!-- english: c6e902a2bd02 -->
# Telas, diálogos e itens

## Menus e HUD

Tudo o que fica por cima do jogo é um **Widget**: textos, botões, imagens, medidores, direcionais e painéis. Escolha **Create → Add HUD button** e posicione-o em relação a uma borda ou ao centro, para que caiba em qualquer tela.

- Um painel organiza os filhos em linha ou em coluna, e **Scroll children** faz uma lista.
- **Several lines** quebra o texto em linhas. Em coreano e japonês, a quebra pode cair dentro das palavras, onde é permitido.
- Teclado e controle já navegam entre os botões, sem você fazer nada.
- Com **Carry as** e **Accepts**, o jogador pode arrastar itens de um lugar para outro.

%%code 1%%

Busque o botão uma única vez com `player.button("Resume")`.

## Diálogo

Escreva personagens, itens e missões em um só arquivo de texto e registre-o com o tipo `story`.

%%code 2%%

1. No Studio, escolha **Add dialogue panel**. Mude a aparência à vontade, mas mantenha os nomes das partes.
2. Adicione **Talker** ao personagem e escreva `elder` em **Talk**.

Em um projeto novo, isso funciona sem código. O herói fica parado durante a conversa.

Se houver erros, você vê o arquivo e a linha antes de o jogo começar. O Studio também tem um editor para esses arquivos.

| Linha | O que faz |
| --- | --- |
| `Name: words` | Fala de um personagem. `: words` é o narrador. |
| `> words`, `> [gold >= 10] words` | Uma resposta do jogador, e uma que tem um requisito |
| `if herb, not herbs.done` … `else` | Todas as condições precisam ser verdadeiras |
| `give`, `take`, `set` | Mudam itens e números |
| `start`, `finish` | Missões. `finish` recolhe os itens e dá a recompensa. |
| `tell open_gate` | Chama o seu código, em `ProjectScene::told` |

## Itens e inventário

`Progress` guarda o inventário, os números, as missões e as conquistas. Salve-o junto com o jogo.

%%code 3%%

**Add bag panel** cria um inventário com 24 espaços, que abre com a tecla I. Arraste para mover ou juntar itens.

## Outros idiomas

A própria frase que você escreveu serve de chave. Registre `{ "Herb": "약초" }` com o tipo `texts` e o id `texts.ko`, e chame `book.speak("ko")`. Sem tradução, a frase aparece como foi escrita. `book.texts().template(&book.story)` gera o arquivo para quem vai traduzir.

## Conquistas

%%code 4%%

`progress.new_achievements(&book.story)` avisa uma única vez sobre cada conquista. A partir daí, você pode enviá-las ao [Game Center e ao Google Play](/guide/scores).
