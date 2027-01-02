<!-- english: 15ccfff3ecf4 -->
# Rolagem

Como usar a view de rolagem da plataforma, controlar a posição e lidar com os gestos.

Use `scroll_view(content)` para um formulário, card ou barra de ferramentas já montado. Ela recebe um filho, e a plataforma cuida da medição, dos gestos e da inércia. O viewport padrão tem 300 × 192 unidades lógicas, é vertical e mostra os indicadores. Escolha um tamanho positivo e limitado com `.viewport(width, height)`. Para uma coleção grande, use [list](lists.md), que já rola e recicla as linhas.

%%code 1%%

- `.on_scroll` informa os valores `offset` e `max_offset` quando mudam, em unidades inteiras e já dentro dos limites. `progress()` retorna uma fração de 0 a 1, ou 0 quando não há o que rolar. `.on_reach_start` e `.on_reach_end` disparam uma vez a cada chegada à borda. Começar em zero ou não ter o que rolar não dispara a paginação. O host só informa a rolagem se você usar um desses callbacks, incluindo os de borda.
- Peça o `.handle()` dentro de uma tela ou componente antes de mover a view. Chamadas repetidas retornam o mesmo handle do escopo. Use `scroll_to(offset)`, `scroll_to_start()` ou `scroll_to_end()` para saltos imediatos. O último destino de um lote roda depois das gravações de conteúdo. O handle deixa de funcionar quando o dono é descartado.
- No iOS e no Android, um `scroll_to_end()` vertical mantém o último item à vista quando o teclado muda a altura do viewport. Rolar para outro lugar ou pedir outra posição desfaz isso. Para mensagens novas, peça o fim de novo depois de atualizar o conteúdo. Uma view de rolagem comum começa no topo. Veja a [verificação de layout no celular](../../scripts/layout/README.md#keep-the-end-of-a-conversation-visible-on-a-phone).
- O [exemplo funcional](../../examples/counter/src/scroll.rs) usa uma barra de ferramentas horizontal dentro de um conteúdo vertical. Salte para o último dia e aperte o botão de salvar sobreposto para mudar a paleta e a forma dele. O Android também guarda as duas posições ao substituir a Activity. O comportamento de gestos aninhados no mesmo eixo depende da plataforma.
- Rode `cargo run --locked -p counter --example macos -- --scroll`, abra `#scroll` no site do contador ou abra o contador no iOS com `-scroll`. Com o APK de debug instalado no Android, use `python3 examples/counter/hosts/android/check.py emulator-5554 --scroll`. No Windows, rode `--scroll --check` e `--rust --scroll --check`.

No iOS e no Android, um botão dentro de uma view de rolagem reage na hora ao toque e volta ao normal quando o dedo começa a rolar. No iOS, `delays_content_touches(true)` traz de volta a pequena espera do UIKit, e `can_cancel_content_touches(false)` impede que a view de rolagem cancele um controle que já acompanha um toque. Um gesto rápido pode começar e terminar dentro de um mesmo controle. O reconhecedor nativo decide se é rolagem antes de entregar o fim do toque, para evitar que o botão seja acionado sem querer.

## Controlar a rolagem a partir de uma view interna

Uma linha nem sempre conhece o handle da view de rolagem em volta dela. Estes modificadores agem sobre a mais próxima, que também pode ser a de um sheet com altura definida.

%%code 2%%

| Modificador | Efeito |
| --- | --- |
| `.reveal(when)` | Rola o mínimo necessário para a view aparecer, cada vez que `when` passa a true. Espera até a view ter o seu lugar, então funciona para uma linha recém-adicionada. |
| `.hold_scroll(when)` | Mantém o conteúdo parado enquanto `when` é true, mesmo com um dedo já na tela. Use para uma linha que o dedo está carregando. |
| `.scroll_to_start_on(value)` | Volta ao início cada vez que `value` muda. Use quando outra página toma o lugar do conteúdo. |

Sem uma view de rolagem em volta, eles não fazem nada. No Mac e no Windows não há dedo para segurar, então `.hold_scroll` não tem efeito.

## Puxar para atualizar

`.refresh(refreshing, load)` permite puxar o conteúdo para baixo. `load` roda nesse momento, e a plataforma mostra o próprio indicador de atividade enquanto `refreshing` for true.

%%code 3%%

| Plataforma | O que o usuário vê |
| --- | --- |
| iOS | o controle de atualização do sistema |
| Android | o layout de puxar para atualizar do AndroidX em volta da view de rolagem |
| macOS, Windows, Web | nada: não há esse gesto, e `load` nunca roda. Ofereça um botão. |

Uma `scroll_view` vertical e uma [`list`](lists.md#pull-to-load-again) têm esse recurso.

## Mudanças no adaptador de rolagem

Recompile os hosts nativos com a biblioteca Rust correspondente. Renderizadores personalizados implementam `Renderer::scroll_to` e tratam `Kind::Scroll`. Os transportes de comandos do Android e do Windows usam o opcode de criação 12. O campo de gap, que ali não é usado, guarda nos bits 0–4 horizontal, indicadores, observação, rolagem aninhada do Android e encadeamento do Windows. Os bits 5–6 codificam o overscroll do Android: padrão, sempre, se o conteúdo rolar ou nunca. O opcode 13 leva uma posição i64 little-endian, e -1 seleciona o fim. Envie o movimento observado por `Connections::scrolled` e chame `save_scroll` antes de reconectar um host substituível, incluindo os painéis não observados. Restaure as posições depois de anexar todos os filhos. Quem escreve controles de baixo nível com `Attributes::foreground` agora passa `Some(Prop::Fixed(color))` ou uma propriedade dinâmica.
