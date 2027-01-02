<!-- english: bb223f3743fc -->
# Amostras de áudio e vídeo

O pacote `rnkit-av` entrega ao app as amostras do microfone, toca amostras que o app produz e grava vídeos a partir de pixels. Para tocar um arquivo ou gravar em um, use [`rnkit-media`](./media.md).

%%code 1%%

Ele funciona no iOS, no macOS e no Android. Os outros sistemas respondem `AvError::Unsupported`.

## Ouvir

%%code 2%%

%%code 3%%

As amostras chegam em um canal, na taxa que você indicar, seja qual for a que o dispositivo usa. `heard()` conta as amostras recebidas. Chame-o de tempos em tempos, por exemplo para mostrar a duração na tela: no iOS, ele também retoma a gravação depois de uma ligação. Descartar `voice` joga tudo fora.

## Tocar amostras

%%code 4%%

A closure roda em uma thread de som sempre que o dispositivo precisa de mais. Ela preenche todas as amostras que recebe, de -1 a 1. Não espere dentro dela: nada de arquivos, de rede nem de um lock que outra thread segure por muito tempo.

O segundo argumento é o tempo até que a primeira dessas amostras seja ouvida. Um player mostra a imagem correspondente depois desse tempo. Sem isso, a voz sai fora de sincronia com os lábios. Com um fone Bluetooth, esse tempo é longo.

## Gravar um vídeo

%%code 5%%

O vídeo é um MP4 com H.264 e AAC, gravado pelo codificador do dispositivo. Cada pixel da imagem tem vermelho, verde, azul e um quarto byte, que é ignorado. O som tem dois canais a `FILM_RATE`.

- Trabalhe em uma thread separada. `picture` e `sound` esperam enquanto o codificador está ocupado. `takes_picture` e `takes_sound` dizem se haveria espera, para que você possa desenhar a próxima imagem enquanto isso.
- Mantenha o som um pouco à frente da imagem. Alguns codificadores param de aceitar um até receberem o outro.
- `AvError::Unsupported` significa que o dispositivo não tem codificador para esse tamanho. Tente um menor.
- Um vídeo descartado antes de `finish` apaga o próprio arquivo.

`decode_sound(path)` lê um arquivo de som, ou o som de um vídeo, e o transforma em amostras para `FilmWriter::sound`.
