<!-- english: 73d4237673f4 -->
# Configurações do app

Nome, ícone, esquemas de URL, imagens, fontes e tamanho da janela: tudo fica no Cargo.toml do app.

O [manifesto do contador](../../examples/counter/Cargo.toml) guarda as configurações de exibição compartilhadas. O build do host chama o [rnkit](../../tools/rnkit) automaticamente. O [rnkit-build](../../tools/rnkit-build) lê o manifesto do app na máquina de build. Nenhuma das duas ferramentas faz parte do app em execução.

%%code 1%%

O RNKit já define [`CADisableMinimumFrameDurationOnPhone`](https://developer.apple.com/documentation/bundleresources/information-property-list/cadisableminimumframedurationonphone) nos builds de iOS, para que os apps possam pedir toda a faixa do ProMotion nos iPhones compatíveis. Quem escolhe a taxa de atualização de fato é o iOS. Para desativar, defina `high_refresh_rate = false` em `[package.metadata.rnkit.ios]` e recompile o app.

Se este Mac tem certificados de várias equipes, defina `team` com o ID de dez caracteres da sua equipe de desenvolvimento da Apple. A variável de ambiente `RNKIT_IOS_TEAM` tem prioridade.

Em `rnkit run` e `rnkit dev`, o dispositivo escolhe a primeira CPU compatível na sua ordem de preferência. Builds avulsos usam ARM64 por padrão. Veja [alvos de CPU do Android](../release.md#android-cpu-targets) para gerar um APK com várias ABIs, um App Bundle e verificar páginas de 16 KB.

Hosts Android novos ativam a [otimização do R8](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization) para APKs e app bundles de release. Defina `shrink = false` para comparar com uma versão sem otimização. Sem essa configuração, vale a escolha do host Gradle. Builds de debug não mudam. O [guia de publicação](../release.md) fala de mapas de símbolos e JNI.

O nome de exibição não pode ficar vazio. Os esquemas de URL, opcionais, são nomes distintos em minúsculas, sem `://`. O ícone, também opcional, é um PNG quadrado com caminho relativo ao Cargo.toml do app e até 4096 pixels de lado. Para iOS, use uma imagem opaca de pelo menos 1024 × 1024. Um app sem essa configuração recebe o [ícone do RNKit](../../tools/rnkit-build/assets/icon.png). Se o host já define um ícone nos próprios arquivos, vale o dele.

%%code 2%%

`config` imprime JSON. `doctor` verifica os metadados, os ícones, os diretórios dos hosts escolhidos, as declarações do launcher do Android e o modelo da web. Também informa as ferramentas de build, o certificado de assinatura e os celulares pareados deste computador. Os adaptadores de host chamam `config --target <name> --out-dir <build-directory>` para preparar arquivos em um diretório gerado só para isso. Não aponte para um diretório de código-fonte. A CLI se recusa a usar um diretório com conteúdo que não tenha sido marcado por ela.

| Host | Integração com o build |
| --- | --- |
| iOS e iPadOS | [build.sh](../../examples/counter/hosts/ios/build.sh) passa ao Xcode a família de dispositivos pedida antes de ele planejar o build. A fase de build do Rust no projeto gera a entrada do plist e, se for o caso, compila o catálogo de ícones do exemplo. Ao abrir o Xcode diretamente, mantenha Targeted Device Family de acordo com `supports_tablet`. Uma divergência interrompe o build. |
| Android | O Gradle incorpora ao host o rótulo gerado, o ícone opcional do launcher, a orientação e os filtros de URI. Os esquemas e a orientação usam a única activity MAIN/LAUNCHER. Declarações conflitantes no host fazem o build falhar. |
| macOS | O script do bundle combina nome de exibição, ícone e esquemas com as informações de bundle do próprio app. A janela principal lê o título do bundle. |
| Windows | O MSBuild compila o título e a lista de esquemas gerados e inclui o ICO opcional. Registrar os protocolos no computador do usuário fica a cargo do instalador deste host sem pacote. |
| Web | O script de build insere o título, o link do manifesto e o ícone opcional em `<!-- rnkit:head -->`, em uma cópia do modelo do host. Sirva `target/counter-web`. O registro nativo de esquemas não se aplica a este exemplo. |

Os arquivos dos hosts de plataforma continuam sendo seus. O build aplica por cima o que `Cargo.toml` define e nunca grava neles. Projetos novos podem [encaminhar uma URL recebida](../guide/navigation.md#opening-a-linked-screen) para uma aba mantida em memória. O exemplo de configuração do contador registra o seu esquema independentemente da demonstração de rotas. Outros projetos de host precisam ligar as próprias fases de build.

## Identificador e versão

%%code 3%%

`id` identifica o app em todas as lojas e não pode mudar depois do primeiro envio. As partes dele têm só letras e algarismos, porque nenhum outro caractere funciona em todos os lugares. `ios.id`, `macos.id` e `android.id` o substituem em uma plataforma. O Windows recebe a [identidade](release-app.md#windows) do Partner Center.

Com `build`, a versão do pacote e esse número entram no app em todas as plataformas. Sem as duas configurações, valem os valores de `hosts`, então um app existente não muda.

Mudar o identificador cria outro app: ele é instalado ao lado do antigo e não enxerga os dados dele.

## Tela de abertura

%%code 4%%

`background` pode ser uma única cor. A imagem é um PNG quadrado, e `size` é a largura dela em pontos. Ela aparece no iOS, no Android e no navegador até a primeira tela ficar pronta. macOS e Windows não têm tela de abertura.

Para mantê-la enquanto a primeira tela carrega os dados:

%%code 5%%

Todos os caminhos precisam chegar a `splash::hide()`. No navegador, `keep` não faz nada.

## Ícone do Android em camadas

O Android recorta o ícone no formato do celular e pode aplicar nele as cores escolhidas pelo usuário.

%%code 6%%

`background` é uma cor ou um PNG. Mantenha a parte importante de cada imagem nos dois terços centrais. Em `monochrome`, só conta a transparência. Ele também é o ícone pequeno das notificações.

## Ambientes

Tenha uma versão de teste instalada ao lado da versão real, com um servidor só dela.

%%code 7%%

%%code 8%%

`RNKIT_ENV=dev` faz o mesmo. Leia os valores com `rust_native::app`:

%%code 9%%

`app::id()` e `app::environment()` informam o resto. Quem tem o app consegue ler essas variáveis, então não guarde segredos nelas. O hot reload mantém os valores do app instalado.

## Serviços de push

`google_services`, em `[package.metadata.rnkit.android]`, é o caminho do `google-services.json` do Firebase. `profile`, em `[package.metadata.rnkit.macos]`, é o perfil de provisionamento de um app Mac assinado. [Notificações push](../guide/push.md) explica os dois.

## Links da web

%%code 10%%

Com isso, um link como `https://example.com/note/7` abre o app, e `on_open_url` o recebe. O site precisa autorizar, com um arquivo para cada sistema.

`https://example.com/.well-known/apple-app-site-association`, servido como JSON e sem redirecionamento:

%%code 11%%

`https://example.com/.well-known/assetlinks.json`:

%%code 12%%

O Play Console mostra o fingerprint da chave com que o Google assina. Um ambiente com `id_suffix` precisa de uma entrada própria.

Um host iOS criado antes desta versão precisa das duas funções com `NSUserActivity` do [App.swift atual](../../tools/rnkit-build/templates/hosts/ios/App.swift). O build avisa. No macOS, o entitlement para links da web exige um perfil Developer ID ou da App Store, então acrescente-o você mesmo em `macos.entitlements`. O Windows precisa de um MSIX e de um [arquivo no site](https://learn.microsoft.com/en-us/windows/apps/develop/launch/web-to-app-linking).

## Tamanho inicial no desktop

A tabela opcional `[package.metadata.rnkit.window]` vale para a janela inicial dos apps gerados para macOS e Windows.

%%code 13%%

Use pares positivos de largura e altura, até 65.535. Os limites incluem os próprios extremos. Todos os campos são opcionais. As dimensões descrevem o conteúdo, em pontos ou DIPs, sem a moldura nativa nem a barra de título. O sistema pode impor os próprios limites. Use `environment().size()` para observar as dimensões reais. No Windows, uma janela de tamanho fixo também não pode ser maximizada.

Um app novo começa com `size = [960, 640]` e `min_size = [360, 480]`. Sem um tamanho explícito, o AppKit mede a raiz uma vez antes de mostrá-la e aumenta a área inicial de 400 × 280 dentro da tela visível. Mudanças posteriores não mexem no tamanho de janela escolhido pelo usuário. O WinUI começa no tamanho nativo, a menos que um pedido ou limite exija redimensionar. Os limites são convertidos para o monitor atual. Hosts de celular e de navegador ignoram esta tabela.

Compile com a CLI para aplicar as configurações. O `rnkit init` grava os pontos de entrada uma única vez. Para usar este recurso em um app mais antigo, faça o merge das mudanças da [entrada do macOS](../../tools/rnkit-build/templates/hosts/macos/entry.rs) ou, no Windows, da [entrada em Rust](../../tools/rnkit-build/templates/hosts/windows/entry.rs) e do [host em C#](../../tools/rnkit-build/templates/hosts/windows/Program.cs). Preserve a sua lógica de inicialização e ativação. `macos::run` e `windows::mount_window`, mais antigos, continuam disponíveis para hosts personalizados.
