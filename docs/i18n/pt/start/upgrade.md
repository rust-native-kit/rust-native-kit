<!-- english: 241de859a852 -->
# Atualizar para a 0.4

O Rust Native Kit 0.4 mantém em dia os projetos nativos de um app e define quais partes da API [continuam compatíveis](./stability). A versão 0.3 trouxe [clientes de rede e consultas](../guide/networking) opcionais e o protocolo de inspeção 3. O app, a CLI, o DevTools e os crates de interface compartilhados precisam ser da mesma linha de versões. Um projeto 0.3 pode continuar com as ferramentas fixadas até você estar pronto para recompilar. O formato das telas ainda é o 7.

## Atualize um app do crates.io

Salve o manifesto e o lockfile atuais no controle de versão. Antes de trocar a CLI, encerre qualquer sessão de `rnkit dev` deste app. Rode estes comandos na pasta que contém o manifesto do workspace do app.

%%code 1%%

`rnkit upgrade` atualiza o app e também os crates do mesmo repositório Git que ele usa por caminho, junto com o workspace deles. Um requisito como `"0.3"` vira `"0.4"`, e um intervalo como `">=0.3, <0.5"` fica como está. `rnkit upgrade --check` lista os arquivos e não grava nada.

O comando sempre vai para a versão mais nova. Para reproduzir exatamente a 0.4.0, instale a CLI dela com `cargo install rnkit --version '=0.4.0' --locked`. Na tabela `[workspace.dependencies]` que já existe, mude a versão de cada um dos pacotes abaixo que o seu app usa. Preserve features como `canvas`.

%%code 2%%

Depois de editar à mão, rode `cargo update --workspace`. Revise as mudanças nos dois arquivos do Cargo. Um [pacote de interface](../guide/parts) compartilhado que exige `"0.2"` ou `"0.3"` também precisa de uma versão compatível com a 0.4. Rode `cargo tree -d` para descobrir se há duas versões de um tipo Rust de interface. Confira em `rnkit context --json` se `lock.status` é igual a `matching` e compile todos os alvos que você distribui. Depois comece uma sessão nova de `rnkit dev`.

A CLI compilada com `scripts/install.sh` também atualiza esses apps. Se ela for mais antiga que a versão publicada, a do crates.io a substitui.

## Projetos nativos

Os arquivos em `hosts` são do seu app. `rnkit upgrade` faz o merge do que o kit mudou neles desde que foram criados e mantém o que você mudou. Revise o resultado como qualquer outro merge antes do commit. Quando você e o kit mudaram as mesmas linhas, o arquivo fica como está, e o comando mostra o que ainda falta nele. Um comentário seu ao lado do mesmo código é mantido e não conta como conflito.

`rnkit upgrade --check` e `rnkit doctor` listam os arquivos desatualizados e não gravam nada. Uma atualização para a 0.4 feita por uma CLI anterior termina antes desta etapa, então rode `rnkit upgrade` mais uma vez.

## Apps com caminhos locais

