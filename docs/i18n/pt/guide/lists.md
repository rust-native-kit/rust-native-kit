<!-- english: 8f861a645ebc -->
# Listas

Listas longas que não perdem a posição de leitura quando linhas entram, saem ou mudam de tamanho.

[O exemplo de histórico](../../examples/counter/src/lib.rs) põe uma lista de 100.000 mensagens ao lado de um campo de texto ligado a estado. A lista é dona dos registros e de um índice de chaves `u64` únicas. Cada plataforma pede as linhas à medida que precisa delas. Retorne uma String ou uma string estática para escrever direto em um texto nativo reciclado. Retorne uma View para ter uma árvore de controles interativos. O renderizador pode rodar mais de uma vez e não deve alterar os dados da lista durante a construção.

%%code 1%%

Use `.follow_end(Follow::WhenAtEnd)` para mensagens recebidas. Quando o usuário envia uma mensagem, chame `handle.append_with_follow([message], Follow::Always)?` para mostrá-la mesmo que ele esteja no meio da conversa. O adaptador nativo recebe uma única inserção, com a posição de destino. O próximo `append` comum volta a seguir a política original da lista. `Follow::Never` mantém a posição atual e é o padrão.

O viewport padrão tem 300 × 192 unidades lógicas. Defina as dimensões iniciais com `.min_width()` e `.min_height()`. As linhas começam com 48. Coloque `.row_height(76)` entre `.key(...)` e `.render(...)` para mudar a altura inicial dos registros existentes e dos inseridos. `set_height(key, height)` aplica uma medição tardia. O handle guarda uma referência fraca. Use `try_render` para tratar como erro chaves iniciais duplicadas.

| Tarefa | Handle da lista |
| --- | --- |
| Carregar páginas | `prepend(items)`, `append(items)` |
| Mostrar um envio local em uma única atualização da lista | `append_with_follow(items, Follow::Always)` |
| Inserir ao lado de uma chave | `insert_before(key, items)`, `insert_after(key, items)` |
| Editar um registro existente | `replace(key, item)` com a mesma chave |
| Reordenar uma linha mantendo a altura medida | `move_before(key, target)`, `move_after(key, target)` |
| Remover um registro ou esvaziar a lista | `remove(key)` retorna o item, `clear()` descarta tudo |
| Navegar | `scroll_to_start()`, `scroll_to_key(key)`, `scroll_to_end()` |

## Puxar para atualizar

