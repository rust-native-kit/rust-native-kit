<!-- english: 960e968f74cb -->
# Hot reload

Edite uma tela com o app aberto e veja a mudança ao salvar. O terminal diz se só uma propriedade foi ajustada, se o código da tela foi trocado ou se o app nativo reiniciou.

%%code 1%%

Deixe o comando rodando e edite qualquer tela em `src`. Funciona em simuladores, emuladores e celulares de verdade.

## Experimente

Execute o app e abra uma tela. Depois mude uma cor, um texto ou um tamanho e salve:

%%code 2%%

Aperte o botão algumas vezes antes de salvar. Depois da recarga, a contagem continua lá.

## O que acontece ao salvar

| Você mudou | O que acontece | Estado |
| --- | --- | --- |
| Uma cor, um texto, um tamanho ou um padding literal compatível, em uma tela ou componente | A propriedade muda na hora, sem compilar | Mantido |
| Um handler ou o corpo de uma tela ou componente | O código Rust novo substitui o antigo no app aberto | O estado compatível pode ser restaurado. Use uma chave com nome para uma seleção personalizada |
| Um [módulo só de testes](/guide/api-functions#what-a-save-does) na estrutura padrão do Rust | O observador ignora a edição | Mantido |
| Uma função `#[api]` ou [código possivelmente compartilhado](/guide/api-functions#what-a-save-does) | O app nativo é recompilado e iniciado | Valores compatíveis de `dev::state` podem ser restaurados |
| Uma dependência, uma imagem, `Cargo.toml` ou o projeto nativo | O app nativo é recompilado e iniciado | Valores compatíveis de `dev::state` podem ser restaurados |

Um erro de compilação não mexe no app em execução. Se o código novo der panic ao iniciar, o app fica com a última tela que funcionava. Corrija o código e salve de novo.

Procure `Patched` quando uma propriedade muda e `Hot reloaded` quando o código da tela é trocado. Nos dois casos, o processo continua rodando. Depois de uma mensagem `Hot reloaded`, a construção da tela e o `on_appear` podem rodar outra vez. Para tocar uma animação de abertura só uma vez, guarde uma flag na tela raiz e confira-a antes de iniciar a animação.

Se o terminal mostrar `Using native dev`, leia o motivo na mesma mensagem. Versões diferentes podem fazer as edições de tela passarem pelo build nativo. Compare `rnkit --version`, em um terminal novo, com `rust-native-kit` no `Cargo.lock` do app. A 0.2 e a 0.3, por exemplo, usam protocolos de inspeção diferentes. Se um guest já preparado se conecta na abertura, o host adia a sua primeira tela. Assim as tarefas e assinaturas nativas de inicialização rodam uma vez só. Se a conexão de desenvolvimento falhar, o host ainda consegue montar a tela embutida. A página sobre [rede](../guide/networking.md) explica a quem cada tarefa pertence e como cancelá-la. Para uma dependência por caminho, compile a CLI a partir do mesmo checkout do kit. Reinicie o `rnkit dev` depois de trocar a versão da CLI, porque uma sessão aberta continua rodando o binário que a iniciou.

Em um `#[model]` de nome inequívoco, o corpo de métodos inerentes simples pode ser recarregado, desde que só a interface os use. O observador e o gerador de chaves de API rastreiam os identificadores pelos arquivos-fonte do app. Um método chamado por código nativo, mesmo por meio de outro método, continua fazendo parte do host. Assinaturas, declarações de campos, métodos com atributos e implementações de traits ainda podem exigir um rebuild nativo.

Se o log disser `Native rebuild required by impl` ou citar uma função auxiliar, veja o arquivo e a linha indicados. Um pacote com `#[api]` ou `#[native_view]` pode compartilhar código Rust comum com o host nativo. Mantenha o que só monta interface em funções `#[component]` que retornam `impl View`. Uma lista, por exemplo, pode receber o modelo como argumento e montar as linhas, enquanto o modelo fica com os dados e os métodos. Mover esse código pode exigir um rebuild nativo. Depois disso, as edições dentro do componente podem ser recarregadas no mesmo processo.

`rnkit dev macos --locked` mantém o hot reload disponível. A VM usa um lockfile privado para o wrapper gerado. Antes de compilar, a CLI confere versões, origens e checksums dos pacotes com o lockfile do app. Ela resolve a VM offline e, se isso falhar, roda `cargo fetch --locked --target wasm32-unknown-unknown` no app e tenta offline outra vez. O lockfile do projeto não muda. A falta de uma toolchain ou uma dependência não compatível ainda pode exigir um build nativo.

`Compiling` sozinho não diz se o app reiniciou. Procure `process retained` ou um novo `native launch`. Veja os [diagnósticos do observador](../devtools.md#understand-a-native-rebuild).

## Como garantir que um valor seja mantido

Em uma recarga sem reinício, `state` pode manter um número, `bool`, `char`, `String` ou um `Option` de um desses tipos. Por exemplo, uma resposta escolhida com `state(|| None::<String>)` continua escolhida quando você edita o botão de enviar. Se você limpar a resposta, ela continua limpa, mesmo que o inicializador retorne `Some`. A chamada precisa ser única entre as views montadas e manter a mesma posição no código, o mesmo caminho do inicializador e o mesmo tipo.

Use `transient_state(|| false)` para uma requisição em andamento e `transient_state(String::new)` para dados privados digitados pelo usuário. Esses valores ficam fora dos snapshots da VM. Campos de um modelo seguem a mesma regra com `#[model(transient)]`. Quando a VM muda, o RNKit zera juntos o trabalho pendente, os erros e a revisão de uma `TaskQueue`. Um ajuste de propriedade mantém a VM e as tarefas dela.

Se o estado pode mudar de linha no código, use um valor com nome.

%%code 3%%

Em um reinício automático, a tela em execução passa valores pequenos de `dev::state` para o próximo build. Use uma chave única e mantenha o tipo e a versão. Aumente o `1` quando o significado mudar. Use isso só para dados não sensíveis. Valores com nome precisam de `Display` e `FromStr`. A recuperação automática de `Option` só vale para recargas sem reinício. Os [limites do reinício](run.md) são 8 KiB por valor e 64 KiB no total. Um `state` comum começa do zero depois de um reinício. Aperte `R` para zerar os dois.

## O que o código recarregado pode usar

Depois que você salva, o código das telas roda dentro do app aberto. Ele pode usar as views do kit, estado, navegação, `device`, além de `task`, `sleep`, `resource` e `async_action`. Durante uma sessão de desenvolvimento, `compute` e um `#[worker]` rodam imediatamente na thread de interface. No app final, esse trabalho vai para outra thread.

`SystemTime::now()` pergunta a hora atual ao app. `Instant::now()` usa um relógio monotônico, então mudar a hora do dispositivo não afeta os timers. Há um exemplo com `chrono::Local` em [hora local](/guide/api-functions#show-the-device-s-local-time).

Uma biblioteca que abre sockets ou arquivos, ou um banco de dados, não roda ali. Coloque o código que a usa em uma função marcada com [`#[api]`](/guide/api-functions). A função fica no app como foi compilada, e suas telas a chamam e continuam recarregando. Mudar uma função dessas recompila o app, e o `rnkit dev` avisa.

Um controle da plataforma, como um switch do AppKit, pode participar do hot reload com [`#[native_view]`](../native/index.md#hot-reload-for-a-platform-view). A tela e os handlers recarregam na hora. Mudanças na factory registrada recompilam o app. Closures de plataforma não registradas ainda podem exigir um build nativo.

## Teclas

| Tecla | O que faz |
| --- | --- |
| `r` | Compila o código de novo e recarrega o app, mantendo o estado |
| `R` | Compila o app nativo de novo e o inicia do zero |
| `d` | Abre o [DevTools](../devtools.md) |
| `q` | Encerra a sessão |

## Como funciona

`rnkit dev` compila suas telas para WebAssembly e as executa no app que já está aberto. Os controles na tela continuam nativos. `rnkit run` e `rnkit build` compilam tudo para código de máquina e deixam o código de recarga de fora.

Por isso uma sessão de desenvolvimento é mais lenta que o app final. Meça o desempenho com `rnkit run ios --release`.

[Executar e editar um app](run.md) traz os detalhes sobre dispositivos, logs e limites. O mesmo interpretador também pode levar [atualizações a um app publicado](../ota.md).
