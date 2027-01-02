<!-- english: 1396217d5fab -->
# Atualizações over-the-air

Corrija um app já publicado sem um novo build de loja. O app baixa a atualização em segundo plano e passa a usá-la na próxima abertura.

As atualizações vêm desligadas, e você as ativa se quiser. Elas são experimentais. Antes de publicar, teste em cada plataforma uma atualização que dá certo e uma que falha.

Guarde o `Cargo.lock` do build de loja junto com o código dele. As versões originais até a 0.1.3 usavam o formato de tela 4. As 0.1.4 e 0.1.5 saíram com o formato 5. As 0.1.6 e 0.1.7 saíram com o formato 6, para drawers, sheets configurados e fontes de editor. As 0.2 e 0.3 usam o formato 7, para limites nativos, curvas de animação, teclado sobreposto e alças flutuantes de sheet. Distribua um [novo build de loja](./start/upgrade#store-builds-and-ota) antes de enviar atualizações no formato 7. Um host de formato 6 as recusa. Para um build mais antigo, restaure o lockfile dele antes de empacotar uma correção. Resolver as dependências de novo pode escolher uma ponte mais nova, mesmo que o app indique um kit antigo. Confira o formato real no registro do build de loja.

## O que uma atualização pode mudar

| Em uma atualização | Em um novo build de loja |
| --- | --- |
| Telas, textos, cores e layout | Imagens e outros arquivos empacotados |
| Handlers e o resto do seu código Rust | Permissões, entitlements e o projeto nativo |
| Navegação entre telas | Código e pacotes nativos, e uma nova versão do kit |

Uma função marcada com [`#[api]`](/guide/api-functions) pertence ao build de loja. Uma atualização pode chamar as funções que já estão no app. Se ela precisar de uma que não existe ou que mudou, o app a recusa.

Uma atualização também pode mudar o layout, as entradas e os handlers de eventos de uma [view de plataforma registrada](/native/#hot-reload-for-a-platform-view). `rnkit ota pack` lista as factories `#[native_view]` necessárias e as versões delas, e pode [compará-las com um build de loja](#check-a-store-build). Antes de mostrar a primeira tela, o app verifica todas as factories importadas, inclusive as usadas em telas posteriores. Acrescentar ou mudar uma factory nativa exige um novo build de loja.

As atualizações funcionam no iOS, no Android, no macOS e no Windows. Um site não precisa delas: basta publicá-lo de novo.

O app da loja roda como código de máquina. Um app atualizado roda as telas novas em um interpretador, que é mais lento em cálculos pesados. Inclua a mesma correção no próximo build de loja.

Siga as regras de cada loja. A Apple e o Google limitam o que um app pode mudar depois da revisão.

## Como funciona

1. Você gera e assina a atualização na sua máquina com `rnkit ota pack`.
2. Você coloca os arquivos no seu próprio servidor HTTPS. O RNKit não oferece nenhum serviço de hospedagem.
3. Quando o app abre, ele procura no servidor uma versão mais nova, verifica a assinatura e guarda o arquivo.
4. Na próxima abertura, ele já usa a atualização, que fica em teste até completar dez segundos rodando. Se o app falhar nesse tempo, ele volta à última atualização que funcionou ou à versão da loja.

Depois do período de teste, a atualização é definitiva. Fechar o app cedo não a desfaz.

Com uma porcentagem de distribuição, você pode enviar a atualização primeiro a uma parte dos usuários.

## Ativar atualizações em uma versão nativa

Acrescente estas tabelas ao Cargo.toml do app. Use a identidade do seu app e, para a raiz offline, os 64 caracteres hexadecimais mostrados por `rnkit ota public`. Inclua só os alvos ativados para este app. Cada URL indica um diretório no seu próprio servidor HTTPS. Ele precisa servir `latest.json` e `patches/` diretamente, sem redirecionamentos, credenciais nem query string.

%%code 1%%

Rode `rnkit doctor --target ios` para verificar a configuração e `rnkit build ios` para gerar essa versão. O build só ativa o interpretador e o cliente de atualização nos alvos de release configurados. Se precisar, o Android recebe a permissão INTERNET na camada gerada do manifesto. As sessões de desenvolvimento usam o transporte local da VM. Publicações na web usam os assets normais do site. Sem as tabelas de OTA, as verificações automáticas ficam desligadas.

O host nativo abre offline o seu armazenamento privado. Depois de montar a raiz, agenda um callback de interface para 32 ms mais tarde. Isso é uma aproximação da primeira apresentação e não comprova que um quadro físico foi exibido. Um patch novo precisa rodar sem falhas por dez segundos depois desse callback. Com isso ele é confirmado, e um patch confirmado não volta a ficar em teste. Se o app fecha antes da confirmação, não dá para distinguir uma falha de um fechamento normal e rápido, então a próxima abertura tenta o patch mais uma vez. Uma segunda saída antes da confirmação o rejeita. Uma falha de entrada na VM monta na hora a raiz empacotada e descarta a versão que falhou, mesmo depois da confirmação. A próxima abertura pode usar o patch confirmado anterior. Voltar atrás não desfaz mudanças no banco de dados do aplicativo.

Depois da abertura nativa ou de uma confirmação bem-sucedida, um worker consulta o feed uma vez. Cada instalação guarda um número aleatório de 0 a 99. Uma porcentagem de 20 inclui os valores de 0 a 19. Com zero, novos downloads ficam pausados. Versões já preparadas ou ativas continuam no lugar. Publique o artefato assinado antes do índice dele. Para substituir uma versão ruim, distribua um código de versão maior. Mantenha as seeds de assinatura fora do app e do feed.

## Conferir um build de loja

Um build nativo de release com OTA ativado, feito com `rnkit build`, grava um registro local das funções e views de plataforma registradas no app. Para um build de dispositivo iOS com código de versão 100, o arquivo é `target/rnkit/ota/hosts/ios/100.json`. Um build para o simulador de iOS não mexe nesse arquivo. No Android, o registro contém só o que está presente em todas as ABIs configuradas.

**Arquive o JSON junto com o binário que você envia à loja.** Limpar o projeto remove a cópia local. Compilar de novo o mesmo alvo e código de versão pode substituí-la. O arquivo contém a chave raiz pública e as chaves completas dos registros. Guarde-o em um armazenamento de builds confiável, fora do feed.

`rnkit ota pack` procura automaticamente o registro que corresponde ao alvo e ao `code_version` empacotado no Cargo.toml. Ele verifica a atualização compilada antes de ler a seed de assinatura ou criar o diretório da versão. `rnkit ota verify` autentica o patch fornecido e compara os imports dele com o mesmo registro. As verificações cobrem o ID do app, a raiz pública, a plataforma, a API do host, o código de versão, as versões da ponte e do bytecode e todas as chaves `#[api]` e `#[native_view]` importadas. Isso inclui o código Rust compartilhado coberto pela [chave do pacote](/guide/api-functions#updates-over-the-air). O registro pode conter outras funções, que a atualização nunca chama.

Para conferir na CI versões arquivadas, passe `--store-build` aos dois comandos. Caminhos explícitos substituem a busca automática. Repita a opção para cada build que deve aceitar a atualização. Com os arquivos de assinatura do [exemplo local](#make-a-local-release-candidate), rode

%%code 2%%

Um arquivo explícito que não existe, um registro ilegível ou um build incompatível fazem o comando falhar. Se não houver registro automático nem caminho explícito, a CLI avisa e continua com as verificações normais de assinatura. Isso atende SDKs mais antigos e hosts personalizados. Só a assinatura correta não confirma quais funções nativas um app instalado tem. O app ainda verifica a atualização no dispositivo.

## Criar uma versão candidata local

Guarde duas seeds Ed25519 separadas fora da árvore do aplicativo. Cada arquivo contém exatamente 32 bytes aleatórios. No Unix, dê acesso só ao dono. Mantenha offline a seed raiz. Entre o ambiente da autoridade e o de publicação, troque só as chaves públicas e o certificado. Os comandos abaixo mostram o fluxo completo de um teste local. Defina `ROOT_FILE` e `SIGNER_FILE` com os caminhos das respectivas seeds. Use um diretório de saída novo.

%%code 3%%

Mantenha a chave pública raiz fixada no binário nativo. Para trocar de chave, aumente a época do assinante. Use códigos de versão crescentes em versões nativas e patches. O número da API do host representa os recursos nativos de que o guest precisa. Mudar o código nativo, os entitlements, os assets ou a API do host exige um novo build nativo.

Com os metadados configurados, `pack` e `verify` leem do Cargo.toml o ID do app, a API do host e a raiz pública. Valores em conflito são recusados. A verificação usa por padrão a versão empacotada. Para verificar outra instalação, informe a versão dela com `--installed`.

## Ciclo de vida em um host personalizado

Os hosts gerados cuidam destes passos automaticamente. Em um host personalizado, reproduza o mesmo comportamento assim.


1. Acrescente `rnkit-ota` com a feature `host` ao crate do host nativo. Inclua `https` para ter o cliente bloqueante opcional. Mantenha as ferramentas de assinatura fora do host.
2. Construa `Host` com o ID do app, o alvo, a API do host, o código de versão empacotado e a chave pública raiz de 32 bytes fixada. Chame `Store::open` com um diretório persistente, privado e exclusivo para cada aplicativo e alvo. O armazenamento cuida dos próprios arquivos, inclusive da remoção de patches numerados obsoletos.
3. Na thread de interface, chame `Store::activate()` uma vez antes de montar a primeira raiz. Guarde o `Launch` retornado enquanto a raiz existir. Monte o app empacotado como de costume. Se o armazenamento não puder ser aberto, continue com a raiz empacotada. Um patch que não consegue iniciar pode voltar a uma imagem confirmada antes ou ao app empacotado.
4. Chame `Launch::first_frame_presented()` depois do primeiro quadro visível. Na mesma thread de interface, chame `Launch::confirm()` depois de dez segundos sem falhas. Só um patch novo precisa disso: `Launch::on_trial()` informa, e `confirm()` não faz nada em um patch confirmado em uma abertura anterior. Se o processo sair antes da confirmação, a próxima abertura tenta o patch mais uma vez. Na segunda saída assim, ele é rejeitado.
5. Se um evento embutido falhar, use `Launch::reject_failed()` para registrar a falha, mesmo que a atualização já estivesse confirmada. Aplique os comandos do renderizador alternativo antes de aceitar mais entradas.
6. Depois da abertura, rode `store.check_https(base_url, bucket)` em um worker, ou use `check_with` para fornecer um downloader. Use um número de instalação estável, de 0 a 99. O cliente verifica o índice assinado, a distribuição, o alvo, a versão e o formato antes de baixar um artefato de tamanho limitado. A cada abertura, o armazenamento verifica de novo a assinatura e o digest da imagem. A validade se aplica aos novos downloads, então uma instalação existente pode iniciar offline.

Use só código de aplicativo confiável. O caminho de atualização compartilha com a VM a ABI do guest e as limitações dela. Uma versão precisa ser testada no alvo nativo real. Por padrão, não há serviço de distribuição nem porcentagem configurados.

Para exercitar uma candidata no renderizador de testes do SDK, use um exemplo de iOS com código de versão 101, API de host 1 e distribuição ativada. Rode no checkout do SDK, com o caminho absoluto do diretório da candidata e a chave pública dela.

%%code 4%%


Com o OpenSSL no PATH, rode os testes locais de HTTPS com um certificado temporário. Os testes não mexem nos certificados confiáveis do sistema. No renderizador de testes, eles exercitam um período completo de dez segundos, um download truncado, uma falha de evento e uma reabertura offline da última tela confirmada.

%%code 5%%