`.refresh(refreshing, load)` permite puxar a lista para baixo, como em uma [view de rolagem](scrolling.md#pull-to-load-again). `load` roda nesse momento, e a plataforma mostra o próprio indicador de atividade enquanto `refreshing` for true.

%%code 2%%

iOS e Android têm esse gesto. Desktop e navegador não têm e nunca chamam `load`.

## Seções

Uma lista aceita linhas de vários tipos, cada uma com a sua altura. Coloque os cabeçalhos das seções nos mesmos dados das linhas e renderize cada tipo do seu jeito.

%%code 3%%

As chaves são únicas na lista inteira, incluindo os cabeçalhos. `.into_node()` faz com que os dois tipos de linha tenham o mesmo tipo em Rust. Um cabeçalho rola junto com as linhas: ele não fica preso no topo da lista.

Para quem escreve adaptadores de lista, `Change::Append.follow` agora carrega um `Follow`. Trate `Never`, `WhenAtEnd` e `Always` na mesma atualização que aplica as linhas. Em `WhenAtEnd`, use a posição do viewport de antes da inserção.

As inserções mantêm a ordem do iterador. Se a chave de referência não existir ou uma chave recebida for duplicada, a operação inteira falha. Mover um registro para onde ele já está não envia nenhuma atualização nativa. Inserir em uma das pontas usa a operação de página correspondente.

Por padrão, o primeiro registro visível e a posição dentro dele continuam à vista. Se esse registro for movido, a lista o acompanha. Se for removido, o seguinte aparece no topo, respeitando os extremos da lista. Use `.preserve_scroll_position(false)` para manter fixa a posição de rolagem. Acrescentar itens só acompanha o fim quando isso está ativado e o viewport já estava lá. Guarde no modelo as edições duradouras, porque a reciclagem nativa pode descartar o estado local de uma célula. Veja os [cenários de edição](../../scripts/layout/README.md#edit-rows-in-place).

| Alvo | Adaptador | Rode o exemplo ou a verificação |
| --- | --- | --- |
| macOS | NSCollectionView dentro de NSScrollView | `cargo run --locked -p counter-native --example appkit_history` |
| iOS e iPadOS | UICollectionView | Abra o app Xcode incluído com `-history`. A sonda de simulador `uikit_input` também exercita o histórico. |
| Android | RecyclerView do AndroidX com LinearLayoutManager | Inicie CounterActivity com `--es screen history` ou rode `python3 examples/counter/hosts/android/check.py emulator-5554 --history` com um APK de debug. |
| Windows | ItemsRepeater do WinUI em um ScrollViewer | Rode o exemplo WinUI com `--history --check` em um desktop interativo. |
| Web | Contêiner de rolagem do navegador com uma janela de DOM reciclada | Abra [a tela de histórico](http://127.0.0.1:4173/#history). Os testes de navegador exercitam a composição e o descarte repetido. |

Nos builds da Apple, o Cargo compila o adaptador de coleção em Swift. O exemplo Android inclui o adaptador Kotlin do kit e o RecyclerView nas duas variantes. O Windows instala a factory de repeater em C# no dispatcher antes de montar a tela criada em Rust. Essas listas usam o caminho de view nativa. Os hosts alternativos de comandos empacotados não transportam closures de linha em Rust.

Rode `cargo test --locked -p rnkit-list` para os contratos comuns e `cargo run --locked --release -p rnkit-list --example measure` para as operações de dados em Rust. No macOS, `RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` compara gravações síncronas de texto pelo handle com chamadas diretas ao AppKit. Os dois tempos excluem o desenho adiado. A ação Grow simula uma mudança de altura que chega com atraso. Veja [Imagens da rede](images.md#network-images) para as verificações de download e decodificação. O tempo dos quadros em um dispositivo precisa ser medido à parte.

## Linhas interativas

O [exemplo de cards](../../examples/counter/src/lib.rs) cria um componente reutilizável com dois textos e um botão. Uma linha também pode retornar uma pilha diretamente.

%%code 4%%

- A plataforma controla o posicionamento, a rolagem e a reciclagem. O host monta uma árvore de componentes independente para cada célula pedida. Uma plataforma pode manter no cache células fora do viewport.
- O `state` local e o `updater()` expiram quando a linha é desligada. Guarde na tela as seleções duradouras, com a chave estável do item. Uma entrada de `model_by` fica na raiz durante toda a vida dela, então pense bem antes de usá-la em feeds grandes. Use `scoped_model_by` para valores compartilhados que podem sumir com o último consumidor.
- Use propriedades reativas para mudanças frequentes de campos. Elas atualizam os controles existentes. `handle.replace(key, value)` reconstrói o conteúdo do item, se ele estiver montado. Inserir registros também pode levar o sistema a pedir de novo as linhas visíveis. A altura da linha é explícita. Chame `set_height` quando o tamanho medido do conteúdo mudar.
- Para rodar o exemplo, use `RNKIT_CARDS=1 cargo run --locked -p counter-native --example appkit_history`, o argumento `-cards` no iOS, `--es screen cards` no Android, `--cards --check` no WinUI ou [o exemplo da web](http://127.0.0.1:4173/#cards). A sonda de debug do Android aceita `--cards`.
- Rode `cargo test --locked -p rust-native-kit --test rows` para verificar tempo de vida, estado e descarte. No macOS, `RNKIT_CARDS=1 RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history` mede uma gravação direta de texto, uma atualização de estado e a troca de uma linha inteira. São custos síncronos da thread de interface. Layout e exibição rodam entre os lotes.

## Uma conversa com imagens, paginação e navegação

[Inbox](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) usa uma única tela em Rust para a conversa principal, uma aba de arquivo e detalhes tipados de mensagem. Ela começa com 100.000 linhas e um rascunho. Uma requisição com atraso acrescenta 100 mensagens no início e troca a origem da primeira miniatura. O editor deve manter o objeto nativo, o cursor e o texto em composição. Voltar dos detalhes ou trocar de aba deve manter o mesmo rascunho e a posição visível. Enviar acrescenta uma mensagem e leva ao fim da lista.

Rode `python3 examples/counter/photos.py` na máquina que hospeda o app para ter as imagens locais de teste. O exemplo guarda as mensagens na memória e não usa nenhum serviço externo de chat.

| Plataforma | Como rodar o exemplo ou a verificação |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_inbox` ou `sh examples/counter/hosts/macos/bundle.sh run --inbox` |
| iOS e iPadOS | Use o argumento de abertura `-inbox`. Rode `testInbox` para ações reais de interface. A sonda de simulador `uikit_input`, à parte, exercita diretamente o intervalo em composição. |
| Android | Use o APK de debug, `adb -s emulator-5554 reverse tcp:18637 tcp:18637` e depois `python3 examples/counter/hosts/android/check.py emulator-5554 --inbox`. |
| Windows | Rode `Counter.exe --inbox --rust --check` em uma sessão de desktop com login feito. |
| Web | Abra `/#inbox` no servidor do exemplo. O teste no Chromium usa as próprias respostas de imagem e libera a foto antiga depois que a nova aparece. |

Use a [conversa de teste independente](../../scripts/inbox/README.md) para um host gerado, o cenário multiplataforma e o APK Android otimizado.

A verificação do Android usa duas activities. A comum aceita a entrada do sistema. A sonda de debug controla uma conexão de editor de verdade com uma única origem de entrada de teste, para que o teclado do sistema não confirme o mesmo intervalo em paralelo. A verificação do Windows cobre foco e seleção, mas não simula um IME do Windows.
