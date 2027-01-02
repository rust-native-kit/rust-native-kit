<!-- english: af0999648eee -->
# Estado

Como usar estado, memos, efeitos e modelos compartilhados. Quando um valor muda, só as propriedades que o leem são atualizadas.

## Qual tipo de estado usar

`state(|| initial)` pertence à tela ou ao componente atual. O handle é copiável, vale só na thread em que foi criado e não é dono do valor. `.get()` clona o valor. Use `.with(|v| ...)` para um empréstimo curto, `.set(v)` para substituir o valor, `.set_if_changed(v)` para ignorar gravações iguais e `.update(|v| ...)` para editar no lugar. Encerre todos os empréstimos antes de gravar. Para uma resposta que pode chegar tarde, use `.try_set(v)`.

Quando um estado ou memo já contém o valor de que a propriedade precisa, passe o handle direto. Alguns exemplos: `text(title)`, `.enabled(can_save)`, `.gap(spacing)`, `.foreground(accent)`, `.gradient(fill)`, `.text_style(font)`, `.opacity(alpha)` e `progress("Pages").value(count)`. O efeito é o mesmo de ler o valor em uma closure. Use closures quando precisar formatar o valor ou tomar uma decisão local. Uma entrada de mão dupla, como `text_field().value(draft)`, precisa de um estado gravável.

Use um modelo para compartilhar dados entre telas da mesma janela. `#[model]` transforma os campos em handles de estado. `model::<T>()` compartilha uma instância padrão, e `model_by::<T>(key)` mantém uma instância por chave até a raiz ser substituída. Uma instância temporária, com `scoped_model_by::<T>(key)`, é liberada junto com o último consumidor, a menos que `model_by` a fixe. Cada consumidor precisa chamar essa função por conta própria. Cada janela tem o seu próprio armazenamento.

%%code 1%%

## Métodos de modelo e gravações em ordem

Use um modelo para cada parte independente do estado. Você pode lê-lo em um builder, no handler de um botão, no binding de uma propriedade ou em uma tarefa da interface. O RNKit resolve o modelo na janela que criou o callback. Para um worker ou serviço nativo, passe os dados por valor (owned). Mantenha `scoped_model_by` no builder para que o RNKit saiba quando o último consumidor deixa de existir.

%%code 2%%

Um campo comum vira um `State<T>`. Use `#[model(transient)]` para deixar um campo fora dos snapshots de hot reload. O equivalente para um valor local é `transient_state(String::new)`. Os dois mantêm o valor enquanto o dono está montado e voltam ao inicializador quando a VM é substituída.

Com o `#[model(handle)]`, opcional, o campo guarda um handle copiável que tem estado próprio e começa com `Default`. Assim, uma fila em um modelo compartilhado termina de salvar mesmo depois que um sheet filho se fecha. Se fechar o sheet deve cancelar o trabalho, crie a fila nele, com `task_queue()`.

`push` executa os futures na ordem em que foram enviados. `is_pending` acompanha todo o trabalho em aberto. `clear` descarta só o que está na fila. Quando um trabalho falha, o erro fica registrado e o próximo pode rodar. Se uma gravação feita no meio do caminho pode invalidar uma leitura, compare `revision()` antes e depois dela. Substituir a raiz descarta a fila. Uma gravação externa já confirmada ainda pode ter efeito.

## Valores calculados

Uma expressão simples e barata pode ficar na closure da propriedade. Para guardar em cache um cálculo somente leitura, use `state.map(|value| ...)` com uma entrada e `memo(move || ...)` para combinar várias. Os dois retornam um `Memo<T>` e acompanham os valores lidos em cada cálculo. Você pode encadear `.map()` em um memo. A closure recebe uma referência, então nem entradas grandes precisam ser clonadas. O resultado precisa ser owned e implementar `PartialEq`.

Crie cada memo uma única vez, em uma tela, um componente ou no builder de um modelo. Ele roda no primeiro uso e compartilha o resultado até que uma entrada mude. Uma leitura antes do fim de um handler de entrada já vê os valores mais recentes. Se o resultado for igual, as dependências podem mudar sem que os consumidores sejam notificados.

Quando uma mudança precisa chegar a outro sistema, declare `effect` uma vez em um builder. Ele roda depois da montagem e depois que as propriedades e os comandos do lote foram entregues ao renderizador. Se ele retornar uma closure, ela roda uma vez antes da próxima repetição ou na remoção. Uma aba escondida pode continuar montada. Um efeito só acompanha as leituras síncronas feitas no próprio corpo. `untracked` lê um snapshot e não contorna a proibição de gravar durante o cálculo de uma propriedade.

%%code 3%%

Um ciclo que roda um efeito mais de 64 vezes em uma atualização falha e mostra onde o efeito foi declarado. Evite gravar em uma dependência dentro de um efeito. Use `memo` para valores calculados. Tudo o que vem depois de um ponto assíncrono já faz parte de outra atualização.

### Leituras por chave e ações explícitas

%%code 4%%

