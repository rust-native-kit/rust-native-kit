<!-- english: 4dd2d2ebbcfc -->
# Tarefas em segundo plano

Tarefas async que pertencem a uma tela e cálculos fora da thread de interface.

A [prévia de paletas](../../examples/counter/src/work.rs) usa uma só declaração para os cinco hosts. Experimente `--work` no macOS, `--rust --work` no Windows ou `/#work` na web. Escolha várias prévias rapidamente. Vale a última seleção.

%%code 1%%

- Chame `task(async move { ... })` dentro de um builder, de um hook de aparição, de um evento ou de um updater. O primeiro poll vem depois do evento atual. O future continua na thread de interface original e pode guardar estado da interface. Cada trecho síncrono precisa ser curto. Retorne `()` ou `Result<(), E>` com um erro que possa ser exibido. Uma tarefa criada por outra herda o mesmo escopo.
- Descartar o handle não interrompe a operação. Use `cancel()`, `status()`, `is_finished()` e `error()` para controlar uma operação. `latest()` substitui a requisição anterior daquele grupo. Remover um componente cancela os futures em aberto antes dos hooks de descarte. Enquanto uma aba escondida continua montada, as tarefas dela seguem rodando. O cancelamento não desfaz gravações em outro serviço.
- Builds nativos compartilham um runtime Tokio de várias threads, criado sob demanda. Antes da primeira tarefa, um host pode chamar `rust_native::install_runtime(handle)` para fornecer um runtime de várias threads já em execução, com tempo e E/S ativados. O trabalho de CPU independente passa por `spawn_blocking`. Um limite por processo, de um a quatro trabalhos e 64 pedidos na fila, não afeta as operações assíncronas comuns de arquivo. Um trabalho em execução segura a sua vaga até terminar. Laços longos podem consultar `worker_cancelled()`. Esses limites são provisórios.
- Para trabalho portável, use `#[worker]` em uma função síncrona, sem unsafe, com um único argumento passado por valor. Use uma tupla ou struct para várias entradas. Entradas e saídas precisam ser `Send` nos hosts nativos e aceitar Serde na web. A constante gerada também oferece `.call(input)` para testes unitários. Código só nativo pode passar a `compute` uma função comum ou uma closure `Send`.
- O build da web gera `rnkit-worker.js`. Sirva-o junto com o HTML gerado e o diretório `pkg/`. Um worker recebe um módulo Wasm compilado, o nome de um export e um buffer transferível. Vetores de bytes puros dispensam a serialização. Os outros tipos usam Postcard. Até dois workers atendem uma página. Cancelar um trabalho em execução encerra o worker. Um worker bloqueado ou uma fila cheia informam um erro. O cálculo de um worker nunca passa para a thread de interface.
- Os dispatchers da plataforma juntam os despertares, fazem poll de no máximo 32 sinais inicialmente prontos por turno, conferem um limite de 2 ms entre os polls e agrupam as renderizações por janela. Esse limite não consegue interromper um único poll lento. Renderizadores de teste personalizados podem avançar um turno com `rust_native::dispatch::drain()` e depois chamar `Runtime::flush()`. Um loop de eventos personalizado instala com `dispatch::install` uma notificação segura entre threads, que agenda `drain` na thread de interface original.

## Filhos na borda

O raio arredonda a caixa, mas não o conteúdo. Para recortar os filhos na borda arredondada, acrescente `.clip()`.

%%code 2%%

Nas plataformas da Apple, isso corta também a sombra da própria caixa. Nesse caso, coloque `.elevation(...)` em outra caixa em volta.
