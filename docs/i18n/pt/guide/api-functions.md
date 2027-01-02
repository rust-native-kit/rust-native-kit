<!-- english: c99d192d0b79 -->
# Funções de API, arquivos e bancos de dados

Marque uma função com `#[api]` quando ela usar a rede, um arquivo, um banco de dados, uma thread ou uma biblioteca Rust que use algum deles. Suas telas a chamam como qualquer outra função, e o hot reload continua funcionando.

Para HTTP, acrescente `"http"` às features de `rust-native-kit`. [Rede](./networking.md) explica a escolha de features, novas tentativas, renovação de sessão, transferências, cache, sockets, gRPC e diagnósticos.

%%code 1%%

Na tela, a chamada é normal:

%%code 2%%

## Por que marcar a função

Enquanto o `rnkit dev` roda, e depois de uma [atualização over-the-air](/ota), suas telas rodam em um interpretador dentro do app. É isso que faz uma mudança aparecer em um segundo. O interpretador não tem sockets, arquivos nem bibliotecas C.

Uma função marcada com `#[api]` continua como código de máquina no app. As telas mandam os argumentos, ela roda no app e retorna o resultado.

Em um app gerado por `rnkit build`, a marca não faz nada. A função é chamada diretamente, sem custo.

## O que uma função `#[api]` pode receber e retornar

| | |
| --- | --- |
| A função | Uma `fn` simples ou uma `async fn`, fora de qualquer `impl` |
| Argumentos | Valores ou referências `&` a eles. Nada de `&mut` |
| Resultado | Qualquer valor, inclusive um `Result` |
| Tipos | Tudo o que o serde consegue gravar e ler: derive `Serialize` e `Deserialize` |

Acrescente o serde ao app uma vez:

%%code 3%%

Estado, views e closures ficam do lado das telas. Passe os valores que eles guardam.

## Abrir um serviço nativo uma única vez

Um app nativo pode manter um banco de dados, um cliente de SDK ou um pool de conexões em `Service<T, E>`. Defina-o ao lado das funções `#[api]`, em `src/api.rs`. A primeira chamada o abre em um worker que pode bloquear. Todas as janelas e telas substitutas compartilham esse resultado enquanto o processo existir. Se a inicialização falhar, a próxima chamada pode tentar de novo.

%%code 4%%

Este exemplo é para os quatro hosts nativos. Para um build de navegador, forneça uma implementação própria da função. A VM de telas usa o corpo original do host. Ela só precisa dos argumentos e do tipo de retorno serializáveis.

Use `Service::new(open)` quando o seu tipo de erro implementar `From<ComputeError>`. `with_error` aceita uma função de conversão para o tipo de erro de uma biblioteca. `get().await` retorna uma referência compartilhada para chamadas curtas, que não bloqueiam. `run` passa a operação ao runtime assíncrono. As entradas, o future, o resultado e o erro precisam ser `Send`. Se quem espera for descartado, o cancelamento é pedido no próximo ponto de yield. O serviço não é ligado ao usuário conectado, então limpe os dados da conta no logout.