- `resource(key, load)` busca ao montar e sempre que a chave muda. As chaves implementam `PartialEq + Clone`. Uma requisição nova substitui a antiga. `.reload()` pede a mesma chave de novo, uma vez por lote.
- `async_action(load)` começa ociosa. `.run(input)` retorna false quando há uma requisição pendente ou o dono não existe mais. `.restart(input)` a substitui. Para requisições independentes, use `task` e uma política de ordem definida pelo app.
- As duas aceitam futures que retornam `Result<T, E>`. `.with(...)` funciona sem clonar nenhum dos tipos. Uma falha do carregador preserva `E`. Falhas da infraestrutura de tarefas usam `Interrupted`. Uma requisição em andamento não tem valor anterior.
- `.cancel()` devolve uma operação pendente ao estado ocioso. A remoção descarta o trabalho pendente. O cancelamento consegue descartar uma resposta velha mesmo que ela já esteja na fila para ser entregue. Um servidor remoto pode já ter processado a requisição. Para gravações com efeito externo, conte com a deduplicação ou as transações do próprio serviço.
- O executor da interface constrói o carregador e faz o polling dele. Mantenha curto o trabalho síncrono e passe os cálculos pesados para `compute`.

O handle de um memo, assim como o de um estado, fica na thread de interface em que nasceu.

%%code 5%%

## Exemplos

Quando o valor já está em um estado ou memo, ligue-o direto à propriedade com `text(title)` ou `button("Save").enabled(can_save)`. O [exemplo de nota](../../scripts/fields/README.md) também testa a edição de texto nativa com um teste Rust compartilhado.

O [guia de estado e async](../../crates/rust-native-kit/src/state.md) trata do estado de componentes, de modelos que duram só enquanto uma sala está aberta, de seletores em cache e de limpeza. A [estante sazonal](../../examples/counter/src/lookup.rs) usa `resource(key, load)` para manter só o resultado de busca mais recente e `async_action(save)` para ignorar um segundo salvamento enquanto o primeiro está pendente. Abra `#lookup` na web ou use `--lookup` no exemplo do macOS. O catálogo e os atrasos propositais nas respostas rodam localmente.

Use `cargo run --release -p rust-native-kit --example memo_cost` para comparar o custo das assinaturas e das mudanças não relacionadas com 1, 256 e 4.096 itens. Isso mede o Rust com um renderizador de teste. O tempo não inclui o layout nem a exibição feitos pelo sistema.

## Regras do runtime

- Cada `Runtime` é dono de uma janela. `mount` substitui a raiz. Os builders rodam quando a sua instância é anexada. Funções auxiliares comuns têm o mesmo tempo de vida de quem as chama.
- `state` pertence à tela ou ao componente que está sendo construído. `State<T>` é um handle copiável, só da thread de interface. Use `get` para clonar, `with` para ler por referência, `set` para substituir e `update` para editar no lugar. Termine os empréstimos antes de gravar. Depois da remoção, `try_with` retorna `None`, e `try_set` retorna o valor que não foi usado.
- A closure de uma propriedade assina os estados que lê. As gravações agendam as propriedades afetadas uma vez por lote. O recálculo ajusta as dependências antes de comparar o resultado com o último valor enviado ao host. Se o valor não mudou, nada é gravado no host.
- `press` aplica as mudanças automaticamente. Use `batch` para várias entradas e `flush` depois de gravações ou pedidos feitos fora de um evento. Um lote adia a renderização, mas não desfaz mudanças de estado. Fora de um evento, o código do app usa `updater()`.
- O [exemplo de modelo compartilhado](../../crates/rust-native-kit/tests/models.rs) usa `#[model]` em uma struct com campos nomeados. Cada campo comum vira um `State` independente, inicializado com `Default`. Use `#[model(transient)]` em um campo para que ele comece do zero a cada troca da VM de telas. Use `#[model(handle)]` para um handle composto copiável, como `TaskQueue`. `model::<T>()` compartilha uma instância dentro da raiz montada. `model_by::<T>(key)` distingue as chaves por tipo e valor. Substituir a raiz descarta os modelos dela. Para salas que devem expirar antes, cada consumidor chama `scoped_model_by::<T>(key)` no seu builder. Quando o último consumidor deixa de existir, o modelo é liberado. Uma chamada a `model_by` fixa aquela chave até a raiz ser substituída. Copiar o handle de um estado não prolonga o tempo de vida dele. O exemplo usa handles individuais para as mensagens existentes. O [handle da lista](lists.md) pode inserir, remover e reordenar registros pela chave.
- Uma [tela com resultado](../../crates/rust-native-kit/tests/screen.rs) usa `#[screen(result = T)]` e um handle local de `navigation()`. Retorne `nav.finish(value)` a partir de um botão ou chame `.send()`. O primeiro pedido aceito conclui a tela no fim do lote. `.on_result(...)` recebe `Some(value)` na conclusão ou `None` no cancelamento. Veja em [navegação](navigation.md) as pilhas e apresentações nativas.
