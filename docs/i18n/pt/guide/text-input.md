<!-- english: 8a1a2fbd1341 -->
# Entrada de texto

Campos de uma linha, a tecla Return, foco e seleção.

O [exemplo de campos](../../examples/counter/src/lib.rs) monta dois campos de texto nativos. O primeiro confirma as edições no Rust automaticamente. O segundo deixa o app aceitar ou recusar um valor novo.

%%code 1%%

Quando há `.value` e `.on_change`, quem grava o valor aceito é o handler. Se ele não mudar o estado, o valor anterior volta. Sem `.value`, o campo guarda o próprio texto. A plataforma cuida do foco, da seleção e do texto em composição. Durante a composição, o runtime adia as gravações no campo em edição, e não devolve ao controle o texto que acabou de aceitar.

Rode `cargo test --locked -p rust-native-kit --test input` para verificar o contrato do runtime. Rode `cargo run --locked -p counter-native --example appkit_input` em uma sessão gráfica do macOS para a verificação do AppKit. No Xcode, use o argumento de abertura `-fields` ou rode `CounterUITests/testFields`. No Android, inicie `dev.rnkit.CounterActivity` com `--es screen fields --es mode rust`. O APK de debug aceita as três sondas de entrada em `check.py --fields`, com o número de série do emulador antes da opção. No Windows, use `--fields` com qualquer um dos hosts. Abra [o formulário do navegador](http://127.0.0.1:4173/#fields) depois de compilar o exemplo da web.

As verificações de geometria usam as configurações de fonte padrão. Elas medem os dois quadros lógicos de 220 × 48 e a distância entre as bordas superiores (94 unidades lógicas, com tolerância de duas unidades para arredondamento e alturas de linha nativas). A tipografia do sistema e a decoração dos controles variam.

## Return em um editor de uma linha

%%code 2%%

`on_submit` recebe o texto confirmado como um `&str` emprestado quando o editor nativo de uma linha aciona a ação de Return. Também funciona sem estado ligado ao campo. Enquanto há texto em composição, confirmar um candidato não envia nada pelo runtime. Um campo ligado a estado usa o valor aceito pelo handler de mudança. Chamar `set` ou mudar o foco não envia. Limpar ou não o rascunho é decisão do callback. Um `text_area` mantém a quebra de linha nativa. Veja na [conversa](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs) um botão de enviar e uma ação de teclado que usam a mesma validação.

## Senhas

`text_field().secret()` esconde o que é digitado e avisa a plataforma que se trata de uma senha. O valor, `on_change`, `on_submit` e o handle funcionam como em qualquer outro campo.

%%code 3%%

Ele só vale para campos de uma linha. Guarde o valor com `device::secrets` ou em um [serviço nativo](api-functions.md#open-a-native-service-once), e não em `device::storage`.

## Foco e seleção

[A tela de foco](../../examples/counter/src/focus.rs) alterna entre um campo de uma linha e uma nota. Copie o handle do campo antes de colocar a declaração em um contêiner.

%%code 4%%

`text_area()` oferece o mesmo handle. `select_all()` pede o foco e seleciona o valor confirmado, sem mexer em uma composição ativa do IME. `blur()` só libera este campo quando ele tem o foco. O teclado aparece conforme a política do host. Para o foco inicial, peça-o em `on_appear`. O handle não mantém o controle vivo. Chamadas antes da montagem ou depois da remoção são descartadas. `is_attached()` inclui páginas mantidas em memória, mas o runtime descarta comandos para uma página que está escondida no momento do envio.

Tocar ou clicar no fundo de uma janela ou sheet do RNKit tira o foco do editor, sem nenhum handler na tela. Um toque dentro do editor mantém o foco. Tocar em outro editor transfere o foco, e um botão pode agir já no primeiro toque. No celular, arrastar para rolar não conta como toque. Na web, quem cuida das mudanças de foco é o navegador.

`selection(answer)` informa qual parte do texto está selecionada, e `select(range)` a define. Os dois contam em bytes do texto confirmado, como um intervalo de uma `String`. Um intervalo vazio é a posição do cursor, e `None` significa que ninguém entrou no campo ainda. Antes de responder, o campo confirma a composição e informa o que foi digitado, então o intervalo sempre combina com o valor do seu estado.

%%code 5%%

Dentro de um lote, as mudanças de conteúdo rodam primeiro. Depois vêm as ações dos campos, na ordem das chamadas, mesmo que haja vários pedidos para o mesmo campo. Reconectar um host restaura o conteúdo sem repetir essas ações. Para um controle personalizado, use `rust_native::command_handle::<ActionType>()`, ligue o receptor aos atributos do controle e implemente a ação no renderizador nativo. O transporte em bytes aceita os comandos de campo embutidos. Payloads Rust próprios exigem um host controlado pelo Rust. Rode `cargo test --locked -p rust-native-kit --test commands` para verificar tempos de vida e entrega.

Se, ao concluir um sheet, abre-se uma página com um editor, peça o foco no `on_appear` desse editor. Chamar `blur()` antes pode começar a fechar o teclado. No iOS, o RNKit consegue transferir o foco antes de liberar um sheet quando as duas mudanças chegam na mesma atualização e o UIKit aceita o novo responder. Uma resposta de rede posterior, outro tipo de teclado ou um fechamento interativo ainda podem causar uma transição separada do teclado. Confira os [quadros intermediários](../transition-testing.md), e não só o foco final.

## O teclado no celular

Por padrão, a raiz encolhe para a área acima do teclado no iOS 17 ou mais recente e na activity do Android. Com isso, um botão na parte de baixo sobe. Um `.safe_bottom()` explícito ou um padding inferior ainda pode deixar espaço entre o botão e o teclado. Um formulário longo pode usar uma `scroll_view`.

Para manter a raiz com a altura inteira durante a digitação, use `.keyboard_overlay` no `stack!` mais externo. O teclado pode cobrir o botão de baixo, então ofereça no editor uma forma de enviar ou de fechar o teclado.

%%code 6%%

A closure pode ler estado reativo para escolher uma política por página. Essa configuração não mexe no teclado dentro de um sheet aberto. Hosts iOS anteriores já usam a altura inteira. Hosts de desktop e de web a ignoram.
