<!-- english: a7b9bcb4b7f3 -->
# Testar um app gerado

Escolha a verificação conforme o que você quer saber. Para mudanças interativas, use as [verificações de transição de tela](transition-testing.md), que exercitam teclado, entrada rápida, cancelamento, redimensionamento e restauração durante a mudança.

| Comando | O que precisa passar |
| --- | --- |
| `rnkit test --locked` | Os testes do Cargo no workspace do app, incluindo os sem interface |
| `rnkit test --target web --locked` | Os testes do Cargo e um build do host |
| `rnkit test open_details --target web --locked` | Um cenário de interface, pelo nome, observado no site em execução |

Em um projeto novo, rode `cargo generate-lockfile` antes do primeiro comando que exige o lockfile. Na CI, rode os testes do workspace e os cenários relevantes. Um cenário escolhido pelo nome não roda os outros testes. `--filter` seleciona testes Rust comuns.

## Escrever um cenário

O modelo inicial padrão inclui [open_details](../tools/rnkit-build/templates/app/tests/ui.rs). Ele verifica o botão de Home, abre Details, verifica o botão de voltar, volta e verifica Home de novo. Um seletor como `app.button("Go back")` não registra nada sozinho. Chame `.expect_enabled()` para verificar se o botão está pronto.

Coloque outros cenários em `tests/ui.rs`. O modelo inicial importa `App` e inclui `rnkit-test` como dependência de desenvolvimento. Este exemplo usa o [contador de páginas](../tools/rnkit-build/templates/tests/ui.rs) do exemplo Reader.

%%code 1%%

A macro registra uma sequência em um teste do Cargo marcado como ignorado. A CLI o seleciona pelo nome exato, compila o host e entrega os passos registrados a um driver separado. Use laços e funções comuns do Rust para descrever uma sequência. As asserções e os toques acontecem na reprodução. Um sleep durante o registro só deixa o registro mais lento. Para esperar o resultado de cada ação, use expectativas. Um cenário tem de 1 a 1024 passos e precisa de pelo menos uma expectativa.

Cada passo procura o elemento de novo. Em `expect_text`, use um trecho único do texto simples exibido. Em `button`, use o nome acessível do botão. Quando dois botões têm o mesmo nome, dê no app um ID estável com `.test_id("reader.next")` e compare **os dois** valores no teste.

%%code 2%%

O botão encontrado precisa estar ativado antes de um toque. O driver para se houver mais de uma correspondência ou se não souber se o toque foi entregue. Ele nunca escolhe a primeira correspondência nem repete um toque que pode ter chegado. Não coloque dados privados nos seletores. Há mais asserções de layout nas [verificações do Reader](../scripts/reader/README.md).

## Exercitar a entrada física no celular

%%code 3%%

Rode um cenário pelo nome com `rnkit test login_rotation --target ios --json` ou `--target android`. No dispositivo de teste, ative um teclado virtual encaixado. Antes de rodar, feche avisos de primeiro uso, como o tutorial de escrita à mão do Gboard. Um teclado flutuante ou um tutorial pode cobrir os controles em teste. No celular, `.tap()` mira o centro do botão com uma sequência de toque. Verifique o estado resultante, porque só a injeção bem-sucedida não diz qual view recebeu o toque. No Android, `.press()` usa uma ação de acessibilidade. O comando de inspeção `rnkit press` envia um evento. O relatório JSON informa o método de acionamento de cada press ou tap planejado. Ao fim normal do teste, os drivers de celular restauram a orientação original. Durante a transição de um drawer no Android, as ações de botão esperam até que o destino esteja acessível. O conteúdo atrás de um drawer aberto fica escondido das buscas de botão, enquanto o botão de fechar continua disponível.

Se `rnkit press` ou `rnkit type` informar que a entrada foi confirmada, mas que não foi possível ler a tela atualizada, use `rnkit look` para conferir o resultado. O app já recebeu a entrada. Se o comando expirou antes da confirmação, confira a tela antes de decidir se tenta de novo.

## Conferir tamanho e espaçamento

Identifique um elemento visível com `.test_id("note.title")`. Depois de uma interação, procure o mesmo ID outra vez, mesmo que o elemento original tenha sido substituído.

%%code 4%%

Cada dimensão é uma asserção. Um espaço horizontal é a borda esquerda do alvo menos a borda direita do outro elemento. Um espaço vertical é o topo do alvo menos a base do outro. Os dois usam direções físicas em qualquer sistema de escrita. Dê IDs distintos aos dois elementos. Um ID precisa corresponder a exatamente um elemento.

