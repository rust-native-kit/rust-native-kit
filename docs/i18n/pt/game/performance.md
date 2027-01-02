<!-- english: d7a9e6a9226f -->
# Desempenho

## Meça seu jogo

%%code 1%%

O segundo comando reproduz sempre os mesmos comandos do jogador, então dá para comparar duas versões. Ele grava um `frames.html` com cada quadro: regras, desenho e GPU. No Studio, o **Profiler** mostra a mesma coisa enquanto você joga.

Meça no dispositivo em que o jogo vai rodar. A GPU de um computador rápido diz pouco sobre um celular.

Dê nome a uma medida sua, e ela aparece em todos os relatórios:

%%code 2%%

## Nossos números

MacBook Pro com M1 Pro, 1920 × 1080, High, em um checkout do código-fonte, janeiro de 2027. A CPU e a GPU trabalham ao mesmo tempo, então quem define a taxa de quadros é a mais lenta.

| Cena | CPU | GPU | Quadros por segundo |
| --- | ---: | ---: | ---: |
| 10.000 objetos com sol e sombras | 6,4 ms | 12,2 ms | 84 |
| 3.000 caixas que caem umas sobre as outras | 11,6 ms | 8,4 ms | 87 |
| 64 lâmpadas sem sombras sobre 1.200 objetos | 3,7 ms | 9,1 ms | 114 |
| Cerca de 100 objetos com céu, sombras e metal | 4,0 ms | 9,4 ms | 111 |

Outros programas também usavam a GPU durante os testes, então estes números são um pouco pessimistas.

iPhone 17, colinas com grama, um lago e um personagem, 2622 × 1206:

| Configuração | Quadros por segundo |
| --- | ---: |
| Padrão | 60, sem nenhum quadro atrasado em 1.409 |
| Meta de 120, resolução automática | 118 |

A 120, o celular esquenta em menos de dois minutos e o sistema reduz o desempenho. Por isso o padrão é 60.

## Se estiver lento

1. Veja de que lado está o gargalo. Reduzir pixels não ajuda se o problema são as regras.
2. GPU: desligue **Shadows** das luzes que ninguém nota, reduza **Distance** da grama ou use `SceneResolution::Auto`.
3. Regras: com muitos corpos, prefira **Box** e **Ball**, e separe em **Layers** o que nunca se encontra.
4. Memória: imagens de 4096 pixels raramente são vistas por inteiro. `"texture": { "max_edge": 1024 }` em `assets.json` limita o tamanho de uma imagem, e `mobile_max_edge` limita só nos celulares.
