<!-- english: fe30b4b62744 -->
# Studio

O Studio é o editor. Ele roda no macOS e no Windows.

%%code 1%%

![Studio com uma cena 2D: a lista de objetos à esquerda, a cena no meio e as configurações à direita](/game/studio-2d.webp)

No meio fica a mesma view que o seu jogo usa, então o que você vê é o que o jogo mostra. À esquerda, a lista traz todos os objetos e a hierarquia deles. À direita ficam as configurações do objeto selecionado. Arquivos, mensagens e a linha do tempo ficam embaixo.

## Trabalhe em uma cena

- **Create** tem formas, luzes, terreno, água, um jogador, controles de toque e muito mais.
- Arraste as setas, os anéis e os quadrados para mover, girar e mudar a escala. Ao desfazer, o arraste inteiro é revertido.
- Digite os números ou arraste o nome de um eixo.
- **Frame selected** enquadra o objeto selecionado.
- <kbd>⌘K</kbd> ou <kbd>Ctrl K</kbd> encontra qualquer comando pelo nome.

Há dois conjuntos de atalhos, escolhidos no topo: em **W E R** cada tecla seleciona uma ferramenta, e em **G R S** a mudança começa assim que você aperta a tecla.

| | W E R | G R S |
| --- | --- | --- |
| Mover, girar, mudar a escala | W, E, R | G, R, S |
| Enquadrar o objeto selecionado | F | O ponto do teclado numérico |
| Orbitar | Option ou Alt com o botão esquerdo | O botão do meio |
| Copiar | ⌘D, Ctrl D | Shift D |
| Play | ⌘P, Ctrl P | Espaço |

Você também pode digitar números: `G X 2` e Return move o objeto duas unidades em X.

## Play e Run game

**Play** roda a cena só com o que já vem na engine, como personagens, física e animação. **Run game** roda o seu código Rust e precisa de `--with-game`. Os dois trabalham em uma cópia. Quando você para, a cena está como antes.

Com a cena rodando, você pode

- pausar e avançar um passo do relógio do jogo por vez
- selecionar um objeto e ler a velocidade, os contatos e o que ele está fazendo
- gravar os comandos do jogador e reproduzi-los depois de uma mudança
- abrir o **Profiler** e ver quanto custa cada quadro

![Um modelo animado no Studio, com seus estados e as transições entre eles](/game/studio-animator.webp)

## Veja como fica em um celular

**Free aspect**, abaixo da view, oferece as proporções de celulares e tablets. As linhas mostram onde ficariam o notch e a barra de início. Isso ajuda no layout, mas o desempenho precisa ser medido em um dispositivo de verdade.

![A mesma cena na proporção de um celular](/game/studio-phone-3d.webp)

## Suas próprias configurações

Descreva um componente seu em `game.components.json`, e o Studio mostra os campos dele. No jogo, registre o mesmo nome para ter o seu tipo Rust no objeto.

## Se a janela fechar sem salvar

Enquanto há mudanças não salvas, o Studio mantém um arquivo de recuperação ao lado da cena. Na próxima vez que você abrir o projeto, ele oferece a recuperação.
