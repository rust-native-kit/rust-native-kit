<!-- english: 038210911216 -->
# Criar um projeto

O que o `rnkit init` gera, as ferramentas de build de cada plataforma e os modelos iniciais.

Instale a CLI com `cargo install rnkit`. Os apps criados por ela usam os crates publicados da mesma versão. Já a CLI compilada de um checkout com `./scripts/install.sh` usa caminhos locais para esse checkout, então não apague o diretório. Para escolher um dos dois, use `--registry` ou `--kit-path PATH`. Veja o [ensaio de publicação](../release.md) para testar versões exatas do Cargo com crates empacotados localmente.

%%code 1%%

Em um terminal interativo, rode `rnkit init my-app` e escolha as plataformas com as setas, a barra de espaço e Enter. Com `--targets`, você pula essa escolha, e `--id com.example.reader` define o [identificador para as lojas](settings.md#identifier-and-version). O app padrão tem as abas Home e Docs. Para usar o diretório atual, rode `rnkit init . --name reader --targets web`. Todo app já vem com um [AGENTS.md e uma conexão para assistentes de IA](ai.md). Se não quiser, passe `--no-ai`. Antes de gravar qualquer coisa, o init verifica se há conflitos. Use `--kit-path <checkout>` quando a CLI tiver sido compilada em outro lugar. Mantenha o SDK e o app nas mesmas posições relativas ou atualize os caminhos das dependências locais do workspace em Cargo.toml.

A CLI, o README gerado e o guia do assistente sugerem o primeiro alvo que você escolheu, desde que ele rode no seu sistema operacional. Se não rodar, sugerem o desktop local ou, na falta dele, outro alvo escolhido que funcione no sistema. `rnkit doctor <platform>` verifica as ferramentas.

Comece com as plataformas de que você precisa. Mais tarde, rode `rnkit target add ios,android` no diretório do app. O comando preserva os hosts existentes, os arquivos-fonte e as configurações de perfil personalizadas. Se algum arquivo novo for entrar em conflito, ele para antes de instalar os hosts. Antes de usar `--locked`, rode `rnkit check --target ios` com a toolchain adequada ou `cargo generate-lockfile` para resolver as dependências novas. Revise o lockfile resultante.

O app novo tem o seu próprio workspace do Cargo. Todos os [pontos de entrada nativos](../../tools/rnkit-build/templates/hosts) usam o mesmo crate do app. Comece pela [tela Home](../../tools/rnkit-build/templates/app/src/screens/home/mod.rs). A [entrada do app](../../tools/rnkit-build/templates/app/src/app.rs) gerada liga as abas às suas rotas.

Rode `rnkit doctor` em qualquer diretório para ver o que cada plataforma exige. Dentro de um app, ele também verifica as configurações e os arquivos de host do projeto. Ele encontra o Android SDK, o JDK e o Gradle nos lugares em que o Android Studio, o Homebrew e o wrapper do Gradle os instalam, então `ANDROID_HOME` e `JAVA_HOME` são opcionais. Os scripts de instalação acrescentam o diretório de binários do Cargo ao PATH do usuário quando ele não está lá. Se o Cargo já está no PATH, você também pode usar `cargo install --locked --path tools/rnkit`.

| Plataforma | Desenvolver | Gerar a versão de release |
| --- | --- | --- |
| iOS | `rnkit dev ios` | `rnkit build ios` |
| Android | `rnkit dev android` | `rnkit build android` |
| macOS | `rnkit dev macos` | `rnkit build macos` |
| Windows | `rnkit dev windows` | `rnkit build windows` |
| Web | `rnkit dev web` | `rnkit build web` |

Use `--debug` para gerar um artefato sem otimização. Um build nunca instala o app. A forma antiga, `rnkit build --target PLATFORM`, continua gerando debug por padrão e, no iOS, continua voltada para o simulador.

Se o app tem uma só plataforma, `rnkit build` já a usa. Se tem várias, passe `--target` ou escolha no terminal. Fora do app, use `--manifest-path <app>/Cargo.toml`. Antes de usar `--locked`, rode `cargo generate-lockfile` ou `cargo test` uma vez e faça commit do Cargo.lock. Essa opção verifica o lockfile do Cargo. As ferramentas nativas resolvem as próprias dependências. Comandos posicionais, como `rnkit build ios`, geram builds de release. Use `--debug` para depurar. A forma antiga com `--target` continua com debug por padrão. No fim, o build mostra o caminho do artefato em `target/rnkit`. Instalar e abrir o app fica por sua conta.

| Alvo | Ferramentas de build usadas pelo modelo inicial | Saída |
| --- | --- | --- |
| macos | Mac com Xcode e a toolchain nativa do Rust | .app do AppKit com assinatura ad hoc local |
| ios | Mac com Xcode e `aarch64-apple-ios` | .app para dispositivo, sem assinatura. Use `--simulator` com `aarch64-apple-ios-sim` para um build de simulador |
| android | `aarch64-linux-android`, JDK 17, SDK 36, NDK 27.1.12297006, Gradle 9.4.1 | APK ARM64 para a API 28 ou superior por padrão. [Escolha outras ABIs](../release.md#android-cpu-targets). Use `--release --android-bundle` para um AAB. As saídas de release não são assinadas por padrão |
| windows | Windows x64 com MSVC, Windows SDK, .NET 8 Desktop e `x86_64-pc-windows-msvc` | App.exe do WinUI com os arquivos ao lado. Use `--release --windows-msix` para um [MSIX sem assinatura](../release.md#windows-packages) ou `--release --windows-portable` para um ZIP com os runtimes incluídos |
| web | `wasm32-unknown-unknown` e wasm-pack | Um diretório com o site, para servir por HTTP |

Para Android, defina `ANDROID_HOME` e, se quiser, `ANDROID_NDK_HOME`. O build usa o executável indicado em `GRADLE`, um wrapper adicionado ao host ou o Gradle do PATH. O modelo inicial declara a MainActivity no manifesto e a registra em Rust com `components!`. No iOS, edite o delegate em Swift em App.swift. No macOS, a entrada em Rust chama o AppKit por meio de `macos::run_with_window`.

A CLI compila workspaces com a estrutura criada pelo `init`. Projetos nativos já existentes, como o contador abaixo, continuam com os comandos do próprio host.

## O que vem no projeto

O app novo tem duas abas, Home e Docs, e uma tela de detalhes que abre a partir de Home. Ele já segue os modos claro e escuro do sistema.

| Arquivo | O que contém |
| --- | --- |
| `src/app.rs` | A tela raiz, que monta o app |
| `src/screens/home/mod.rs` | A entrada `#[screen]` de Home |
| `src/screens/details/mod.rs` | A tela de detalhes e a ação de voltar |
| `src/screens/docs/mod.rs` | A aba Docs |
| `src/screens/docs/link.rs` | O `#[component]` de um link da documentação |
| `src/router/tabs.rs` | As abas, com títulos e ícones |
| `src/router/routes.rs` | Os endereços, como `/home/details` |
| `src/components/` | O que as telas compartilham |
| `src/theme.rs` | As cores dos modos claro e escuro |
| `tests/ui.rs` | O teste `open_details`, que controla o app em execução |

### Como acrescentar um recurso

Mantenha cada tela em `src/screens/<name>/mod.rs`. Um componente usado só naquela tela fica em um arquivo ao lado. Por exemplo, `screens/docs/mod.rs` declara `mod link;` para usar o link de `screens/docs/link.rs`. Controles usados em várias telas ficam em `src/components/`.

O componente compartilhado `page` dá a cada tela 20 unidades de padding horizontal. O conteúdo usa `.fill_width().max_width(480)` e é medido pelo contêiner nativo no primeiro quadro e a cada redimensionamento, inclusive durante o hot reload.

Quando o recurso precisar de estado compartilhado ou de trabalho nativo, crie os módulos abaixo. Declare-os em `src/lib.rs` com `mod models;` e `mod api;`.

| Crie quando precisar | Exemplo |
| --- | --- |
| `src/models/inbox.rs`, exportado por `src/models/mod.rs` | Defina `#[model] struct Inbox` e um `impl Inbox` com um método `mark_read`. Um botão pode chamar `model::<Inbox>().mark_read(id)`. |
| `src/api.rs` | Coloque aqui as funções com `#[api]`. Use `Service` para um cliente nativo compartilhado e `Callback::forward` para observar as mudanças dele. |

Veja [métodos de modelo e gravações em ordem](../guide/state.md#model-methods-and-ordered-saves) e [serviços nativos](../guide/api-functions.md#open-a-native-service). Essa organização é só uma convenção: as macros funcionam do mesmo jeito em projetos que dividem os módulos de outra forma.

O app vem com um `AGENTS.md` para [assistentes de IA](ai.md). Depois de mudar os alvos, rode `rnkit ai` para atualizar os comandos.
