<!-- english: e0705ac2bed7 -->
# Diálogos e sheets

Telas modais que retornam um resultado tipado.

O [exemplo de paleta](../../examples/counter/src/dialogs.rs) abre uma mesma tela em Rust de duas formas. `navigation()` pertence à tela que a chamou. Um filho pode retornar um valor próprio com `finish` ou cancelar com `back`. Quando o seletor fecha, os controles de origem continuam montados, com o estado intacto.

%%code 1%%

- Use `modal(picker())` para um diálogo e `sheet(picker())` para um sheet. Passar a tela diretamente pede o padrão da plataforma. `.dismissible(false)` bloqueia toques fora, o cancelamento pelo sistema e gestos equivalentes. Um botão dentro dela ainda pode chamar `back()` ou `finish(value)`.
- Retorne o pedido a partir de uma ação, chame `.send()` explicitamente ou use `nav.present(picker()).await` em um future local. O await retorna `Result<Option<T>, NavigationError>`. O cancelamento retorna `Ok(None)`. Uma origem inválida ou um pedido já pendente retornam `Err(NavigationError::Unavailable)`. O resultado só pode ter um consumidor. Chamar `.on_result(...).await` é um erro de compilação.
- O UIKit usa um sheet de página ou de formulário. O AppKit prende um painel à janela pai. O WinUI usa o ContentDialog da janela e mantém o conteúdo anterior em apresentações aninhadas. Na web, o navegador cuida do limite de foco com um diálogo nativo.
- O Android usa por padrão um Dialog da plataforma, alinhado embaixo no caso dos sheets. Ative a feature `android-material` do kit para ter um sheet Material nativo, que pode ser arrastado. O RNKit acrescenta `com.google.android.material:material:1.13.0` por meio da extensão Android. Hosts independentes precisam incluir essa dependência. Ao reduzir o APK, preserve o tema Material e as classes referenciadas por JNI. O host Kotlin de comparação pode fornecer `bottomSheet` e `dragHandle`. Veja o [exemplo de debug](../../examples/counter/hosts/android/src/debug/java/dev/rnkit/CounterSheets.kt). O exemplo de release usa a versão da plataforma.

## Escolha o tamanho e a superfície do sheet no celular

Defina os valores na apresentação antes de abri-la. Este exemplo abre um sheet de 320 pontos no iOS ou de 320 dp no Android. Em telas pequenas, a altura fica limitada a 80% do espaço disponível. Um conteúdo mais alto pode rolar.

%%code 2%%

| Opção | Efeito |
| --- | --- |
| `.height(320)` ou `.height(SheetHeight::Points(320))` | Pede uma altura lógica fixa, incluindo o título e a alça. |
| `.height(SheetHeight::Percent(60))` | Pede 60% da altura disponível. As porcentagens ficam entre 1 e 100. |
| `.height(SheetHeight::Content)` | Mede os filhos conforme eles mudam. |
| `.max_height(420)` | Limita qualquer tamanho pedido. Se só houver o limite, o conteúdo é medido primeiro. |
| `.max_width(420)` | Mantém o sheet estreito em uma janela larga, como um celular deitado ou um tablet. Ele fica embaixo, no centro. Sem isso, o Android para em 560 dp e o iOS decide sozinho. |
| `.background(color)` | Colore a superfície nativa, incluindo a área atrás da alça. |
| `.radius(26)` | Pede um raio de canto em unidades lógicas. No iOS, omita-o para manter os cantos inferiores do UIKit, que combinam com o dispositivo. |
| `.grabber(false)` | Esconde a alça. Para impedir o fechamento interativo, use também `.dismissible(false)`. |
| `.floating_grabber(tint)` | Fixa uma alça colorida acima do conteúdo que rola, em um sheet de tamanho definido no celular. |

Use `.floating_grabber(Color::rgb(28, 27, 26))` no lugar de `.grabber(true)` para que uma lista role por baixo de uma alça fixa. Defina `.background(...)` com a superfície da lista e escolha uma cor com contraste suficiente. Um sheet de tamanho definido já fornece a view de rolagem vertical e o espaço da alça, então passe as linhas direto para ele. Com outra view de rolagem, os dois contêineres podem disputar o mesmo gesto.

As linhas continuam por trás da barra do sistema, embaixo, e a última para acima dela. Quando o conteúdo muda de altura, um sheet que mede o conteúdo o acompanha.

No iOS, a borda superior se funde ao fundo do sheet com um desfoque mascarado. Um título reserva um cabeçalho separado. O Android segue o Material: a alça colorida tem uma linha opaca só dela, e o conteúdo rola por baixo. Um sheet sem tamanho definido usa a alça visível comum. Vale a última chamada a `.grabber(...)` ou `.floating_grabber(...)`.

Com `android-material`, o sheet vai de borda a borda. Ele sobe com o teclado mantendo a altura inteira e só encolhe quando chegaria à barra de status. As porcentagens ignoram o teclado. O sheet desliza para entrar e sair, sem fade, e o escurecimento do fundo acompanha a posição dele.

Sem opções, `sheet(picker())` usa a apresentação nativa padrão de cada plataforma. Alturas personalizadas exigem o iOS 16 ou mais recente. No iOS 15, o sheet mantém os tamanhos médio e grande do sistema. O diálogo da plataforma Android pode mostrar uma alça, e o Material fornece os gestos de arraste. Hosts de desktop mantêm o comportamento modal nativo. No desktop, os apps também podem usar um overlay dentro da janela.

Recompile o host nativo antes de usar sheets configurados ou fontes de editor. Em uma distribuição OTA, aumente o requisito de API do host do app e direcione a atualização ao novo build de loja. Hosts anteriores não conseguem interpretar as novas configurações de sheet.

## Drawer

Ligue o menu e a página a um único booleano. Os dois continuam montados quando o menu fecha, então a página mantém a posição de rolagem e o estado local.

%%code 3%%

No desktop, os contêineres padrão são o `NSSplitViewController` do AppKit e o `SplitView` do WinUI. Eles escolhem a largura do painel, a menos que você defina `.width(300)`. No iOS, a página desliza para o lado e revela o menu. Um drawer em tela cheia estende os fundos sólidos sob as barras do sistema e mantém os controles na área segura. No Android, o menu desliza sobre a página, e Voltar o fecha.

Use `.mode(DrawerMode::Reveal)` ou `.mode(DrawerMode::Overlay)` para escolher o mesmo layout em todas as plataformas. Reveal aceita uma faixa permanente com `.rail_width(64)`. Overlay aceita uma cor de escurecimento com `.scrim(color)`. Use `.edge_width(24)` para limitar o gesto de abertura ou `.swipe_enabled(false)` para desativar o arraste. `.on_open_change(...)` avisa quando o usuário abre ou fecha o drawer. Ele não é chamado quando o próprio código grava no estado.

Recompile o host nativo e aumente o requisito de API do host do app antes de distribuir um drawer por OTA.