Apps com caminhos locais acompanham o checkout. Atualize esses caminhos ou o checkout e recompile a CLI dele. Ao atualizar um app gerado antes da 0.1.7, revise as [mudanças nos hosts nativos](../guide/layout#window-and-page-bounds) para rotação e conteúdo de borda a borda.

## Para quem vem da 0.3

| Mensagem do compilador | O que mudar |
| --- | --- |
| `non-exhaustive patterns: _ not covered` | Acrescente um braço `_`. Ele é para valores de uma versão futura. Pode acontecer com `Permission`, `PermissionStatus`, `Connection`, `Haptic`, `Curve`, `ImageFit`, `SheetHeight`, `DrawerMode`, `SocketState`, `ListError`, `NavigationError`, `ComputeError`, `PointerKind`, `GestureSignal` e `VisitKind`. |
| `cannot create non-exhaustive struct` | Compare os campos de que você precisa em vez de um `GestureEvent`, `ScrollMetrics`, `CrashReport`, `TransferProgress`, `ImageCacheStats`, `NetworkEvent` ou `NetworkPage` inteiro. |
| `match` ou um literal de struct de `FieldCommand`, `Edit`, `SheetOptions` ou `Font` em um host personalizado | Acrescente `FieldCommand::Tell` e `Select`, `Edit::Selected`, `SheetOptions::max_width`, e `Font::underline` e `strikethrough`. |
| `expected Kind::SecretField` em um renderizador personalizado | Desenhe-o como `Kind::TextField` e esconda as letras. O opcode de criação é 37. `Command::Around` é 38. |

Compile e distribua o host nativo junto com as telas. Um host 0.3 não consegue ler os comandos novos.

## Para quem vem da 0.2

A rede é opcional. Escolha as features do Cargo de que você precisa e mantenha os clientes nativos em `src/api.rs`. Mova os caches de dados compartilhados para um `#[model]`. Apps existentes podem continuar com o próprio transporte. Recompile o host nativo para registrar as funções de API novas, atualize o guia local do assistente com `rnkit ai` e reinicie o `rnkit dev`. Ferramentas que falam diretamente o protocolo do inspetor devem tratar `network.since` e a nova resposta `network`.

Um app gerado antes da 0.3 pode precisar da configuração de lint abaixo, se mencionar `rnkit_vm_guest` no código Rust. Junte-a à tabela `[lints.rust]`, se já houver uma.

%%code 3%%

## Código de tela

Se você vem da 0.1, confira também estas mudanças, feitas na 0.2.

| Código existente ou sintoma | O que mudar |
| --- | --- |
| `keyed(key, build)` | Use [`switch_view(key, build)`](../guide/layout#conditional-content). O nome antigo ainda funciona, com um aviso de deprecated. Acrescente [`.transition(...)`](../guide/animation#timing-and-view-replacement) para animar as trocas. |
| O conteúdo é cortado nas laterais durante um deslize | Dê a página inteira à transição. Aplique o padding ao conteúdo dentro de cada página. |
| Há um handler de toque no fundo só para tirar o foco de um campo | Remova-o nas superfícies padrão do RNKit. Confira a [passagem de foco e o layout com teclado](../guide/text-input#the-keyboard-on-a-phone) na página e nos sheets. |
| Um rodapé deve ficar atrás do teclado | Defina `.keyboard_overlay(|| true)` na pilha mais externa. Não use isso em uma raiz que se ajusta acima do teclado nos hosts móveis compatíveis. |
| Um sheet com rolagem precisa de uma alça acima da lista | Escolha um [sheet com tamanho](../guide/dialogs#choose-the-mobile-sheet-size-and-surface) e chame `.floating_grabber(tint)`. O `.grabber(bool)` que já existia continua funcionando. |

Em um renderizador personalizado, mude `SheetOptions::grabber` para `Option<SheetGrabber>`. Use `Hidden`, `System` ou `Floating { tint }`. Trate `Curve::Bezier` ao fazer match de curvas. Quando fizer sentido, preencha os novos campos de layout e decoração com `..Default::default()`. Adie para `Renderer::finish_updates` o trabalho que precisa de todos os irmãos. Rode as [verificações de interrupção](../transition-testing) em uma tela compilada e em uma recarregada.

## Builds de loja e OTA

Para cada app ainda em distribuição, guarde a revisão antiga do código, a CLI, o lockfile e o registro do build de loja. Um build de loja que usa o formato 6 não consegue aplicar uma atualização de formato 7. Para corrigir esse build, empacote a correção com as ferramentas originais e confira-a com o registro original.

Na 0.3.0, recompile o app nativo, registre o novo build de loja e distribua-o. Confira o [pacote OTA com esse registro](../ota#check-a-store-build) antes de distribuí-lo às instalações correspondentes.