Essas verificações usam os limites que um cliente nativo de acessibilidade ou um navegador consegue observar. A Apple informa pontos, o Android converte pixels da tela em dp, o Windows converte os retângulos do UI Automation em pixels efetivos no DPI da janela, e o navegador lê pixels CSS. Recortes, transformações e as margens de acessibilidade do sistema podem afetar o resultado. Uma view decorativa pode não estar na árvore de acessibilidade. Escolha para o teste um controle visível.

A tolerância padrão é de uma unidade lógica por medida. `title.within(0).expect_width(96)` pede uma largura exata nessa asserção. O [exemplo de layout](../scripts/layout/README.md) usa `app.target()` para definir uma margem explícita para o frame de acessibilidade do AppKit. O executável de teste roda no host de build. O `cfg(target_os)` dele pode ser diferente do alvo do app.

O relatório JSON lista em `ui.measurements` cada passo medido, com a distância esperada, a real e a tolerância. Uma divergência persistente retorna `LAYOUT` com o último valor. Um elemento que falta retorna `MISSING`. O executor confere as medidas de forma independente antes de aceitar o resultado como aprovado.

## Comparar medidas entre hosts

Guarde o JSON de um cenário em cada host. A comparação roda localmente, sem manifesto, dispositivo nem outro build. Você pode comparar dois dispositivos de uma plataforma ou definir um limite para a matriz inteira.

%%code 5%%

Para verificar uma versão, reúna relatórios da **mesma revisão**, com pelo menos um de cada alvo. Use nomes de arquivo coerentes ao transferi-los das outras máquinas de build.

%%code 6%%

* Cada entrada precisa ser um relatório de schema 1 aprovado e com medidas. Devem coincidir o nome do cenário, o número de passos, a configuração de release, os números dos passos medidos, os tipos de medida e os valores esperados. A ferramenta confere cada resultado com a tolerância original dele. As tolerâncias nativas podem ser diferentes. O relatório não identifica a revisão do código nem os seletores do teste.
* Em cada passo, a dispersão é o maior valor observado menos o menor, em unidades lógicas. `--max-spread` é um limite adicional, inclusivo. Por exemplo, 6 e 10 atendem à expectativa de 8 ± 2. A dispersão é 4. Um limite de 2 recusa esse par. Sem o limite, você recebe um resumo.
* `--require-all` exige iOS, Android, macOS, Windows e web. Aceita vários relatórios do mesmo alvo. A ordem das entradas determina a ordem dos valores em cada array `actual`. A comparação omite caminhos, identificadores de dispositivos e valores de texto. Aceita de 2 a 64 arquivos, de até 4 MiB cada um.
* Uma dispersão acima do limite termina em falha, com o código `LAYOUT_SPREAD`. Entradas incompletas ou incompatíveis resultam em `LAYOUT_REPORT`. O comando nunca envia relatórios a um servidor.

Esses valores descrevem frames de acessibilidade ou limites do DOM. Um controle do sistema pode desenhar dentro desses limites. Revise as capturas de tela à parte para ver recortes, cores e formas dos glifos.

Por exemplo, rode a verificação de alinhamento do macOS em um checkout do código.

%%code 7%%

Ela usa as mesmas páginas e margens dos testes de interface. Lê o retângulo de alinhamento nativo com `alignmentRectForFrame:` e mostra tanto o frame da view quanto o de acessibilidade. Em uma execução, um texto de 284 × 40 tinha um retângulo de alinhamento de 284 × 40, um frame de view de 288 × 40 e um frame de acessibilidade de 286 × 42. Textos vizinhos com espaço de layout zero informaram um espaço de acessibilidade de −2. O Android também arredonda as posições lógicas para pixels do hardware. Nos exemplos de página e de margens, as maiores dispersões entre hosts foram 2,38 e 2,19. As duas ainda reprovam em um limite de 2. Examine o controle afetado e cada medida antes de mudar uma tolerância.

A sonda de alinhamento segue os mesmos botões na mesma ordem, e também restaura a largura inteira enquanto a segunda aba está selecionada. Ela ignora páginas escondidas ao localizar os textos e informa cada espaço de acessibilidade ao lado do espaço de alinhamento. Em uma conferência separada de todas as 71 distâncias e dimensões, os valores de acessibilidade da sonda coincidiram com os do driver do AppKit. Nesse diagnóstico, usar os retângulos de alinhamento do AppKit ao lado dos valores dos outros drivers resultou em uma dispersão máxima de 0,381 unidade lógica. Os relatórios de acessibilidade originais mantêm os resultados originais.

## Rolar um contêiner identificado

