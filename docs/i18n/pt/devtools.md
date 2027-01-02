<!-- english: 854105088990 -->
# DevTools

Inspecione o app em execução, encontre o código de cada view e passe as mudanças a um assistente de IA.

Aperte `d` no terminal do `rnkit dev`. Em outro terminal, rode `rnkit devtools` no mesmo app. O DevTools abre em um navegador e acompanha o app em todas as plataformas, inclusive em um celular de verdade.

## Escolher uma view

Passe o ponteiro sobre a imagem do app e clique. Uma moldura mostra o tamanho da view e a distância até o que está em volta. O padding aparece em verde, e os espaços, em roxo. Clique duas vezes para ampliar e aperte `0` para ver de novo a tela inteira.

O lado direito mostra:

- **Size and padding**, como uma caixa.
- **Look**: cores, cantos, borda, fonte. Clique em uma cor para copiá-la como Rust.
- **State it follows**. Aponte para um nome para ver todas as views que acompanham o mesmo estado.
- **Code**: a linha que criou a view.
- **Press** executa a ação de um botão no app.

O lado esquerdo lista o que está na tela. Linhas e colunas que só contêm uma view ficam escondidas até você ligar **Show layout wrappers**.

## Rede

Abra **Network** para acompanhar os [clientes do RNKit](./guide/networking.md). Cada linha representa uma tentativa HTTP concluída, um evento de socket, uma mensagem gRPC ou uma chamada concluída. As linhas de um mesmo stream têm o mesmo ID de chamada. Você pode filtrar por protocolo, mostrar só os problemas ou pausar a lista para comparar requisições. Ao retomar, aparecem os eventos que chegaram nesse meio-tempo e ainda estão no buffer. **Clear view** limpa as linhas deste painel e não mexe no aplicativo nem nos outros inspetores.

O host registra no máximo 256 eventos. As contagens descrevem os bytes de conteúdo observados pelo cliente. Um timeout, um cancelamento ou um status de falha podem ter zero bytes. Acompanhe as tentativas uma a uma para diagnosticar leituras repetidas depois de uma navegação. O rótulo é um nome de operação constante. Não coloque dados pessoais nele. O gravador deixa de fora URLs, cabeçalhos, credenciais, corpos e detalhes de erro em texto livre. Ele não tem acesso a chamadas feitas fora desses clientes. Builds sem asserções de debug desativam o registro.

Os mesmos eventos estão disponíveis por
`rnkit inspect --target web network
--json` ou pela ferramenta MCP `rnkit_network`. A ferramenta retorna no máximo os 32 eventos mais recentes.

## Rever um toque

Aperte algo no app. O toque aparece em **Recent presses**. Clique nele para ver a tela antes e depois, com um destaque em cada view que mudou, e para saber quantas propriedades foram atualizadas e quantas views foram recriadas.

## Ver as camadas

Aperte `L` para separar a tela em camadas. Arraste para girar. Assim você vê o que está por cima do quê.

## Passar as mudanças para uma IA

Escolha uma view, escreva o que deve mudar e aperte Enter. Um número marca o lugar. Faça quantas notas quiser. **Copy for AI** copia todas elas, com o lugar no código, os valores atuais e o estado por trás de cada view.

Se o assistente está [conectado ao app](start/ai.md), basta dizer "veja minhas notas", e ele as lê sozinho.

## Teclas

| Tecla | O que faz |
| --- | --- |
| Setas | Percorrem a lista |
| `Esc` | Seleciona o que está em volta da view |
| `F` | Amplia a view |
| `0` | Mostra a tela inteira |
| `L`, `V` | Camadas, e de volta à tela |
| `N` | Escreve uma nota |
| `/` | Procura uma view |

## Ler os dados brutos

%%code 1%%

Para uma única instância, use os IDs de execução, janela e view da sessão atual.

%%code 2%%

Só uma gravação pode estar ativa por runtime. Os limites normais são 2.048 eventos e 15 segundos. Os máximos são 8.192 eventos e 60 segundos. Os eventos mais antigos são descartados primeiro. `dropped` conta todos os eventos descartados da gravação. Um `gap` não vazio conta os perdidos desde o cursor pedido. Uma gravação nova apaga a anterior.

### Rastrear uma tela durante a reconexão

Registre o contêiner de rolagem, o campo em foco e um botão próximo com `rnkit look`. Interrompa o servidor de teste com a tela aberta. Acompanhe em Network as tentativas de conexão. Religue o servidor e compare os mesmos controles na mesma execução. Um novo ID de contêiner pode explicar uma posição de rolagem perdida. Antes de substituir uma página inteira por causa de uma mudança de status, confira qual entrada de `switch_view` mudou.

