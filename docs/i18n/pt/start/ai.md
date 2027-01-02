<!-- english: c718dc529e2c -->
# Usar um assistente de IA

Com o Claude Code, o Cursor ou outro assistente, a IA escreve o seu app, vê o resultado na tela e confere o próprio trabalho.

Todo app novo já vem preparado para isso. Se o app já existe, rode na pasta dele:

%%code 1%%

O comando acrescenta um guia e uma conexão. O que você já escreveu nesses arquivos é preservado.

| Arquivo | Para que serve |
| --- | --- |
| `AGENTS.md` | O guia: como escrever uma tela, os erros comuns e como conferir o trabalho |
| `CLAUDE.md` | Indica o guia ao Claude Code |
| `.mcp.json` | Conecta o Claude Code ao app em execução |
| `.cursor/mcp.json` | Conecta o Cursor ao app em execução |

## Experimente

1. Rode `rnkit dev web`, ou outra plataforma, e deixe aberto.
2. Inicie o assistente na pasta do app. Talvez ele pergunte se pode usar as ferramentas `rnkit`.
3. Peça algo que dê para ver: "Deixe verde o botão da tela inicial e me mostre a tela."

O assistente edita o código, o app recarrega e ele mesmo olha o resultado.

## Peça um recurso de rede

As instruções geradas no projeto descrevem os cinco [pacotes de rede](../guide/networking.md) opcionais. Um bom pedido deixa claro o contrato do servidor e o que deve ser verificado.

> Use o endpoint de títulos que já existe. Coloque a requisição em `src/api.rs` e o
> cache em um modelo compartilhado pelas duas telas de livros. Inclua a conta na
> chave. Mantenha o contêiner de rolagem montado durante a atualização. Verifique que
> duas leituras simultâneas enviam um só GET, que tentar de novo offline funciona e que o logout
> apaga os dados. Mostre o resultado de `rnkit_network` sem credenciais.

Antes de escrever código, consulte `rnkit api QueryCache::query --common --json`. O resultado traz a feature necessária, a assinatura, a posição no código-fonte, um exemplo e o link do guia. Confira quais alvos o app tem ativados. Uma chamada gRPC no navegador exige um endpoint gRPC-Web. Um stream em segundo plano precisa de um dono e de uma política de cancelamento. Evite inventar endpoints, respostas de sucesso e código de ligação com a plataforma.

## O que o assistente pode fazer

| Ferramenta | No shell | O que faz |
| --- | --- | --- |
| `rnkit_look` | `rnkit look --picture screen.jpg` | Mostra a tela: uma imagem e cada view com texto, posição, cores, estado e linha de código |
| `rnkit_press` | `rnkit press "Save"` | Aperta um botão e diz o que mudou |
| `rnkit_type` | `rnkit type "Email" "a@b.c"` | Escreve em um campo |
| `rnkit_set` | `rnkit set "Volume" 40` | Move um switch, um slider ou um picker |
| `rnkit_network` | `rnkit inspect --target web network --json` | Mostra metadados recentes de HTTP, WebSocket e gRPC do host de debug. Escolha o alvo em execução |
| `rnkit_logs` | `rnkit logs` | Lê prints, panics e o resultado da última recarga |
| `rnkit_notes` | `rnkit notes` | Lê as notas que você deixou no DevTools |
| `rnkit_api` | `rnkit api button --common` | Encontra a assinatura real de uma função |
| `rnkit_context` | `rnkit context` | Lista as plataformas e os arquivos-fonte do app |

Um assistente sem MCP pode usar os comandos do shell. No Windows ainda não há imagem, então o assistente lê a lista.

## Mostre onde é a mudança

Aperte `d` no terminal do `rnkit dev` para abrir o [DevTools](../devtools.md). Escolha uma view, escreva "menos espaço aqui" e diga ao assistente: "veja minhas notas". Ele recebe a view, a linha de código dela e os valores atuais.

## Outro assistente

Qualquer cliente MCP pode iniciar `rnkit mcp` na pasta do app. A comunicação é pela entrada e saída padrão.

%%code 2%%

Com vários apps rodando ao mesmo tempo, acrescente `"--target", "web"` aos argumentos. Para um chat sem ferramentas, cole o [llms.txt](https://rnkit.dev/llms.txt) ou o [llms-full.txt](https://rnkit.dev/llms-full.txt), que é mais longo.

## Privacidade

As ferramentas só funcionam enquanto o `rnkit dev` está rodando, e só no seu computador. O assistente vê os textos e as imagens do app, então use contas e dados de teste. Um build de release não tem nenhuma dessas ferramentas.
