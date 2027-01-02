<!-- english: 8094855fa242 -->
# Rede

Ative os clientes que o seu app usa. Coloque as requisições em `src/api.rs`, compartilhe os dados em um `#[model]` e leia o resultado em uma tela. Nos hosts de debug, HTTP, WebSocket e gRPC mostram a atividade deles no [DevTools](../devtools.md).

| Necessidade | Feature do Cargo | Pacote | Primeira chamada |
| --- | --- | --- | --- |
| JSON, dados binários, upload ou download | `http` | [rnkit-http](https://crates.io/crates/rnkit-http) | `ApiClient::new` |
| Reaproveitar uma leitura entre telas ou carregar páginas | `query` | [rnkit-query](https://crates.io/crates/rnkit-query) | `QueryCache::new` ou `pager` |
| Frames de texto, binários ou JSON em um socket bidirecional | `websocket` | [rnkit-websocket](https://crates.io/crates/rnkit-websocket) | `Socket::new` |
| Um serviço protobuf existente | `grpc` | [rnkit-grpc](https://crates.io/crates/rnkit-grpc) | `GrpcClient::new` |
| Ler diagnósticos em Rust, com quantidade limitada | `network` | [rnkit-network](https://crates.io/crates/rnkit-network) | `rust_native::network_events` |

Uma tela isolada pode usar [resource](./state.md) sem cache. Uma biblioteca central pode depender diretamente de um dos crates. Nesse caso, os imports são `rnkit_http::ApiClient` ou `rnkit_grpc::GrpcClient`. Em um app RNKit, os nomes dos clientes vêm de `rust_native::prelude::*`.

## Ativar as features

Mantenha a versão e as features que vieram do `rnkit init`. Para os dois primeiros exemplos, edite a entrada que já existe na raiz do workspace. Conserve no app `rust-native-kit.workspace = true`.

%%code 1%%

Rode `cargo check` uma vez para atualizar o lockfile.
Use `rnkit check --target macos
--locked --json` ou outro alvo ativado. Acrescentar uma dependência, mudar features ou mudar uma função nativa exige um novo build do host. Em um app já distribuído, inclua essas mudanças em um binário novo antes de enviar telas que dependam delas em uma [atualização OTA](../ota.md). Substituir uma tela pode descartar consultas temporárias. Mantenha no host os dados duradouros.

### Host e tela

- Coloque no host os clientes, as credenciais, os clientes gerados e os handles de serviços nativos. Use `#[api]` em funções livres. Retorne dados owned e erros pequenos e serializáveis. O [guia de API](./api-functions.md) trata do serde e dos callbacks.
- Proteja com `#[cfg(not(rnkit_vm_guest))]` os imports, statics e auxiliares exclusivos do host. A macro cuida do corpo da função marcada. Os tipos dos argumentos e do retorno precisam existir dos dois lados. Builds de navegador também compilam para WebAssembly.
- Chame métodos async nativos dentro de `task`, `resource`, `query`, uma ação ou um serviço. Ali o host do RNKit entra em um runtime Tokio. Um cliente Rust independente precisa de um runtime Tokio com E/S e tempo ativados. Clientes de navegador rodam no loop de eventos do navegador.
- Use HTTPS e WSS em produção. Em um simulador ou no emulador padrão do Android, `rust_native::dev::local_server(8080)` e `rust_native::dev::local_socket(8080)` encontram o computador de desenvolvimento. Em um dispositivo físico, use um endpoint que ele alcance. Confira o [acesso do Android à internet](./permissions.md), a política de transporte local e as [regras de CORS](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS) do navegador.

## HTTP

Em `src/api.rs`, defina um cliente por origem. O exemplo espera uma string JSON, como `"North"`. Troque a origem e a rota pelas do seu serviço.

%%code 2%%

`ApiClient::from_url` aceita uma string em tempo de execução. Caminhos relativos, mesmo com uma barra no início, ficam dentro do caminho base. Use `.query("q", term)` para codificar um parâmetro. O cliente recusa caminhos absolutos para outras origens, credenciais em URLs, fragmentos e caminhos que saem do prefixo. Mantenha os identificadores fornecidos pelo servidor separados dos caminhos brutos.

| Chamada | Comportamento |
| --- | --- |
| `get`, `head`, `post`, `put`, `patch`, `delete` | Iniciam um construtor de requisição próprio, que toma o cliente emprestado |
| `header`, `bearer`, `auth` | Definem um cabeçalho explícito, um token bearer ou uma sessão renovável |
| `body(value)` | Serializa um corpo JSON. Uma string vira uma string JSON entre aspas |
| `upload(bytes)` | Envia exatamente esses bytes. Defina o tipo de conteúdo que o endpoint exige |
| `json::<T>().await` | Exige sucesso, desserializa o JSON e informa `ApiError::Decode` se os dados forem inválidos |
| `bytes().await` | Retorna um `Vec<u8>` |
| `send().await` | Aceita sucesso, inclusive uma resposta 204 vazia, e descarta o corpo recebido |
| `response().await` | Lê no host o status de sucesso, os cabeçalhos e os bytes. Converta-os em um DTO antes de retornar |

Os padrões são 30 segundos por tentativa, 10 segundos para uma conexão nativa, 16 MiB por resposta e nenhuma nova tentativa. `retry(n)` permite até cinco tentativas extras em GET e HEAD após um erro de transporte, um timeout ou HTTP 502–504. Um timeout pode deixar uma gravação concluída no servidor. Confirme com o servidor antes de enviá-la de novo. Requisições nativas não seguem redirecionamentos. As do navegador seguem o [comportamento do Fetch](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API) da plataforma. É o navegador que controla o tempo de conexão e o acesso aos cabeçalhos da resposta.

Decida o que o app faz com cada `ApiError::Status(code)`. Trate separadamente timeouts, falta de conexão, decodificação e `ResponseTooLarge`. O enum é non-exhaustive. Mostre na tela um texto localizado. Mesmo que a transferência dê certo, a decodificação ainda pode falhar.

### Renovação de sessão

Crie um `BearerSession::new(&token, refresh)` por conta conectada. `refresh` é uma factory async que retorna `Result<String, ApiError>`. Na renovação, use um cliente independente ou uma requisição sem essa sessão. Chame `BOOKS.get("me").auth(&session).json::<Profile>().await` no host. Um 401 em GET ou HEAD permite uma renovação e uma repetição. Leituras simultâneas com o mesmo token compartilham uma renovação bem-sucedida. Gravações nunca são repetidas automaticamente. No logout, chame `session.clear()` e descarte os dados da conta. Uma renovação que chega tarde não revive uma sessão limpa. Mantenha os tokens fora do estado das telas, das URLs, dos rótulos de diagnóstico e dos logs.

### Transferências

Para uma URL assinada de um armazenamento confiável, crie um `ApiClient::signed_urls()` separado. Esse cliente aceita URLs HTTP(S) absolutas e recusa `bearer` e `auth`. Forneça só os cabeçalhos que o assinante exige.

%%code 3%%

Este exemplo, para arquivos pequenos, passa os bytes pela fronteira da tela. Com uma URL assinada privada ou uma transferência grande, passe um ID de arquivo e obtenha a URL e os bytes no host. Os clientes guardam o corpo na memória. O progresso traz a direção, os bytes, o total, se conhecido, e o número da tentativa. Esteja pronto para um total desconhecido e zere o indicador na tentativa seguinte. No navegador, o progresso de upload mostra a entrega ao buffer. Espere a resposta para confirmar o sucesso.

## Consultas

O modelo abaixo usa as duas funções HTTP acima. Acrescente `mod api;` e importe o modelo onde for preciso. Mantenha pequena a chave reativa da tela.

%%code 4%%

Uma tela lê `let title = model::<Library>().title(selected_id);` e se liga a `title.with(...)` ou `title.get()`. Trate `AsyncState::Idle`, `Pending`, `Ready(value)` e `Failed(error)`. Coloque `switch_view` em volta da parte que muda. Manter montados o contêiner de rolagem e os controles de entrada preserva a posição e o foco quando o estado da conexão muda.

- O handle padrão do modelo guarda 64 entradas por 30 segundos. Para um cache próprio, use `QueryCache::new(ttl)` ou `QueryCache::bounded(ttl, capacity)` em um dono compartilhado. Snapshots do tamanho de uma página podem usar `Rc` dentro da interface.
- Inclua na chave **todas** as dimensões de uma leitura. Um livro privado pode precisar de conta, espaço, livro, filtros, data e idioma. Para cada tipo de chave, use um único carregador. Um único ID numérico só basta no exemplo público.
- Chaves iguais compartilham uma busca pendente. Cada tela é dona do estado do seu resultado. Quando ninguém mais espera por uma busca, ela é descartada. Falhas nunca vão para o cache. `fetch(key, loader)` é a forma de uso único. `peek(&key)` lê um valor ainda válido sem criar assinatura.
- O vencimento afeta as leituras seguintes. `refresh_on_focus` procura dados vencidos quando o app passa de inativo a ativo. Ele não agenda nenhum timer periódico. `query.reload()` e `cache.invalidate(&key)` buscam de novo para os leitores montados. `set(key, value)` publica um valor confirmado. No logout, limpe o cache e, ao mesmo tempo, troque a conta ativa ou desmonte as telas dela.
- `optimistic` mostra na hora o valor substituto. Uma falha ou um cancelamento restaura o último valor confirmado, se nenhuma operação mais nova o substituiu. Coloque em uma `task_queue` as gravações que dependem umas das outras. Descartar uma requisição não desfaz uma mudança que o servidor já aceitou.

### Paginação por cursor

Retorne `Result<QueryPage<Item, Cursor>, E>` a partir de um carregador que recebe `Option<Cursor>`. Crie `let pages = pager(api::load_page);` e chame `pages.load_more()` na primeira aparição e no fim da lista. Leia `pages.rows()`, `pages.status()` e `pages.has_more()`. Uma chamada pendente bloqueia duplicatas. Uma página que falha mantém os itens anteriores e o cursor para tentar de novo. No fim, retorne `next: None`. Um cursor repetido interrompe as próximas cargas. Ao mudar um filtro ou a conta, chame `pages.reset()` e carregue de novo a primeira página.

## WebSocket

Ative `websocket`. A assinatura nativa abaixo aceita uma string JSON por frame. A tela fornece um callback que pertence à tela ou ao componente da assinatura.

%%code 5%%

Inicie-a uma vez no dono, por exemplo com `task(api::watch_titles(callback(move |event| latest.set(Some(event)))));`. `Callback::forward` é um auxiliar nativo. Ele descarta o stream quando o dono sai ou o guest é substituído. No navegador, leia o stream em uma tarefa async da tela com `futures_util::StreamExt` e fixe-o com pin antes de chamar `next().await`. Use `socket.frames()` para texto simples ou dados binários. O socket fica aberto enquanto o stream existir.

- `connect().await` espera o primeiro handshake e retorna o erro inicial. `start()` retorna um handle na hora. Clonar o handle compartilha a conexão. Iniciar duas vezes abre duas conexões.
- `states()` entrega o estado atual e as mudanças seguintes. Atualizações rápidas podem ser agrupadas. `state()` lê um snapshot. Use `set_active(false)` para pausar e `set_active(true)` para retomar. `close()` é definitivo.
- A reconexão é opcional. Uma falha passageira é informada aos assinantes antes da nova tentativa. Ao reconectar, refaça as assinaturas do aplicativo e sincronize de novo. Um fechamento normal, com o código 1000, é definitivo.
- `send(&message)` codifica JSON. `send_text` e `send_bytes` enviam frames. Uma gravação bem-sucedida indica que o transporte a aceitou. Quem define as confirmações de entrega é o servidor. Gravações sem conexão falham e nunca são repetidas depois de reconectar.
- Os padrões são um timeout de 10 segundos para handshake ou gravação, um limite de 1 MiB por mensagem e uma fila de capacidade 32. Configure `timeout`, `max_message_bytes` ou `capacity` antes de iniciar. Trate `QueueFull`, `Lagged(n)`, `Decode` e `TooLarge`. Sincronize de novo um consumidor que ficou para trás.

## gRPC

Ative `grpc` e mantenha no seu crate de protocolo o código tonic 0.14 gerado. O RNKit fornece o transporte. Definições de serviço, autenticação, metadados, compressão e retomada de streams continuam com o aplicativo. Por exemplo, com o serviço de health gerado de `tonic-health = "0.14"` nas dependências do host, uma requisição unária fica assim.

%%code 6%%

Em apps reais, use uma origem configurada. Reaproveite um mesmo `GrpcClient` nas chamadas repetidas. Os clones dele compartilham o canal nativo. Inicialize-o em um serviço quando várias janelas usarem o mesmo servidor. `GrpcEndpoint::new(origin)` oferece `connect_timeout(seconds)`, `keep_alive(interval_seconds, timeout_seconds)` e `keep_alive_while_idle(bool)` antes de `connect_lazy()`. A conexão só é estabelecida no primeiro uso. Uma origem precisa ser HTTP(S), sem caminho, query nem credenciais.

Nos hosts nativos, os clientes gerados usam HTTP/2. O auxiliar unário inclui um prazo gRPC. Escolha uma política de cancelamento separada para um stream longo. Converta as mensagens geradas em valores serializáveis do app antes de enviá-las a uma tela. Pare o leitor quando o dono sair. Um status que atravessa a fronteira da API vira `GrpcError::Status(code)`.

Na web, aponte o cliente para um [endpoint ou proxy gRPC-Web](https://github.com/grpc/grpc-web). Permita no CORS os cabeçalhos de requisição e de resposta necessários. Use chamadas unárias ou streaming do servidor compatível com esse endpoint. O keepalive nativo de HTTP/2 e o acesso direto a `channel()` só existem nos hosts nativos. Teste o modo de streaming real do servidor e o buffer do proxy.

## DevTools

Em um host de debug, os clientes registram tudo automaticamente. Inicie o `rnkit dev` e abra **Network** no [DevTools](../devtools.md). A feature extra `network` só é necessária para ler ou limpar registros diretamente pela fachada.

%%code 7%%

O gravador conserva no máximo 256 eventos recentes por processo. Ele registra a operação, o protocolo, o tempo decorrido, a contagem de bytes observada, o resultado e o status, quando disponível. Um `label` estático pode distinguir operações HTTP. Use nomes de operação curtos, sem informações da conta. O gRPC informa o nome do método. URLs, cabeçalhos, corpos de requisição e resposta, motivos de fechamento e erros de texto livre ficam de fora. Outros logs do seu aplicativo são à parte.

Para ferramentas próprias, chame `rust_native::network_events(after, limit)`, começando em zero. Avance as páginas com `next` e depois consulte a partir de `cursor`. `dropped` conta as entradas sobrescritas. `clear_network_events()` limpa o buffer do processo. Perfis de release com as asserções de debug desativadas não guardam registros. A VM de telas nunca registra por conta própria o tráfego do host. A ferramenta MCP `rnkit_network` retorna os 32 eventos mais recentes.

## Antes de publicar

Teste uma requisição que falha, o vencimento, o cancelamento ao navegar, leituras simultâneas, a reconexão e o logout durante uma renovação. Confira se a reconexão não recria views que não têm relação com ela. Teste os endpoints nativos e da web que você vai distribuir. Confirme que o perfil de release está com as asserções de debug desativadas. Mantenha a CLI, o app instalado e o lockfile na mesma [linha de versões](../start/upgrade.md).
