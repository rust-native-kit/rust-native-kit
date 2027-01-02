<!-- english: b6753f7ca1e3 -->
# Use sua própria engine

O pacote `rnkit-gl` é uma view em que a sua própria engine desenha com OpenGL ES 3, no iOS e no Android. Serve para um mapa, um jogo, escrita à mão ou os quadros de um codec. Para linhas e formas de um app comum, [`canvas`](./drawing.md) é mais simples.

%%code 1%%

O pacote é dono do contexto, dos framebuffers e do relógio da tela. Ele não sabe nada sobre o que você desenha.

## Desenhar

%%code 2%%

`draw` roda quando a cena ou o tamanho muda, e não a cada quadro. O framebuffer já está vinculado e o viewport já está definido. A view é transparente onde nada é desenhado.

Todas as views de um mesmo tipo de engine compartilham uma engine e um contexto, então uma textura é carregada uma só vez. `surface` é o número da view. Use-o como chave para guardar o que é só daquela view, e libere tudo em `close`.

| Resposta de `draw` | |
| --- | --- |
| `Frame::Done` | A view mostra a cena inteira |
| `Frame::Again` | Mostra tudo, mas desenhar mais uma vez melhoraria o resultado |
| `Frame::Partial` | Falta uma parte. O próximo quadro continua com ela |
| `Frame::Lost` | A engine não serve mais. O kit abre uma nova |

`Partial` evita que uma cena grande trave a tela: carregue o que couber em alguns milissegundos e responda `Partial` até que tudo esteja lá.

## Animação

Responda `true` em `Engine::moves` para uma cena que se move. A view então envia o tempo de cada quadro por `tick`, em milissegundos. Deixe a tela mudar a cena ali e responda `false` assim que nada mais se mover. Uma view que pede quadros sem parar gasta bateria.

## Pixels sem uma view

`rnkit_gl::pixels::<Paint>(page, width, height).await` desenha uma cena na memória, para uma miniatura ou um arquivo. A engine responde com `Engine::pixels`: quatro bytes por pixel a partir do canto superior esquerdo, com as cores multiplicadas pelo alfa. Chame-o a partir de uma função [`#[api]`](./api-functions.md) `async`.

## Quando o sistema toma o contexto

Android e iOS podem tirar o contexto do app, principalmente quando ele está atrás de outros. O kit chama `lost` e descarta a engine, depois abre uma nova e desenha outra vez. Não apague texturas nem programas depois de `lost`: os números deles não pertencem a ninguém, ou já pertencem ao próximo contexto.

## Threads

O iOS chama a engine na thread principal. O Android tem uma thread para cada tipo de engine. A cena vai para lá, e por isso ela é `Send`. Não guarde a engine em statics.

Outros sistemas mostram uma view vazia, e `pixels` responde `None`.