Dê ao contêiner de rolagem um ID estável com `.test_id("page")`. Peça um único movimento e depois observe uma mudança no aplicativo. A direção descreve o conteúdo que você quer revelar. Uma rolagem para baixo usa, no iOS, um gesto do dedo para cima.

%%code 8%%

Use `scroll_right()` e `scroll_left()` em um viewport horizontal. O driver procura o ID de novo a cada ação. O UIKit usa um deslize, o Android usa a ação direcional de acessibilidade, o Windows usa o padrão de rolagem do UI Automation, o AppKit usa os botões de página da barra de rolagem, e um navegador rola pela largura ou altura da área visível. Um controle sem interface de rolagem compatível pode retornar `UNSUPPORTED`. No macOS, mantenha ativada a barra de rolagem nativa.

A distância e a inércia dependem do host. Um pedido bem-sucedido pode deixar o viewport em uma borda. Verifique um resultado visível, como um indicador atualizado por `.on_scroll(...)` ou a distância entre dois elementos. Um cenário que só tem pedidos de rolagem é inválido. Veja o [exemplo de rolagem](../scripts/layout/README.md#scroll-on-both-axes).

## Editar uma nota

Encontre um campo ou uma área de texto pelo ID de `.test_id("note.title")`. O ID não depende do valor atual nem do placeholder.

%%code 9%%

`fill` dá foco ao controle e substitui o conteúdo. `clear()` é uma forma curta de `fill("")`. Observe o valor resultante do campo ou outra mudança na interface, sobretudo se o app puder recusar edições. `expect_focused()` observa o foco do teclado sem pedi-lo. Use `expect_unfocused()` depois de uma transferência de foco ou de um toque no fundo. O editor precisa ainda existir e não ter o foco do teclado. Nenhuma das duas asserções verifica se o teclado virtual está visível. Cada passo procura o editor de novo. As entradas aceitam até 4.096 bytes UTF-8. Use `\n` para quebras de linha em uma área de texto. Outros caracteres de controle são recusados durante o registro.

Use `field.submit()` para enviar uma vez a ação nativa de Return a um campo em foco. Em seguida, coloque uma expectativa sobre o estado do aplicativo. No exemplo acima, acrescente um handler de envio ao campo de título antes de registrar o teste.

%%code 10%%

Os testes de navegador apertam Enter no campo selecionado. O AppKit mira só o processo aberto. O Windows mira o filho nativo em foco da janela nova e confere o processo e a thread dele. O XCTest digita um Return no controle em foco. O Android usa a ação de acessibilidade do IME na API 30 ou superior. Uma ação indisponível informa `UNSUPPORTED`. Deixe no plano de testes em dispositivos os teclados físicos e a escolha de candidatos do IME.

O [exemplo de nota](../scripts/fields/README.md) verifica os dois tipos de editor e o estado Rust ligado a eles. Os drivers usam a substituição de texto por acessibilidade do AppKit, a seleção total e a digitação do XCTest, as ações de acessibilidade do Android, o padrão de valor do UI Automation no Windows ou o Playwright. Isso testa mudanças confirmadas. Exercite à parte, na plataforma em questão, a composição do IME, os teclados físicos e a escolha de candidatos.

* O XCTest pode mostrar o mesmo valor para um campo vazio e para uma cópia literal do placeholder. Quando não dá para distinguir, uma asserção direta de qualquer dos dois retorna `UNSUPPORTED`. Nesse caso, verifique um contador ligado ao estado ou um botão que dependa dele. O executor externo do XCTest consulta em execução o predicado opcional `hasKeyboardFocus`. A ausência dele também resulta em `UNSUPPORTED`. O aplicativo não contém nenhuma consulta do XCTest.
* O Android compila um APK de instrumentação temporário, só para testes, com a toolchain Gradle do host. Em cenários sem imagens, ele instrumenta o próprio pacote e observa o app pela [UiAutomation](https://developer.android.com/reference/android/app/UiAutomation). A CLI usa um nome de pacote novo, recusa-se a substituir um executor existente e tenta removê-lo depois de cada teste, mesmo quando o driver falha. O executor guarda o cenário como um asset de teste privado. Use entradas sintéticas em dispositivos de teste. O APK do app não contém o executor nem o cenário.

## Rodar em um host

Use a CLI em uma máquina que consiga compilar o alvo escolhido. Rode com um ID de app exclusivo e com dados de teste. Uma execução em celular instala por cima do app com aquele ID e pode conservar os dados locais. Testes de desktop abrem uma instância nova. Uma execução em navegador recebe um contexto novo e um site temporário em loopback. A CLI controla o aplicativo normal já compilado pelas interfaces abaixo.

| Alvo | Driver | Preparação adicional |
| --- | --- | --- |
| macOS | API de acessibilidade | Desktop interativo no Mac, ferramentas do Xcode e permissão de Acessibilidade para o processo que chama |
| Windows | UI Automation | Desktop interativo do usuário atual e o .NET 8 SDK. Um executor na sessão zero ou não interativo informa `INTERACTIVE_DESKTOP_REQUIRED` antes de abrir o app. |
| iOS | XCUITest | Xcode, um simulador de iPhone ou iPad ligado ou um `--device` explícito |
| Android | UiAutomation em um APK de teste separado | Emulador desbloqueado ou dispositivo autorizado. O APK precisa ser instalável. Use um build de debug, a sua versão de release assinada ou uma [cópia temporária de release](#test-an-android-release-apk). |
| Web | Playwright | Node.js, o pacote `playwright` visível a partir do app e os binários do navegador escolhido |

%%code 11%%

Execuções em desktop e celular precisam de acesso ininterrupto ao desktop ou dispositivo escolhido. Rode um teste por vez em cada dispositivo. O navegador padrão é o Chromium. `--browser webkit` e `--browser firefox` escolhem os motores correspondentes do Playwright. `--release` vale para o plano de teste e para o build do app. Os comandos de teste ficam fora do app distribuído.

### Restaurar uma sessão entre aberturas

Use uma conta de teste e um backend isolado. Abra um segundo cenário com o mesmo ID de pacote, endpoint, perfil, features e identidade de assinatura. Antes de interagir, verifique se ele abre a conta e o conteúdo esperados. Experimente também abrir offline. Uma troca de backend pode escolher de propósito outro banco de dados no dispositivo.

No macOS, uma assinatura ad hoc pode mudar entre `rnkit dev` e `rnkit test`. Um host à espera de uma pergunta do Keychain pode ficar na tela de abertura, e a primeira expectativa de interface pode expirar. Procure uma pergunta do sistema e veja [assinatura de desenvolvimento](./native/apple.md#development-signing). Use a mesma identidade de desenvolvimento nos dois comandos ao testar entre rebuilds nativos. Preserve o banco de dados e a chave que ele já tem.

No iOS, um campo de texto pode aparecer na árvore de acessibilidade durante a transição de um sheet. Em um formulário que pede o foco ao aparecer, espere por `field.expect_focused()` antes de preenchê-lo e confira o valor antes de enviar. Verifique também a tela resultante.

## Testar um APK de release do Android

Em um cenário escolhido pelo nome, `--android-test-key` faz uma cópia temporária do APK de release. O executor independente usa a sua chave de debug do Android e verifica a cópia com o [apksigner](https://developer.android.com/tools/apksigner) antes de instalar. O APK preparado e a configuração de assinatura do seu host não mudam. O resultado inclui `ui.androidTestKey = true`. Depois do teste, o executor e os arquivos temporários são removidos. O app instalado continua no dispositivo escolhido. Use um dispositivo exclusivo para testes, com uma identidade de assinatura compatível. Uma instalação em conflito falha sem remover os dados do app.

%%code 12%%

Quando um seletor expira em um executor Android independente, a CLI verifica o processo padrão do pacote antes de parar o app. Uma ausência confirmada informa `APP_EXITED`. Um processo vivo ou uma consulta inconclusiva mantém `MISSING`. Launchers personalizados com outro nome de processo devem verificar esse processo à parte.

Omita a opção em um APK que o seu host já assina. Snapshots ainda exigem um build de debug. A [verificação da conversa](../scripts/inbox/README.md) é um exemplo com lista virtualizada, imagens da rede, abas e entrada de texto. O [app de quatro abas](../scripts/layout/README.md#switch-between-retained-pages) combina asserções de layout, ações nativas de rolagem e edições em 100.000 linhas. Os mesmos passos rodam em cada host pela CLI pública.

## Comparar pixels renderizados

Para verificar o layout entre plataformas, use distâncias lógicas. Use capturas de tela quando um defeito puder se esconder dentro de um controle do tamanho certo, como um texto cortado. Mantenha uma referência independente para cada combinação de sistema, renderizador, tamanho de janela ou dispositivo, densidade de pixels, tema, idioma, configuração de fonte e versão do driver.

No [exemplo de layout](../scripts/layout/README.md), espere o conteúdo aparecer e capture só os controles com rótulo. Uma janela inteira pode incluir a barra de título, o relógio do sistema, anéis de foco ou outro conteúdo que muda.

%%code 13%%

%%code 14%%

1. Comece com um app exclusivo para testes e dados sintéticos. Cada passo precisa de um nome diferente. A captura precisa de um passo `expect_snapshot` e de `--snapshots PROFILE`. Um perfil separa os arquivos de referência. Ele não muda as configurações do dispositivo. Nomes e perfis aceitam de 1 a 64 letras ASCII minúsculas, algarismos, sublinhados e hifens. Um cenário pode capturar 16 imagens.
2. Na primeira execução, espere uma saída diferente de zero e `NO_BASELINE`. Examine cada PNG `actual` em `ui.snapshots` antes de copiá-lo para o caminho `baseline` indicado. Para o cabeçalho acima, esse caminho é `tests/snapshots/web/chromium/profile-wide-light/case-note_details/shot-header.png`. Os caminhos são relativos ao diretório do manifesto do app. Faça commit das referências revisadas junto com o teste. A CLI nunca grava na árvore de referências.
3. Repita o mesmo comando. Uma correspondência exata informa `matched` com zero pixels alterados. Uma renderização diferente retorna `SNAPSHOT_MISMATCH`. Abra as imagens `expected`, `actual` e `diff` em `target/rnkit/test-results/`. Uma pasta nova a cada vez preserva as falhas anteriores. Esses arquivos podem conter texto mostrado no app. Revise-os localmente antes de compartilhá-los.

`app.expect_snapshot("expanded")` captura a janela de teste ou o viewport do navegador. `app.element("note.title").expect_snapshot("title")` exige um ID único. Depois de cada interação, espere o conteúdo ficar estável com uma asserção de texto, estado ou geometria. No app de teste, desative o conteúdo em movimento. Um snapshot não espera que uma animação, um relógio ou uma busca na rede terminem.

| Driver | O que captura e exigências adicionais |
| --- | --- |
| macOS | ScreenCaptureKit, macOS 14 ou mais recente, uma única janela visível do app e permissão de captura de tela já concedida |
| Windows | Windows Graphics Capture na janela aberta, Windows 10 build 19041 ou mais recente, .NET 8 e um dispositivo gráfico compatível |
| iOS | XCTest em um simulador, uma única janela do app em primeiro plano, sem teclado nem alerta |
| Android | PixelCopy da activity em foco na API 28 ou superior. Use um APK depurável e a mesma chave de assinatura de debug no executor temporário. Janelas protegidas ficam de fora. |
| Web | Viewport ou elemento visível do Playwright no site temporário. O cursor fica escondido durante a captura. |

O executor de imagens do Android instrumenta o app de debug para ler a própria janela dele. Passos comuns do Android, sem imagens, usam um pacote de executor independente. Builds de release do Android com snapshots retornam `SNAPSHOTS_REQUIRE_DEBUG`. Os drivers não recorrem a uma captura do desktop ou do dispositivo inteiro.

A comparação usa pixels RGBA decodificados. Valores RGB totalmente transparentes são ignorados. Uma mudança de tamanho conta todos os pixels fora da interseção dos quadros. As imagens precisam ser arquivos PNG de até 48 MiB, com cada lado entre 1 e 8192 pixels e no máximo 16.777.216 pixels ao todo. Uma captura ou referência inválida informa `SNAPSHOT_UNAVAILABLE`. O rosa marca os pixels alterados. Com proporções muito diferentes, só a imagem de diferença pode ser reduzida à metade. `changedPixels` sempre conta os pixels originais.

A comparação acontece depois da reprodução. Uma falha do driver continua sendo o resultado principal, mesmo que uma imagem anterior seja diferente. Nos outros casos, `ui.observed` registra o número de passos reproduzidos, `ui.completed` para antes da primeira falha de imagem e `ui.snapshots` lista todas as capturas concluídas.

## Ler um resultado

`--json` escreve um único resultado em stdout. Os logs de build e do driver vão para stderr. Confira o código de saída, `ok`, `ui.status` e o número de passos concluídos. Um build pode dar certo antes de um driver falhar. Em uma ação que falha, `ui.failedStep.number` conta a partir de um, e `ui.completed` conta só os passos anteriores bem-sucedidos. `MISSING`, `AMBIGUOUS` e `STATE` distinguem um elemento que falta, várias correspondências e um controle que nunca chegou ao estado pedido. Um dispositivo, driver ou permissão indisponível, ou um host não compatível, não conta como aprovação.

Para exercitar a correspondência de IDs e a ambiguidade em um app descartável, na árvore de código do SDK, rode `RNKIT_CHECK_UI=1 sh tools/rnkit/check-build.sh macos`. Escolha outra plataforma se precisar. `RNKIT_DEVICE` e `RNKIT_BROWSER` selecionam o dispositivo de teste ou o navegador para esse script.
