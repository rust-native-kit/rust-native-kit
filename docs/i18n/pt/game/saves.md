<!-- english: 43b4a4539559 -->
# Saves

%%code 1%%

Cada save tem um checksum, e o anterior fica como backup. Se a energia cair no meio da gravação, `load` retorna o anterior e indica isso em `source`.

`SaveWriter` grava em outra thread, então um save grande não trava nenhum quadro.

## Mudar o formato depois

%%code 2%%

Teste a migração com um save da versão que os jogadores têm.

## Tempo fora do jogo

`Away` diz quanto tempo o jogo ficou fechado, até um limite que você define. Serve para uma fazenda que cresce ou uma loja que rende enquanto o jogador está fora. Se o relógio foi atrasado, o resultado é zero.

%%code 3%%
