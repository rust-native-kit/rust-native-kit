<!-- english: 579bc3a85992 -->
# Executar e editar um app

Como escolher um dispositivo, editar com o app aberto e saber o que muda na hora quando você salva.

%%code 1%%

Todos os comandos funcionam em qualquer pasta dentro do app.

Com `dev --locked`, o [hot reload das telas](hot-reload.md) no processo nativo continua funcionando. As dependências de tela que faltam são baixadas nas versões travadas do app. Para trabalhar offline, rode `cargo fetch --locked` enquanto ainda tem conexão. Para um serviço HTTP local, `rust_native::dev::local_server(8080)` retorna `http://10.0.2.2:8080` no emulador padrão do Android e `http://127.0.0.1:8080` nos outros hosts. Já um celular de verdade precisa de um endereço que ele consiga acessar.

## Teclas durante o `rnkit dev`

Ao salvar um arquivo, o app recarrega. Para o resto, use estas teclas.

| Tecla | O que faz |
| --- | --- |
| `r` | Compila o código de novo e recarrega o app, mantendo o estado |
| `R` | Compila o app nativo de novo e o inicia com o estado zerado |
| `d` | Abre o [DevTools](../devtools.md) para este app |
| `h` | Mostra as teclas |
| `q` | Encerra a sessão |

Se o código novo der panic ao iniciar, o app fica com a última tela que funcionava. Corrija o código e salve de novo.

## Mensagens do app no terminal

`println!`, `eprintln!`, `dbg!` e as mensagens de panic aparecem no mesmo terminal em todas as plataformas, marcados com `app |`. Na web, aparecem também o `console.log` e os erros do navegador.

%%code 2%%

Em um iPhone de verdade, a saída depende da conexão ao vivo que o `rnkit dev` abre por USB ou Wi-Fi. Em um build de release, nada aparece ali.

## Escolha um dispositivo

`rnkit devices` lista os celulares, simuladores e emuladores prontos para uso. Emuladores sem janela vêm marcados. Cada dispositivo aceita uma sessão por vez: quando você abre uma nova, a anterior se encerra sozinha.

Em um terminal interativo, `rnkit dev ios` e `rnkit run ios` listam os iPhones e iPads pareados e os simuladores disponíveis. Digite um modelo, uma versão do sistema ou o começo de um ID para filtrar e aperte Enter para escolher. Um dispositivo de verdade precisa estar pareado com o Xcode, ter o Developer Mode ativado e um certificado Apple Development. `rnkit doctor ios` verifica as três coisas. Se nenhum perfil de assinatura cobrir o app, a CLI oferece criar um pelo Xcode, o que registra o app e o dispositivo na sua conta Apple. Se você tem várias equipes, defina `team` em [`[package.metadata.rnkit.ios]`](settings.md). A CLI assina uma cópia temporária. O serviço de dispositivos do iOS aceita USB e dispositivos sem fio pareados com o Xcode.

No Android, escolha um dispositivo adb autorizado, um emulador em execução ou um AVD instalado. Se o AVD estiver parado, a CLI o inicia. Dispositivos sem fio precisam já estar pareados e visíveis para o adb. Rode `rnkit devices ios` ou `rnkit devices android` para ver os IDs. Passe `--device ID` para executar sem perguntas. Uma sessão em andamento fica presa ao dispositivo escolhido. Os testes de interface usam simuladores ligados e dispositivos adb autorizados.

`rnkit test` roda os testes do Cargo no workspace do app. Se você indicar um alvo, ele compila também o host depois dos testes. Passe o nome de um [cenário de interface](../testing.md) para abrir o app compilado e verificar o comportamento dele. O cenário `open_details` de um app novo abre a tela de detalhes e volta, usando a acessibilidade do host ou o driver do navegador.

