<!-- english: aec823f59458 -->
# Navegação

Pilhas, abas, links e janelas separadas.

## Mostrar ou esconder a barra de abas

Em todas as plataformas, uma tela de detalhe cobre a barra de abas e o cabeçalho. Para manter a barra visível, no app inteiro ou em um só detalhe, ative o shell routing.

%%code 1%%

Se um detalhe cobre a barra, os que abrem acima dele também cobrem. No iPad, a barra fica no topo e continua visível.

## Ações da barra de ferramentas

Use `toolbar_button(asset, label)` para um ícone com rótulo e uma área de ação padrão de 44 pontos. O adaptador do iOS cria um botão do sistema e usa o efeito de vidro quando o UIKit oferece. Os outros hosts usam a imagem template que você fornece. `back_button` usa a seta de voltar no iOS e trata a ação Voltar do sistema Android enquanto está montado. Ligue-o ao objeto de navegação que você já usa.

%%code 2%%

`toolbar_action("Save")` é a ação principal da barra, em forma de texto. No iOS, vira um botão do sistema em destaque, com efeito de vidro onde houver. Os outros hosts desenham um botão preenchido. `.tint(color)` define a cor da superfície.

%%code 3%%

Use `.ios_symbol("gearshape")` para preferir um símbolo do sistema no iOS e `.foreground(color)` para colorir um ícone. `bar_material(active, background)` fornece uma camada não interativa para um cabeçalho com rolagem. Ela usa o material fino no iOS e a cor fornecida nos outros hosts. A estrutura da página, o drawer e a apresentação ficam por conta do app.

## Transições

Se você não escolher nada, cada plataforma usa a própria transição.

| Plataforma | Ao abrir um detalhe |
| --- | --- |
| iOS | Desliza da lateral, com o gesto de borda para voltar |
| Android | A animação que o dispositivo usa entre duas activities |
| Windows | Sobe um pouco enquanto aparece em fade |
| macOS, web | Mostra a próxima página na hora |

Escolha uma para ter o mesmo movimento em todo lugar. Ao voltar, a animação acontece ao contrário.

%%code 4%%

`slide`, `slide_up`, `fade`, `zoom`, `none` e `platform` já vêm prontas. Em `enter`, descreva de onde a página nova parte, e em `exit`, onde a página de baixo termina. Os deslocamentos são frações da página, então `offset(0.0, 1.0)` é uma altura inteira abaixo. No iOS, o gesto de borda faz a transição escolhida ao contrário, acompanhando o dedo.

## Um botão Voltar personalizado

Use `rust_native::system_back` para encaminhar a ação Voltar do sistema Android ao mesmo handler de um botão visível na página ativa. O botão mantém o próprio estilo e o rótulo de acessibilidade.

%%code 5%%

Se um editor está com o teclado aberto, teste a primeira ação de voltar com o teclado visível e a seguinte depois que ele fechar. Uma única ação de voltar nunca deve fechar duas páginas. Veja as [verificações de transição de tela](../transition-testing).

## Pilhas, abas e links

O [exemplo de capítulos](../../examples/counter/src/chapters.rs) compartilha um handle de menu entre botões comuns. Uma barra lateral personalizada ou um comando de teclado também podem selecionar uma aba.

%%code 6%%

