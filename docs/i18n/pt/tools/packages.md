<!-- english: 2afb3a43e8b6 -->
# Pacotes nativos

Distribua código Swift, Kotlin, C# ou JavaScript dentro de um pacote Rust.

Para HTTP, consultas compartilhadas, WebSocket, gRPC ou tráfego de debug, comece pelos [pacotes de rede do RNKit](../guide/networking.md). Em um app gerado pelo RNKit, ativar um desses clientes só exige uma feature do Cargo.

Um componente feito de views do kit não precisa de nada disso: [Crie seu componente](../guide/parts.md) mostra como escrever, testar e publicar um. Uma dependência Rust comum só precisa do Cargo. Um pacote com imagens as lista em `[package.metadata.rnkit] images` e as usa com `asset!("assets/...")`. Os apps incluem essas imagens automaticamente, veja [Imagens dentro de um pacote](../guide/images.md#images-inside-a-package). Como modelo de pacote com código nativo, veja [o observador de cinco plataformas](../../tools/rnkit-build/tests/fixtures/observer). Para experimentá-lo em um app gerado, acrescente estas seções ao manifesto e ajuste o caminho relativo até o seu checkout do SDK.

%%code 1%%

%%code 2%%

No navegador, confira o atributo `data-extension` de `main#app`. Pare o servidor e rode sem `--features observer` para removê-lo. No macOS e no iOS, procure `RnkitObserver attached` no log do aplicativo. O Android usa a tag de log `RnkitObserver`. No Windows, a extensão acrescenta “· Observer” ao título da janela.

`check` roda a verificação de tipos do Cargo para o host escolhido. Ele compara os [metadados do Cargo](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) com os artefatos compilados do alvo e percorre as dependências normais, as mais básicas primeiro. Uma dependência compartilhada com aliases diferentes é registrada uma vez só. O plano inclui o caminho até cada pacote selecionado. `build`, `run`, `dev` e a parte de host de `test` também compilam o código da plataforma. O check não garante que a assinatura de uma entrada nativa esteja certa nem que o SDK exista no dispositivo.

O **autor do pacote** declara um único `[package.metadata.rnkit.extension]` ou um array de tabelas. Esta é a parte Android de um pacote que só roda quando o app escolhe a feature de câmera.

%%code 3%%

- Cada tabela de plataforma aceita `sources`, com caminhos relativos ao pacote, e um `entry` opcional. Módulos web precisam de uma entrada dessa lista. Use `optional = true` no nível da extensão para permitir que uma plataforma seja omitida. O plano lista os IDs ignorados. Alvos obrigatórios não compatíveis, IDs duplicados, entradas em conflito, caminhos inválidos e versões de dependência incoerentes causam erro antes da linkagem nativa.
- Extensões Android que chamam classes da JVM pelo nome a partir do Rust podem declarar `keep_classes = ["org.example.CameraBridge", "org.example.Camera$Listener"]`. Prefira nomes JVM exatos. Use uma subárvore de pacote como `org.example.camera.**` só para bindings gerados que precisem dela. O RNKit mantém essas classes e os membros delas quando a extensão está ativa.
- Pacotes Android podem acrescentar entradas ao aplicativo no manifesto. `services = [{ name = "org.example.Messages", action = "org.example.EVENT" }]` declara um serviço que só o próprio app pode iniciar, e uma tabela `meta_data` guarda valores simples. `providers = [{ name = "org.example.Files", authority = "example.files" }]` declara um content provider que outros apps só alcançam por um endereço fornecido pelo seu app. A authority é a do app, um ponto e a sua, então dois apps com o pacote podem conviver em um dispositivo. Um valor em `android.meta_data`, no Cargo.toml do app, prevalece sobre o de um pacote.
- `artifacts` aceita coordenadas Maven fixadas no Android e pares de pacote e versão do NuGet no Windows. Os [bindings de bibliotecas Android](../../platforms/android/rnkit-android-libraries/Cargo.toml) escolhem as entradas do Maven conforme as features ativas do Cargo. Pacotes Swift podem listar `frameworks` da Apple. Se o build tiver exigências mais complexas, forneça os adaptadores de SDK nativos no código da extensão ou no host editável.
- O app declara as permissões no [Cargo.toml](../guide/permissions.md) dele ou no manifesto do host. Os pedidos e o tratamento das permissões em execução continuam sob o controle do app.
- `rnkit dev` observa os manifestos das extensões locais selecionadas e o código nativo declarado, incluindo arquivos fora do diretório do app. Use `--watch` para outras entradas de pacotes locais. O relatório do build fica em `target/rnkit/<target>/<profile>/extensions.json`, fora do site publicado. As entradas de host geradas pertencem a esse build e nunca substituem arquivos editáveis do projeto.

| Alvo | Contrato de entrada e limpeza |
| --- | --- |
| iOS, macOS | Um tipo Swift expõe um `install` estático no main actor, que recebe a UIView ou NSView raiz e retorna uma closure de limpeza, também no main actor |
| Android | Um objeto Kotlin ou um `install(Activity)` Java estático retorna `AutoCloseable` para cada activity do launcher |
| Windows | Um `Install(Window)` estático retorna `IDisposable` para aquela janela do WinUI |
| Web | O export nomeado `install(root)` retorna uma função de limpeza. Uma página guardada no cache de voltar/avançar mantém o registro |

O host chama diretamente as entradas tipadas e, em um encerramento normal, libera os registros ativos na ordem inversa. Se o processo terminar de forma abrupta, não há garantia de que as funções de limpeza rodem. O código da extensão tem os privilégios do app. Revise o código nativo e as dependências antes de compilar um pacote desconhecido.