Para um [teste de regressão visual](../testing.md#compare-rendered-pixels), acrescente `app.element("note.title").expect_snapshot("title")` depois de uma asserção estável e escolha um perfil com `--snapshots`. A primeira execução salva imagens para revisão e avisa quais referências faltam. A seguinte compara os pixels com as imagens revisadas. O [exemplo de layout](../../scripts/layout/README.md) traz verificações de distância e comparações de recortes.

`rnkit dev` observa o código do app, os recursos, o manifesto, o lockfile e o host escolhido. Acrescente `--watch PATH` para uma dependência local. Para ver uma atualização sem recarga, avance duas páginas no leitor e edite só o título em `button("Next page")`, em `src/screens/reader.rs`. Para esta experiência, não mexa nas asserções do teste. O botão deve continuar sendo o mesmo, e o leitor deve permanecer na página 3.

- Dentro de `#[screen]` e `#[component]`, podem mudar na hora os textos literais escritos direto em `text`, `button` e `.label(...)`, as cores RGB, o raio, a elevação, o tamanho da fonte dos textos e o espaçamento e padding uniformes de linhas e colunas. Isso vale para construtores diretos e para as macros de contêiner embutidas. Quando o valor é uma closure ou uma constante, ele continua sob o controle do Rust.
- `Patched` envia mudanças tipadas de propriedade para o guest montado. `Updated` substitui o guest depois de recompilar uma ação, uma função auxiliar ou a estrutura da view. Os dois preservam o host em execução. Mudanças no host nativo, em dependências e em assets podem exigir um rebuild completo. Corrija o erro de compilação e salve de novo para continuar.
- Cada mudança de propriedade leva um ID de build, a posição no código, os valores originais, os novos valores tipados e uma sequência crescente. Uma aba nova do navegador recebe o guest atual e o snapshot mais recente dele. O tempo mostrado pela CLI nativa inclui a compilação e a confirmação do host. No navegador, a publicação termina antes de ele aplicar a mudança. Nenhum dos dois tempos mede quanto demora até um quadro chegar à tela.
- Para valores pequenos e não sensíveis, ative a preservação com `let page = rust_native::dev::state("reader.page", 1, || 1_u32);`. O app antigo lê o valor depois que o build novo dá certo. O app novo o restaura uma vez, se a chave, o tipo Rust e a versão coincidirem. Use uma chave estável e única para cada instância montada. Aumente a versão quando o significado mudar. O valor precisa sobreviver à ida e volta por `Display` e `FromStr`. Entradas duplicadas, ausentes, ilegíveis ou incompatíveis começam pelo inicializador. Uma chave pode ter 160 bytes, um valor 8 KiB e a transferência codificada completa 64 KiB. Nunca inclua credenciais nem dados pessoais. Os hosts nativos usam arquivos temporários ou caches do app. Cada aba da web usa o seu próprio armazenamento de sessão.
- Ao salvar, os arquivos Rust alterados são verificados de novo, junto com as edições que ainda estavam pendentes. O host nativo confirma um patch com o número de posições montadas que mudaram, incluindo as que voltaram ao valor anterior. Essa confirmação acontece antes de o compositor do sistema entrar em ação.
- Só o comando de desenvolvimento ativa a feature `live`. Os pontos de entrada de release não incluem o registro ao vivo. `rnkit run` e `rnkit build` usam o host normal, sem observador de arquivos. Os arquivos-fonte nativos continuam sendo do app.

Para testar localmente o leitor web gerado, instale a configuração do Playwright descrita no [workflow do navegador](../../.github/workflows/ci.yml) e rode `NODE_PATH="$PWD/target/browser-tests/node_modules" RNKIT_CHECK_BROWSER=1 sh tools/rnkit/check-build.sh web` na raiz do kit.

## Mudanças de estrutura

Instale o target `wasm32-unknown-unknown` do Rust. Rode `rnkit dev ios`, `rnkit dev android`, `rnkit dev macos`, `rnkit dev windows` ou `rnkit dev web`. Depois de `VM ready`, experimente editar um callback, acrescentar um botão ou reorganizar o layout. Se o app precisar de outro host, a CLI avisa que voltou ao build nativo. Use [o guia de dispositivos](../sdk.md#choose-a-development-device) para escolher um celular.

Trocas de guest compatíveis podem manter a aba selecionada, a rota de detalhe, os argumentos de tela aceitos e as posições de rolagem com identificação única. O foco nativo, objetos arbitrários, rotas com resultado tipado e views de rolagem ambíguas podem se perder. Teste na plataforma de destino se o estado é preservado como você espera.

A ponte cuida de conteúdo com estilo, botões com conteúdo, imagens empacotadas, métricas da janela, edição de texto, níveis, rolagem, navegação e parte das operações de lista. Veja [identidade do estado, requisitos de build e limites](../../vm/README.md#local-macos-preview).

## Inspecione o app

Aperte `d` para abrir o [DevTools](../devtools.md): clique em uma view na tela ao vivo para ver o tamanho, as cores, o estado e a linha de código dela.

No shell, `rnkit look` lista o que o app mostra, e `rnkit press "Save"` aperta um botão. Um [assistente de IA](ai.md) usa as mesmas ferramentas.
