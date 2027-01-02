<!-- english: 97c9ed744c7d -->
# Layout

Linhas, colunas, tamanhos, espaços, camadas e conteúdo que aparece e some.

As duas primeiras linhas usam a aparência de botão do sistema. A terceira define um preenchimento sólido, a cor do título e o raio dos cantos no mesmo tipo de botão nativo. A plataforma continua cuidando da entrada e do foco, e as restrições de layout são as mesmas em todas elas. A área realmente pintada de um controle padrão pode ser menor que o retângulo de layout dele.

Use `.gap()` para o espaço entre irmãos, `.padding()` para um espaço interno uniforme em uma pilha e `.min_width()` ou `.min_height()` para limites mínimos. As medidas são unidades lógicas inteiras (pt, dp, DIP ou CSS px). Medir o texto e definir a posição final cabe a cada host. Tamanhos não especificados usam a medida natural do host, e os botões em celulares mantêm a área mínima de toque. As pilhas centralizam os filhos no eixo secundário por padrão. Para distribuir o espaço que sobra no eixo principal, dê peso aos filhos.

## Limites da janela e da página

Quando a raiz é uma linha, uma coluna, um overlay ou uma view de rolagem, o host dá a ela o espaço disponível na janela ou na página. Dimensões fixas e um `.viewport(width, height)` explícito na rolagem têm prioridade. Use `.intrinsic()` para manter um contêiner raiz no tamanho do conteúdo. Pilhas aninhadas e controles individuais mantêm as medidas normais.

%%code 1%%

O conteúdo de uma tela evita sozinho o relógio, o indicador de início e os recortes, e o fundo chega até as bordas. O conteúdo acima mantém pelo menos 16 unidades lógicas de cada lado, e uma margem segura inferior de 34 pontos gera 34 pontos de padding embaixo. Coloque `.edge_to_edge()` no contêiner externo para preencher a tela inteira, como em um mapa ou uma foto. Em um `stack!`, as camadas com `.fill()` chegam às bordas, e o conteúdo de cada uma respeita a área segura.

Para cuidar das bordas você mesmo, aplique `.safe_area()` a uma linha, coluna ou overlay, ou escolha as bordas com `.safe_top()`, `.safe_bottom()` e `.safe_horizontal()`. Uma tela que começa com um deles, ou que lê `environment().safe_area()`, não recebe padding automático. Aplique cada borda uma única vez em cada caminho da árvore de views. Hosts embutidos e apresentações nativas podem já reservar espaço. Antes da API 30, o Android mantém o ajuste de janela do sistema.

