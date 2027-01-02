<!-- english: cd09a82ba1c2 -->
# Texto e imagens em pixels

O pacote `rnkit-raster` mede e desenha letras com as fontes do sistema e lê arquivos de imagem, para um app que põe os pixels na tela por conta própria, como com [`rnkit-gl`](./gl.md). O texto de uma tela normal não precisa de nada disso.

%%code 1%%

## Medir uma linha

%%code 2%%

Todas as medidas são para letras de tamanho 1. Multiplique-as pelo tamanho desejado. As letras ficam nos mesmos lugares em qualquer tamanho, então uma linha que você quebrou uma vez continua igual em todo nível de zoom.

`positions` tem uma posição para cada unidade UTF-16 e uma para o fim. As unidades de uma mesma letra, como as de um emoji, compartilham a posição.

Se a família não existe no sistema, vale a fonte padrão dele. As fontes em `assets/fonts` do app funcionam [pela família](./fonts.md).

## Desenhar uma linha

%%code 3%%

`left` e `top` levam do início da linha de base ao primeiro pixel. Cada pixel é um byte que diz quanto dele está coberto, então uma única textura serve para todas as cores. Com emoji, `color` é true e um pixel tem quatro bytes.

Guarde o que já desenhou. Uma textura com as letras de uma página é muito mais rápida do que desenhá-las a cada quadro.

## Ler uma imagem

`decode(file, width, height)` produz uma imagem exatamente do tamanho pedido. `decode_photo(file, most)` gira uma foto para a posição em que foi tirada e mantém as proporções, com cerca de `most` pixels. Os dois recebem os bytes do arquivo e leem o que o sistema lê: PNG, JPEG, GIF, WebP e, em dispositivos atuais, HEIC. Para qualquer outra coisa, respondem `None`.

Os dois são lentos com uma foto grande. Chame-os em uma thread separada.

## Outros sistemas

macOS, Windows e a web medem as letras por uma média, não desenham nada e não leem imagens. Em um teste no computador dá para rodar um layout, mas não para compará-lo com o de um dispositivo.