Mantenha as credenciais da plataforma no host. O [armazenamento nativo](device.md#native-storage) cuida dos caminhos do sistema e dos cofres de chaves. Em um simulador, `rust_native::dev::local_server(8080)` monta a URL de desenvolvimento. Em dispositivos físicos, use um endpoint explícito.

## Avisar uma tela quando algo acontece

Se um cliente nativo fornece um stream assíncrono, dê ao host um `Callback<T>`. O RNKit encaminha os valores na thread de interface, na ordem de entrega, e cancela a assinatura quando o dono fecha. O exemplo abaixo usa um serviço `CLIENT` já existente, cujo método `unread_counts()` retorna um stream `Send + 'static` de valores `u64`.

%%code 5%%

Crie o callback na tela que deve receber as atualizações.

%%code 6%%

Para um loop de recepção assíncrono próprio, use `changed.listen(move |sender| async move { ... })`. Os dois auxiliares rodam no runtime nativo. Fechar o dono encerra uma assinatura ociosa, mesmo que ela esteja esperando o próximo evento. Para que o cancelamento funcione, o loop precisa ter pontos de await.

Quando um SDK já entrega eventos na própria thread, passe a ele um clone do callback. Chame `changed.call(value)` a partir dessa thread. Pare o emissor se a chamada retornar `false` ou se `changed.is_closed()` for true. Os clones de um callback compartilham uma só fila.

Se uma tela substituta não conseguir iniciar, a atual continua recebendo eventos. Uma recarga bem-sucedida fecha os callbacks antigos e descarta os futures `#[api]` não concluídos das telas antigas. Recarregar não desfaz gravações nem requisições que já saíram do app.

## Deixar um pacote fora das telas

Um pacote que não compila para o interpretador interrompe o hot reload do app inteiro. O `rnkit dev` diz qual é:

%%code 7%%

Siga a instrução e use o pacote só dentro de funções `#[api]`:

%%code 8%%

%%code 9%%

Escreva o nome do pacote dentro da função, como acima, ou coloque as linhas `use` ali. Um `use` no topo do arquivo também é compilado para as telas.

Um módulo inteiro também pode ficar de fora. Só funções `#[api]` podem chamá-lo:

%%code 10%%

## Mostrar a hora local do dispositivo

Use `SystemTime::now()` para uma data e hora e `Instant::now()` para o tempo decorrido. Para exibir a hora local do dispositivo, deixe o app consultar o fuso da data que você vai mostrar. Isso também leva em conta o horário de verão.

%%code 11%%

%%code 12%%

A partir da tela, passe segundos Unix para `local_label`. Para a data de hoje, use `device::today()`. Mantenha `chrono::Local` em uma função do host. No interpretador, ele pode exigir funções do navegador, como `getTimezoneOffset`. Se você desativar essas features, pode acabar recebendo UTC sem nenhum aviso.

## O que acontece ao salvar

| Você muda | `rnkit dev` |
| --- | --- |
| Uma tela ou um componente | Atualiza a tela em execução quando a mudança permite |
| O corpo de um método comum de modelo usado só pela interface | Pode recarregar no mesmo processo nativo |
| Testes em um arquivo declarado só por `#[cfg(test)] mod tests;` | Não mexe no app em execução, na estrutura padrão de módulos do Rust |
| Uma função `#[api]` | Recompila o app e o inicia |
| Uma função auxiliar compartilhada com uma função `#[api]`, mesmo em outro arquivo | Recompila o app e o inicia |
| Um módulo que fica fora das telas | Recompila o app e o inicia |

Procure `Native rebuild required by` no log de desenvolvimento. Quando o observador consegue identificar a declaração, a mensagem traz o nome e o lugar dela, como `#[api] fn load_profile at src/api.rs:83`.

Use [`dev::state`](/start/hot-reload#keep-a-value-for-sure) para conservar um valor pequeno e não sensível nesses reinícios automáticos.

Em um `#[model]` com nome único, o kit compara os métodos inerentes simples com o código nativo do pacote inteiro, incluindo chamadas indiretas. Editar só um corpo usado pela interface pode manter o processo nativo. Mudanças nos campos do modelo, em assinaturas, impls de traits, imports, funções auxiliares comuns ou em um método usado por código nativo podem causar um rebuild. Nomes ambíguos e arquivos-fonte indiretos continuam com a verificação conservadora. Para uma seção reutilizável de uma tela, use `#[component]` e retorne `impl View`. Assim você edita o layout e os handlers dela sem reiniciar o app.

Nos testes, o kit confere a declaração do módulo pai. Um arquivo chamado `tests.rs` ainda pode conter código de produção. A verificação conservadora continua valendo quando um pacote usa `#[path]` ou as macros `include!`, `include_str!` ou `include_bytes!` do Rust, porque outro módulo pode usar o mesmo arquivo. Mudar a própria declaração ainda pode exigir um build.

A verificação não segue dependências até outros pacotes nem acompanha arquivos gerados fora de `src/`. Aperte `R` depois de mudá-los.

## Atualizações over-the-air

Uma atualização muda telas. Ela não pode mudar uma função `#[api]`, porque isso é código de máquina do app que está na loja.

`rnkit ota pack` lista as funções `#[api]` que a atualização chama. Com um [registro do build de loja](/ota#check-a-store-build), ele também compara as chaves completas delas antes de assinar. O app confere de novo antes de mostrar a atualização. Se uma função faltar ou tiver mudado, o app mantém a tela anterior e registra no log `api functions changed` com o nome da função.

A chave de cada função inclui o mesmo código compartilhado que o `rnkit dev` verifica. Se um build de loja antigo incluiu código de teste nas chaves, compare a atualização nova com o registro daquele build antes de publicar. Distribua um novo build de loja quando esse código mudar. Apps compilados com as chaves antigas, só de função, também precisam de um build novo para aceitar atualizações que chamam essas funções.

## Regras para lembrar

- Uma função `#[api]` roda na thread de interface, como um handler. Trabalho demorado deve ficar em uma `async fn` com await ou em [`compute`](/guide/background).
- Uma `async fn` roda com o runtime Tokio do kit, então os tipos do Tokio funcionam dentro dela.
- Um panic dentro de uma função `#[api]` encerra aquela chamada. A tela que a chamou para, como pararia com um panic próprio.
