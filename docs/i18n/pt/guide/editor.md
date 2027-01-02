<!-- english: dd96ae4ce283 -->
# Crie seu próprio editor

O pacote `rnkit-editor` liga o teclado a um texto que o próprio app desenha, como uma página com fontes próprias, um slide ou uma célula. Quando o sistema pode desenhar o texto, use [`text_field` e `text_area`](./text-input.md).

%%code 1%%

## Digitar

%%code 2%%

`Typed` é um texto e o que está selecionado nele, de `from` a `to`. O cursor fica em `to`. As posições contam unidades UTF-16, como fazem os teclados dos dois sistemas.

- A closure fornece o texto em que o teclado trabalha. `None` esconde o teclado.
- `on_type` recebe cada mudança, letra por letra. Enquanto `composing` é true, o teclado ainda está montando uma letra coreana ou uma palavra japonesa. Desenhe-a como qualquer outro texto.
- Depois de uma mudança, vale o texto que a closure retornar. Para trocar aspas retas por curvas, por exemplo, basta retornar o texto já corrigido.

A view em si não mostra nada. Coloque-a onde está o cursor, com a altura de uma linha: o sistema põe ao lado dela as sugestões e a lista de um teclado japonês.

## Um documento longo

Forneça o parágrafo do cursor, e não o documento inteiro. Duas chamadas ajudam com o que está em volta:

- `change(old, new, caret)` diz o que foi substituído: de onde até onde, e pelo quê. Aplique isso ao documento.
- `on_delete_at_start` recebe a tecla de apagar quando não há nada antes do cursor. Junte o parágrafo ao anterior.

## O teclado

`on_keyboard` diz quanto da janela o teclado cobre, para que a página possa trazer o cursor para cima dele. O usuário pode fechar o teclado e continuar lendo. Quando ele tocar de novo no texto, mude o número de `recall` para o teclado voltar.

Outros sistemas mostram uma área de texto nesse lugar, o que basta para testar um documento no computador.