- Use `pages.fill()` em um overlay ou `pages.fill_width().grow(1)` em uma coluna com altura limitada. Pilhas, overlays e views de rolagem na raiz preenchem a página por padrão. Use `.intrinsic()` para centralizar um contêiner no tamanho do conteúdo. Um texto ou botão sozinho mantém o tamanho natural. Veja o [exemplo de páginas redimensionáveis](../../scripts/layout/README.md#fill-the-active-page-after-a-resize).
- Use `navigation_stack(home())` para uma única pilha ou `tabs().tab(key, screen).initial(key)` para pilhas independentes. Declare as abas antes de chamar `.handle()`. O handle pode ser copiado. `.selected()` e `.is_selected(key)` são reativos.
- As trocas de página são animadas por padrão. Use `.animated(false)` em `navigation_stack`, `tabs` ou `tab_scaffold` para desligar todas as transições. A troca também acontece sem movimento quando o sistema pede menos animações.
- No iOS, a estrutura de abas usa os navigation controllers do UIKit. Pilhas embutidas no iOS usam uma transição do Core Animation restrita aos próprios limites. O Android usa transições nativas de deslize e fade dentro da Activity atual. A primeira montagem, a restauração do histórico e a reconexão de um host não repetem transições. A configuração de movimento reduzido do host tem prioridade.
- Uma aba é construída na primeira vez que é selecionada. Uma tela escondida mantém o estado, os controles nativos, a posição de rolagem e o histórico, mas não aciona botões, não conclui gestos e não navega. O ciclo de vida dela termina quando é removida, então trocar de aba não cancela por si só as tarefas em segundo plano.
- `nav.push(screen)`, `nav.replace(screen)` e `nav.reset(screen)` valem para a aba atual. Voltar na raiz de uma aba nunca seleciona a aba anterior. Em uma pilha aninhada, pode voltar ao detalhe que a contém. Em uma ação, retorne o pedido, chame `.send()` ou aguarde um resultado tipado. `nav.finish(value)` retorna um valor, e `nav.back()` cancela. Um callback não pode gravar em um dono que já foi descartado.
- `.dismissible(false)` impede que o sistema feche um detalhe. Uma ação explícita ainda pode chamar `.back()`. Um callback do sistema fica limitado ao detalhe de origem e não pode fechar outro. `Runtime::system_back()` retorna false quando o sistema deve tratar a ação de voltar.
- O UIKit aceita em um detalhe o gesto interativo a partir da borda inicial. AppKit, WinUI e o DOM tratam Escape dentro da janela ou do ponto de montagem. O WinUI também aceita Go Back e o botão B do gamepad. O Android se registra no dispatcher do sistema a partir da API 33.
- No Android 14 ou mais recente, o gesto de voltar do sistema pode revelar, a partir de qualquer borda, a página mantida em memória. A prévia usa um overlay nativo quando a página anterior já tem tamanho. Um deep link pode criar uma página ainda não medida, e nesse caso só o conteúdo que sai desliza. Cancelar mantém o rascunho, o foco e a rota. Uma tecla ou a animação desativada confirmam direto. Use o APK de debug em um emulador com navegação por gestos e animações ligadas e rode `python3 examples/counter/hosts/android/check.py emulator-5554 --predictive`.
- Uma Activity personalizada que usa o callback antigo da plataforma pode repassá-lo para `android::system_back(env, key)` e chamar a superclasse se ele retornar false.
- Rode o host em Rust com `--chapters` no macOS, `-chapters` no iOS, `--rust --chapters` no Windows, `--es screen chapters` no Android ou `#chapters` na web. Os hooks de apresentação exigem views nativas que pertençam ao Rust.
- Na web, as abas não mexem na URL nem no histórico do navegador, a menos que o dono chame `.browser_history(...)` ou `web::bind_history`, de nível mais baixo. A [demonstração de páginas com links](../../examples/counter/src/links.rs) usa as mesmas pilhas mantidas em memória e os mesmos tipos de tela.

### Abrir uma tela por link

Dê caminhos de aplicativo únicos às raízes públicas das abas. Mantenha privadas as outras, com `.tab(...)`. Resolva cada detalhe de forma explícita, e verifique se o usuário tem permissão para vê-lo.

%%code 7%%

- Chame `menu.open_path(path)` a partir de uma ação ou depois que o grupo for montado. Um resultado true significa que o pedido foi aceito. Use `menu.visit()` em um efeito para observar o caminho confirmado. Com um histórico externo ou um link inicial, use `menu.restore_path(path)`. Um dono fechado, uma transição bloqueada ou um caminho desconhecido retornam false.
- Passe um caminho de aplicativo absoluto e já decodificado, com até 4.096 bytes. Separadores codificados são recusados. No caminho decodificado, são inválidos os segmentos vazios ou com ponto, espaços em branco, caracteres de controle, barras invertidas, sinais de porcentagem, queries e fragmentos. Os auxiliares nativos e da web usam o mesmo decodificador de caminhos.
- Em um app nativo novo, acrescente `schemes = ["notes"]` em `[package.metadata.rnkit.app]`. Chame `menu.bind_url("notes", "open")` ao construir a tela dona para aceitar `notes://open/diary/42`. Cada link vale só para a janela que o recebe. Registre o esquema e verifique no resolver se o usuário tem acesso. Registrar o esquema não concede permissão nenhuma.
- Use `on_open_url` para um tratamento próprio. `link_path(url, "notes", "open")` verifica o esquema completo e o host ASCII, recusa portas e credenciais e decodifica um caminho absoluto. O [host de exemplo e os testes](../../scripts/links/README.md) cobrem abertura a frio, apps em execução, links repetidos, caminhos recusados, abas mantidas e a ação de voltar.
- Nos projetos recém-gerados, a [cena do iOS](https://developer.apple.com/documentation/uikit/uiscene/connectionoptions/urlcontexts), o [delegate do AppKit](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/application(_:open:)) e a [activity do Android](https://developer.android.com/guide/components/activities/tasks-and-back-stack) encaminham os endereços recebidos. O Android usa `singleTop` para que a activity do topo possa receber outro intent. O Windows aceita a [ativação por protocolo](https://learn.microsoft.com/en-us/windows/apps/develop/launch/handle-uri-activation) e uma URL passada como argumento único do executável. Uma instância em execução recebe a [ativação redirecionada](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/applifecycle/applifecycle-single-instance). Apps sem pacote ainda precisam de um instalador que registre o protocolo. O código de host existente é seu. Ao atualizar, faça o merge dos handlers relevantes de um projeto novo.
- Encadeie `.page(parent_path, parent()).page(path, detail())` para que uma entrada a frio tenha para onde voltar em cada nível. Os prefixos que já existem mantêm as views e as entradas. Reabrir o caminho visível não cria duplicata. Na navegação comum, use `nav.push(entry()).path("/diary/42")` com o mesmo resolver. Páginas sem caminho registrado não mexem na URL.
- Coloque `.browser_history(...)` depois das declarações de abas e links, em um único grupo público por documento. Isso vale tanto para a VM de desenvolvimento na web quanto para o site publicado. As plataformas nativas mantêm o comportamento normal de voltar. Em um app web que já usa `web::bind_history`, use só uma das duas APIs.
- `BrowserHistory::SingleEntry` mantém o grupo inteiro na entrada atual do navegador. O Voltar do navegador pode sair do app mesmo em um detalhe. O Voltar do app segue a própria pilha. `BrowserHistory::Details` registra os detalhes novos com [pushState](https://developer.mozilla.org/en-US/docs/Web/API/History/pushState). Trocas de aba usam [replaceState](https://developer.mozilla.org/en-US/docs/Web/API/History/replaceState), então uma entrada anterior do navegador ainda pode reabrir outra aba. Restaurar por [popstate](https://developer.mozilla.org/en-US/docs/Web/API/Window/popstate_event) não cria entradas.
- `BrowserAddress::Fragment` funciona em hospedagem estática, inclusive em um subdiretório. Experimente `/?history=single#/diary/42` na demonstração do contador. Com `BrowserAddress::Path`, configure o servidor para entregar `index.html` nas rotas públicas e os assets nos caminhos originais. O modelo de rotas define `base_path = "/"` em `[package.metadata.rnkit.web]`, no Cargo.toml. Isso grava um único `<base>` no HTML gerado, para que links aninhados carreguem o mesmo Wasm e as mesmas imagens. Em uma publicação estática em `/notes/`, use endereços com fragmento e `base_path = "/notes/"`. Essa configuração localiza os assets e não acrescenta prefixo aos nomes das rotas. A prévia local da CLI aceita caminhos de documento sem extensão. Experimente nela `/diary/42?history=details&address=path`. Recarregar reconstrói a tela, então guarde à parte os dados não salvos.

### Janelas independentes

Use `open_window(screen)` em um callback de entrada. Cada janela tem armazenamento de modelos, navegação, entrada e encerramento próprios. Para compartilhar um objeto específico, passe-o explicitamente ao destino. Guarde o handle fraco só se quem chamou precisar dar foco à janela ou fechá-la depois.

%%code 8%%

- A forma curta, `.on_press(|| open_window(notes()))`, executa a ação e descarta o resultado. Use `.send()` para decidir o que fazer se o pedido falhar. Em um callback externo, capture `navigation()` durante a construção e chame `nav.open_window(notes()).send()` na thread de interface. Origens descartadas, escondidas ou em transição recebem `WindowError::Inactive`. Uma célula reciclada também verifica o tempo de vida da tela dona.
- `WindowHandle::is_open()` segue a notificação nativa de fechamento do host. `focus()` e `close()` informam se o host aceitou o pedido. Um handle fechado não pode ser reaproveitado para outra janela. O tamanho é uma preferência, em unidades lógicas. Os gerenciadores de janelas podem ajustá-lo.
- Em uma [janela de desktop](../start/settings.md#desktop-launch-size), encadeie `.min_size(w, h)`, `.max_size(w, h)` ou `.resizable(false)`. Cada janela começa com a própria política. Dimensões zero ou incoerentes retornam `InvalidOptions`. O navegador pode pedir um tamanho inicial. Passar limites de redimensionamento a um popup do navegador ou a um host Windows que só aceita tamanho retorna `Unsupported`.
- O aplicativo AppKit independente e os projetos WinUI novos aceitam janelas independentes. A janela inicial pode fechar primeiro. Ao atualizar um host Windows, atualize `Program.cs` e `entry.rs` juntos. Um host personalizado pode instalar uma factory com `Runtime::set_window_opener` antes de montar. Ela mantém um `WindowLease` até a notificação nativa de fechamento.
- O host do navegador usa [window.open](https://developer.mozilla.org/en-US/docs/Web/API/Window/open) no evento de entrada. Um popup bloqueado retorna `Denied`. Janelas filhas compartilham o módulo original e terminam junto com ele. Só o documento principal pode se ligar ao histórico do navegador. Para outra sessão independente do app, navegue até um link público em um documento separado.
- Os hosts gerados para UIKit, com uma cena, e para Android, com uma activity, retornam `Unsupported`. O app decide o que mostrar no lugar. Veja o [exemplo de várias janelas e os testes de plataforma](../../scripts/multiwindow/README.md).