Na VM de hot reload, o relógio de rastreamento da tela hoje informa zero. Use os números de sequência e as contagens de eventos para verificar criação e remoção. Encerre explicitamente um perfil em andamento com `rnkit inspect stop`. Meça a latência da tela em um build nativo. As durações de rede usam o relógio do host do cliente e são independentes desse rastreamento.

## Integração com editores

Inicie `rnkit inspect rpc --target web` no projeto e troque requisições [JSON-RPC 2.0](https://www.jsonrpc.org/specification) em UTF-8 pela E/S padrão. Use um objeto por linha, com um ID em string ou inteiro sem sinal e parâmetros nomeados. A ponte atende as requisições uma a uma, em ordem. Ela ignora notificações e não aceita lotes. Limite uma requisição de diagnóstico a 8 KiB e a resposta a 512 KiB.

%%code 3%%

Use em todas as chamadas seguintes o `result.run` retornado. A versão 3 do protocolo tem estes métodos.

| Método | Parâmetros obrigatórios | Parâmetros opcionais |
| --- | --- | --- |
| `session.open` | nenhum | nenhum |
| `window.list` | run | after, limit |
| `tree.snapshot` | run, window | after, limit, revision |
| `view.inspect` | run, window, view | nenhum |
| `state.dependencies` | run, window, view | nenhum |
| `profile.start` | run | duration_ms, capacity |
| `profile.stop` | run | nenhum |
| `trace.since` | run | after, limit |
| `network.since` | run | after, limit |
| `screen.read` | run, window | after, limit, revision |
| `screen.image` | run, window | nenhum |
| `input.press` | run, window, view | nenhum |
| `input.edit` | run, window, view, text | nenhum |
| `input.adjust` | run, window, view, value | nenhum |

Use um tamanho de página de 1 a 128. Passe um `next` não nulo como `after` da página seguinte. Em uma árvore, passe também a revisão da primeira resposta. Em caso de `STALE_SNAPSHOT`, descarte as páginas parciais. Em caso de `STALE_VIEW` ou `STALE_WINDOW`, atualize a janela ou instância em questão. Em caso de `STALE_RUN`, comece de novo com `session.open`. Um relatório de dependências inclui os totais e até 128 bindings e 512 arestas. Confira os totais antes de concluir que todas as leituras foram listadas. `screen.image` pode responder `IMAGE_PENDING` enquanto a plataforma ainda desenha. Peça de novo um instante depois. O Windows responde `IMAGE_UNSUPPORTED`. Veja os [tipos do protocolo](../crates/rnkit-inspect-protocol/src/lib.rs) e o [teste de cliente](../tools/rnkit/check-stdio.cjs).

Em `network.since`, leia `result.page.events`. Use `result.page.next` como `after` enquanto houver mais páginas e depois `result.page.cursor` na próxima consulta. `dropped` conta os eventos descartados do buffer limitado. Em uma execução nova, recomece do zero. O buffer de rede é independente do profiler e não precisa de `profile.start`.

## Acesso local

O DevTools e a prévia da web só escutam neste computador. O [transporte do iPhone pareado](sdk.md#choose-a-development-device) usa o túnel privado de desenvolvedor. O endereço contém a chave de uma sessão, então não o compartilhe nem abra a porta por um túnel público.

O DevTools, o `rnkit look` e as ferramentas de IA mostram o que o app mostra: textos, imagens e o que você digitou em um campo. Use dados de teste ao compartilhar a tela ou deixar um assistente ler o app. `rnkit build` e `rnkit run` deixam tudo isso de fora.

## Reproduzir a medição do runtime

No checkout do framework, use o mesmo otimizador e as mesmas asserções nas duas comparações instrumentadas.

%%code 4%%

O [benchmark](../crates/rust-native-kit/examples/inspection_cost.rs) usa um renderizador que descarta tudo, duas gravações de estado por toque, um único texto e a mesma árvore montada. Ele informa a mediana e o p95 em lotes de 1.000 toques, com o gravador ocioso, rodando e parado. Esses números não incluem transporte, layout da interface nem desenho.

## Entender um rebuild nativo

Um import privado e nomeado, como `use rust_native::fit_box;`, pode ficar em uma atualização de tela quando só builders de telas e componentes o usam. Auxiliares compartilhados, reexportações, imports com curinga, uma possível resolução de traits e módulos com dependências filhas não resolvidas entram, por cautela, na chave nativa. A CLI junta os salvamentos próximos antes de recompilar e, quando consegue, informa a declaração e a linha que mudaram. Atualizações de tela mantêm o mesmo processo. Uma abertura nativa cria outro. Se faltar a confirmação do guest local, traga o app para a frente e aperte `r` para enviar um guest completo ou `R` para reiniciar.