O teclado virtual segue uma política separada das áreas seguras. Use [`.keyboard_overlay(|| true)`](text-input.md#the-keyboard-on-a-phone) na pilha raiz para manter a página com a altura inteira durante a digitação.

Ao redimensionar, o host mede e posiciona as mesmas views. Para uma rolagem vertical com rodapé, use `scroll_view(col! { body, view().grow(1), footer }.fill())`. A coluna preenche uma área visível pequena e rola quando o conteúdo precisa de mais espaço. Para o espaçamento, use uma propriedade reativa, e deixe `switch_view` para mudanças de estrutura. Usar as dimensões da janela como chave de um formulário descarta os campos nativos a cada redimensionamento.

### Manter a largura da página depois de uma recarga

A [página do modelo inicial](../../tools/rnkit-build/templates/app/src/components/page.rs) usa 20 unidades de padding de cada lado. Dentro do padding, `.fill_width().max_width(480)` deixa o pai definir a largura já na primeira passada de layout. Um botão com `.fill_width().height(52)` acompanha a página quando a janela muda de tamanho. Isso também funciona dentro de um painel menor.

A primeira chamada a `environment().width()` pode retornar zero, antes de o host informar o tamanho. Um `.width(...)` fixo calculado nesse momento fica com o valor inicial. O mesmo vale para `.bind_width(...)` e `.bind_dimensions(...)` quando `rust_native::LIVE_SIZING` é false, o que inclui o código de tela que roda na VM de desenvolvimento ou de atualização. Builds diretos para macOS, WinUI e navegador aceitam medidas ligadas ao vivo. Para uma página redimensionável em todos os hosts, use preenchimento, padding e tamanhos máximos nativos.

### Atualizar projetos antigos

Em projetos gerados antes da 0.1.7, faça o merge da [configuração da activity do Android](../../tools/rnkit-build/templates/hosts/android/src/main/AndroidManifest.xml) para manter a activity viva durante a rotação. Mantenha o [fundo raiz do iOS](../../tools/rnkit-build/templates/hosts/ios/App.swift) se ele já estiver definido. Um [host web](../../tools/rnkit-build/templates/hosts/web/index.html) personalizado precisa de uma raiz com limites e de `viewport-fit=cover` para conteúdo de borda a borda.

## Filhos

Use `.fill()`, `.fill_width()` e `.fill_height()` para esticar dentro de um pai com limites. Uma camada preenche o espaço dentro do padding do pai e das próprias margens. Em uma coluna use `.fill_width()`, e em uma linha use `.fill_height()`. Use `.grow(1)` para dividir o eixo principal com os irmãos. Uma largura, altura ou mínimo definido depois cancela o preenchimento naquele eixo. Um mínimo definido antes continua valendo quando você acrescenta o preenchimento. Veja [preenchimento e limites fixos](../../scripts/layout/README.md#fill-and-fixed-bounds).

O [seletor de cores](../../examples/counter/src/swatches.rs) usa `.align(Align::End)` em uma linha para alinhar embaixo. Em uma coluna, início e fim seguem a direção de leitura. `.padding_x(8)`, `.padding_y(12)` e `.padding_edges(start, top, end, bottom)` funcionam em pilhas e overlays. Em cada borda vale a última definição. O padding é medido por dentro da borda desenhada.

A [prévia de leitura](../../examples/counter/src/spacing.rs) muda o espaçamento, o padding uniforme e o tamanho da letra sem trocar o campo de texto nativo. Uma medida fixa não precisa de assinatura. Quando o estado muda, só o layout ou estilo afetado é enviado ao host.

Os três contêineres aceitam padding fixo ou reativo. Ligue o mesmo valor a todas as bordas com `.padding(edge)`, ajuste um eixo com `.padding_x(edge)` ou misture valores com `.padding_edges(edge, 6, move || edge.get() + 4, 10)`. Cada definição posterior substitui a anterior nas bordas que afeta. Veja o [exemplo de margens ao vivo](../../scripts/layout/insets.rs).

%%code 2%%

`view()` cria um contêiner vertical. Os [testes de aparência](../../crates/rust-native-kit/tests/appearance.rs) exercitam esse padrão com um fundo reativo. Mudanças de cor atualizam a superfície existente. Um lote que termina na cor original não envia nenhuma atualização de pintura.

%%code 3%%

O teste de navegador verifica três tamanhos de viewport e fontes raiz de 16, 20 e 32 pixels CSS. No macOS, ele também roda o comando de medição do AppKit abaixo e compara os 13 retângulos de alinhamento no tamanho de fonte padrão. Os centros e as larguras dos textos têm tolerância de meia unidade. As alturas de linha, que dependem da fonte, precisam caber nas linhas do layout. Essa comparação usa retângulos lógicos e não mede o tempo dos quadros.

%%code 4%%

## Linhas e colunas proporcionais

%%code 5%%

Dê à linha uma largura limitada, ou à coluna uma altura limitada. Itens sem peso mantêm o tamanho natural ou explícito. `spacer()` ocupa uma parte. Coloque `.grow(weight)` por último em qualquer filho direto de uma linha ou coluna. Com zero, o filho fica sem peso. No segundo exemplo, as 258 unidades restantes se dividem em 86 e 172. Um mínimo e as restrições do controle nativo podem afetar a divisão quando falta espaço. Para uma distribuição proporcional, não especifique a medida no eixo principal. Modificadores de tamanho em um `#[component]` valem para o controle raiz dele e não criam uma view pai.

Os mecanismos nativos são restrições proporcionais do Auto Layout, pesos do LinearLayout no Android, faixas de Grid no WinUI e flex no CSS. Pilhas comuns do WinUI continuam usando StackPanel. Abra o [exemplo](../../examples/counter/src/shares.rs) com `--shares` ou `#shares` na web. É preciso um adaptador correspondente. O bit 6 das flags de layout põe um peso na palavra de margens, e o bit 7 marca a pilha pai.

## Conteúdo condicional

%%code 6%%

Use `when(condition, build)` para mostrar ou esconder uma view. Sem `otherwise`, a região vazia mantém o espaço entre os irmãos em volta.

Quando o conteúdo inclui um painel com rolagem, dê à região um tamanho nos **dois eixos**. Em cada eixo, serve uma medida fixa, uma medida ligada a estado, fill ou uma parte proporcional do pai. Um mínimo sozinho não basta, porque o conteúdo ainda pode crescer. O RNKit passa a área resultante para o ramo ativo de `when` ou `switch_view`, preservando as medidas explícitas dos filhos e `.intrinsic()`. Neste exemplo, só a área de rolagem ocupa a altura que sobra.

%%code 7%%

A largura ligada a estado, acima, recolhe o espaço reservado nos hosts com medidas ao vivo. Nos hosts que só leem a largura inicial, coloque a estrutura que muda dentro de uma região com chave. Para um conjunto grande de dados, use `list` para reaproveitar as linhas visíveis.

Use `switch_view` para mostrar a view que corresponde a um valor, como a página selecionada ou o ID de um registro.

%%code 8%%

A região chama o builder uma vez com o valor atual. Enquanto o valor for igual, ela mantém o mesmo filho, com os campos de entrada e o estado local. Quando o valor muda, ela descarta esse filho e constrói outro. Deixe fora do builder o estado compartilhado, como o rascunho acima. Voltar ao valor anterior cria um estado local novo. Use `tabs()` para manter telas separadas vivas.

O runtime avalia os seletores dos pais antes dos seletores e das gravações dos filhos. Um lote que volta à mesma chave deixa os controles intactos. Leia dentro de closures de propriedade os valores que devem mudar sem substituir a view. Veja [regiões](../../examples/counter/src/regions.rs) e rode `cargo run --release -p counter --example region_cost` para medir só a parte em Rust.

## Filhos sobrepostos

%%code 9%%

`stack!` coloca o primeiro filho atrás. O contêiner nativo se ajusta ao maior filho em cada dimensão, mais o padding, respeitando o tamanho mínimo declarado e o espaço disponível. A posição padrão é o centro. Defina uma posição comum com `.align()` e use `.at()` em um filho para mudar só a dele. Em um componente, a posição é aplicada ao primeiro controle nativo, sem criar um contêiner extra. Quando quiser sequência e espaçamento, use `row!` ou `col!`.

| Início | Centro | Fim |
|---|---|---|
| TopStart | Top | TopEnd |
| Start | Center | End |
| BottomStart | Bottom | BottomEnd |

Início e fim seguem a direção de leitura. São nove posições distintas. A plataforma cuida da medição e da detecção de toques. Um filho ainda pode ter comportamento próprio da plataforma, como controles desativados, uma posição z personalizada ou uma view nativa que intercepta a entrada.

## Posições exatas em uma pilha

%%code 10%%

- Aplique tamanho, pintura e handlers de eventos antes dos modificadores de camada. O resultado vai direto para `stack!` ou para `.child()` em um overlay.
- `.inset().start(8).top(6).end(8).bottom(4)` reserva espaço em volta de um filho. Uma borda omitida vale zero. Essas medidas lógicas inteiras contam no tamanho medido do pai. Em cada borda vale a última definição.
- `.offset(dx, dy)` acrescenta um deslocamento físico depois do alinhamento. x positivo vai para a direita e y positivo vai para baixo. Vários offsets se somam. `.offset_by(move || (dx.get(), dy.get()))` liga o deslocamento ao estado.
- `.position(x, y)` alinha o canto superior esquerdo do filho ao canto superior esquerdo físico da área de conteúdo e soma o deslocamento informado. A origem inclui o padding do pai e as margens do filho. Ela continua à esquerda em layouts da direita para a esquerda. O tamanho do controle nativo sem deslocamento ainda entra na medição. O movimento em si não altera o tamanho medido. Reserve espaço para todo o percurso. O recorte e a detecção de toques fora do pai dependem do host.
- `.position_by(move || point.get())` aceita uma closure que retorna um `Point` ou um par de coordenadas. Os dois eixos mudam juntos. As coordenadas são unidades lógicas `f32` finitas e com sinal, e o host pode arredondá-las para a sua grade de pixels. Valores não finitos ou com overflow dão panic na construção. Pontos iguais não geram gravação no host.
- O [exemplo](../../examples/counter/src/overlay.rs) move um botão a cada acionamento em todas as plataformas. No navegador, o botão também demonstra a captura nativa de ponteiro em um controle que aceita acionamento pelo teclado. Para uma superfície personalizada em todas as plataformas, veja [Gestos](gestures.md). O AppKit atualiza as restrições de posição existentes, o UIKit usa a transformação da view, Android e WinUI definem a translação, e o navegador usa `translate` do CSS.

O [exemplo de sobreposição](../../examples/counter/src/overlay.rs) exercita dois controles pequenos sobre um botão grande de reset. Rode o exemplo do AppKit com `cargo run --locked -p counter --example macos -- --layers`, acrescente `#layers` à URL do contador na web ou abra o contador no iOS com `-layers`. No Android, `python3 examples/counter/hosts/android/check.py emulator-5554 --layers` verifica os três caminhos com o APK de debug instalado. No Windows, rode o contador com `--layers --check` e de novo com `--rust --layers --check`.

Para quem escreve adaptadores: `Kind::Overlay` usa o opcode de criação 10. Use `Command::wire_tag()` no transporte. O nibble alto é 0 fora de um overlay, 1–9 para alinhamento lógico, 10 para o canto superior esquerdo físico ou 15 para um filho com margens. O código 15 acrescenta o byte de alinhamento e quatro medidas u16 little-endian (início, topo, fim, base) depois da palavra de layout existente e antes do placeholder do campo. O opcode 11 grava x e y como f32 little-endian. Renderizadores personalizados precisam implementar `set_translation`. Use `..Default::default()` nos literais de `Layout` para deixar `placement` e `insets` no padrão. Recompile os hosts de comandos do Android e do Windows junto com a biblioteca Rust. O método JNI de criação sem lote também recebe uma palavra de margens.

## Títulos longos e imagens

O [perfil](../../examples/counter/src/profile.rs) mantém um avatar de 40 unidades e uma ação de 64 em uma linha de 268. Dois espaços de 10 unidades deixam 144 para o título. O host pode desenhar menos de 144 unidades de texto nesse espaço. A string completa continua no texto original.

%%code 11%%

O texto quebra em quantas linhas precisar. Use `.lines(1)` para uma única linha, `.ellipsis()` para terminá-la com reticências, e uma largura explícita ou uma parte de uma linha finita para que as quebras sejam previsíveis. Um `TextStyle` novo começa com 17 unidades lógicas, centralizado e com peso normal. Use `.text_style(move || ...)` para mudar várias propriedades em uma única gravação nativa. As métricas da fonte, a escala e os pesos disponíveis dependem do host.

O texto aceita `.background`, `.padding`, `.radius` e `.border` diretamente, como em `text("New").padding(6).radius(8).background(ACCENT)`. Uma cor translúcida também funciona: `.background(Color::WHITE.opacity(0.6))`.

Use `.vertical_align(Align::Start)`, `Align::Center` ou `Align::End` para posicionar o bloco de linhas dentro de um texto alto. Por exemplo, `text("Title").dimensions(192, 64).vertical_align(Align::End)` põe o texto embaixo. `.text_align(TextAlign::Start)` controla, de forma independente, a borda inicial de cada linha. Mudar o limite de linhas não altera a altura explícita da caixa. Um `TextStyle` reativo pode mudar os dois eixos sem remontar o texto. O host continua medindo e desenhando os glifos.

A [capa](../../examples/counter/src/covers.rs) envolve dois textos com estilo em uma única ação acessível. Contêineres aceitam um gradiente linear de duas cores, uma borda interna e elevação. Uma borda de 2 com padding de 16 faz a área de conteúdo começar 18 unidades para dentro da borda externa. Uma sombra não aumenta o layout nem a área de toque. O desenho e o recorte dela dependem da plataforma.

%%code 12%%

A closure de um gradiente pode retornar `None` para revelar o fundo. Enquanto um gradiente cobre o preenchimento, a closure do fundo não é avaliada. O exemplo alterna entre os dois nos mesmos controles. Abra `#profile` ou `#covers` no exemplo da web para experimentar.

## Limitar um grupo dentro do pai

Use `.fill_width().max_width(380)` para um formulário que ocupa um pai estreito e para de crescer em um desktop largo. As dimensões máximas limitam o tamanho proposto. Se houver conflito, um mínimo explícito vence. `.aspect_ratio(3, 2)` expressa a proporção entre largura e altura. Fixe um eixo quando o outro deve acompanhá-lo. Dois eixos fixos têm prioridade.

%%code 13%%

`fit_box` usa o retângulo que o pai reservou. Ele muda a escala do desenho inteiro de maneira uniforme em torno do centro, incluindo deslocamentos e textos. Dê a ele uma área limitada, como um overlay ou um espaço que cresce. Use `.scale()` para um movimento visual que não deve mexer na caixa de layout original.

Com `.hit_test(false)`, os toques atravessam toda a subárvore decorativa. Mantenha interativo o fundo de um modal quando ele precisa bloquear a tela de baixo. Os quatro raios seguem no sentido horário a partir do canto superior esquerdo. Os argumentos da sombra são cor, desfoque, deslocamento horizontal e deslocamento vertical. Valores positivos vão para a direita e para baixo. Cantos contínuos usam a curva do host onde ela existe e cantos arredondados comuns nos demais casos. A forma e o recorte das sombras dependem do compositor do host. Evite recortar a mesma camada que desenha uma sombra externa.

Para essas opções, use os renderizadores nativos embutidos ou a ponte de VM versão 7. O antigo stream compacto de `encode` não transporta os campos extras de layout, os raios por canto nem as sombras personalizadas.
