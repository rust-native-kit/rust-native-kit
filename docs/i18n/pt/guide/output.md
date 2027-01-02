<!-- english: 7118c683ecca -->
# Impressão e imagens na área de transferência

O pacote `rnkit-output` abre a janela de impressão, copia e cola imagens pela área de transferência e faz capturas da tela do app, no iOS e no Android. Para texto na área de transferência, use [`device::clipboard`](./device.md) do kit.

%%code 1%%

Outros sistemas respondem `OutputError::Unsupported`.

## Imprimir

%%code 2%%

`path` é um PDF no dispositivo. O usuário escolhe a impressora, as páginas e as cópias na janela do sistema. No Android, também dá para salvar o arquivo ali.

Mantenha o arquivo até `print` responder. Isso acontece quando a janela se fecha e nada mais lê o arquivo. Não dá para saber se algo foi impresso, porque os sistemas não informam.

## Imagens na área de transferência

%%code 3%%

`copy_picture` recebe um arquivo PNG. O número diz quantos pixels equivalem a uma unidade da tela. No iOS, com 2.0, outro app mostra a imagem com metade do tamanho em pixels, bem nítida.

`copied_picture` converte em PNG o que outro app tiver posto ali. `own` indica que a imagem foi copiada pelo seu app. Nesse caso, você pode colar o original em vez da imagem. O iOS pede autorização antes de entregar uma imagem de outro app. O Android reduz imagens com mais de 4096 pixels de lado.

No Android, outros apps leem uma imagem copiada por um content provider que o pacote acrescenta ao app. Ele entrega só aquela imagem.

## Captura de tela

`screen_picture().await` captura o que a janela do app mostra agora, sem as barras e janelas do sistema por cima. Vídeos e views protegidas podem aparecer em preto.
