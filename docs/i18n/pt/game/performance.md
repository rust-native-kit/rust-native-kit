<!-- english: c546d87a69ca -->
# Desempenho

## Meça seu jogo

%%code 1%%

O segundo comando reproduz sempre os mesmos comandos do jogador, então dá para comparar duas versões. Ele grava um `frames.html` com cada quadro: regras, desenho e GPU. No Studio, o **Profiler** mostra a mesma coisa enquanto você joga.

Meça no dispositivo em que o jogo vai rodar. A GPU de um computador rápido diz pouco sobre um celular.

Dê nome a uma medida sua, e ela aparece em todos os relatórios:

%%code 2%%

## Se estiver lento

1. Veja de que lado está o gargalo. Reduzir pixels não ajuda se o problema são as regras.
2. GPU: desligue **Shadows** das luzes que ninguém nota, reduza **Distance** da grama ou use `SceneResolution::Auto`.
3. Regras: com muitos corpos, prefira **Box** e **Ball**, e separe em **Layers** o que nunca se encontra.
4. Memória: imagens de 4096 pixels raramente são vistas por inteiro. `"texture": { "max_edge": 1024 }` em `assets.json` limita o tamanho de uma imagem, e `mobile_max_edge` limita só nos celulares.
