<!-- english: 8253f896debc -->
# Controles

Os controles que vêm no kit, botões com ícones e como mudar a aparência.

## A aparência sem estilo

Um controle só desenha o que você pede. `button("Save")` e `text_field()` são texto simples de 17 unidades em todas as plataformas, sem a caixa, o sublinhado, o padding ou a cor que cada sistema acrescentaria. Por baixo, continua sendo o controle do sistema que recebe toques e teclas.

%%code 1%%

Um botão com fundo, borda, gradiente ou sombra ganha 16 unidades de espaço nas laterais do título e 10 em cima e embaixo. Use `.padding(...)` para mudar isso ou `.padding(0)` para remover. Um lado com tamanho exato não recebe esse espaço.

Switch, slider e barra de progresso precisam de uma forma visível. Ela é a mesma em todas as plataformas, em cinza neutro. Mude a cor com `.tint(...)`.

O iOS fixa as proporções do switch, então lá ele pode ficar um pouco mais estreito ou mais baixo que 44 × 24.

## Controles de seleção nativos

%%code 2%%

| | iOS | macOS | Android | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `checkbox` | `UIButton` com o símbolo do sistema | `NSButton` | `CheckBox` | `CheckBox` | `input` |
| `radio` | `UIButton` com o símbolo do sistema | `NSButton` | `RadioButton` | `RadioButton` | `input` |
| `select` | `UIButton` com um `UIMenu` | `NSPopUpButton` | `Spinner` | `ComboBox` | `select` |
| `date_picker`, `time_picker` | `UIDatePicker` | `NSDatePicker` | `Button` com o diálogo do sistema | `DatePicker`, `TimePicker` | `input` |

Como são os controles do próprio sistema, a aparência varia. Para personalizar a caixa de um select ou picker, use `.border`, `.radius`, `.background` e `.padding`. `.tint(...)` colore a parte ativada onde o sistema permite. O macOS mantém a própria cor de destaque nos checkboxes.

## Grades

Use uma grade sem chave para uma seção pequena da página. Uma grade com chave tem o próprio viewport e só constrói as linhas pedidas. [Os dois exemplos](../../examples/counter/src/grid.rs) usam o mesmo renderizador de célula.

%%code 3%%

- A grade define as dimensões das células. Use uma célula grande o bastante para a área mínima de toque do controle nativo. Cada host mede as linhas e alinha a última, quando incompleta, ao início lógico.
- Grades com chave guardam os dados e um índice de chaves da coleção inteira. Use o handle para acrescentar, substituir ou rolar até uma chave. Use `try_render` para tratar geometria inválida ou chaves duplicadas sem dar panic.
- `width`, `height`, `size` e `dimensions` pedem dimensões fixas. Um `min_width` ou `min_height` posterior devolve aquele eixo à medição nativa, com um limite mínimo. As unidades são pt, dp, DIP ou CSS px lógicos.

%%code 4%%

- `spinner()` é o indicador de atividade da plataforma: `UIActivityIndicatorView`, um `NSProgressIndicator` giratório, uma `ProgressBar` indeterminada no Android, um `ProgressRing` do WinUI e um anel em CSS no navegador. Ele gira enquanto estiver na tela, então mostre-o com `when` durante um carregamento. `.large()` é o maior dos dois tamanhos, `.tint(color)` é a cor e `.label("Loading messages")` é o que o leitor de tela diz. O AppKit só desenha o anel na cor do sistema.
- As strings passadas para `switch`, `slider` e `progress` são rótulos de acessibilidade. Se quiser uma legenda visível, acrescente-a à parte. Os valores numéricos são inteiros. Quando há um handler de mudança, é ele que grava o estado. Se ele não alterar nada, a edição é rejeitada e o controle volta ao valor anterior. Em controles interativos que não estão ligados a um estado, use `initial`.
- `text_area` usa o mesmo modelo de edição de `text_field`. O viewport com rolagem tem 240 × 112 por padrão. O AppKit usa um NSTextView dentro de um NSScrollView, o UIKit usa UITextView, o Android usa EditText, o WinUI usa TextBox e a web usa textarea. O texto enviado do WinUI para o Rust usa LF.
- No desktop, abra o contador com `--grid`, `--gallery`, `--levels` ou `--notes`. No iOS use um só hífen, no Android o nome da tela e no navegador um fragmento de URL. Grades virtuais exigem o caminho de controle em Rust no Android e no Windows.
- Recompile os hosts junto com a biblioteca. O [formato de comandos](../../crates/rnkit-renderer/src/commands.rs) usa a tag 15 antes do id e um opcode estendido. Os códigos 16–18 criam os três controles de valor, o 19 define o valor e o 20 cria o editor de várias linhas.

## Botões com ícones e outros conteúdos

`button` recebe um título, um ícone ou qualquer view que não tenha um controle dentro.

%%code 5%%

- `icon` é uma imagem usada como máscara: só a forma conta. Ela tem 24 unidades de lado, a menos que você defina `.size(...)`.
- O `foreground` do botão colore todos os textos e ícones dentro dele, menos os que têm `foreground` próprio. O mesmo vale para as cores de `pressed`, `hovered`, `focused` e `disabled`.
- Os leitores de tela usam o texto do botão como nome. Se o botão não tem texto, dê um nome a ele com `.label("Save")`.
- Um botão com título é o botão com título da plataforma. Com uma view dentro, é o mesmo botão nativo, com o seu conteúdo no lugar do título.

Um card inteiro pode ser um botão:

%%code 6%%

- `.on_press` trata o acionamento nativo, incluindo ações de teclado e de acessibilidade. Se o dedo se mover para rolar a tela, o botão deixa de estar pressionado sem ser acionado. Use `.enabled(false)` ou `.enabled(move || can_open.get())` para desativar o botão.
- `.on_interaction` é opcional. Ele informa um `PressState` quando o estado pressionado, hover ou foco muda. Use-o para mover outra coisa junto com o toque e deixe a ação em `.on_press`.
- Um botão não pode conter outro botão, um campo de texto nem uma view de rolagem. Se isso acontecer, a montagem dá panic, mesmo que o outro controle venha de dentro de um componente. Para um card com um botão de favorito separado, coloque os dois como irmãos em `stack!`.
- AppKit e UIKit usam subclasses de botão. O Android usa um FrameLayout clicável e focável, com a classe de acessibilidade de botão. O WinUI usa um Button com Content personalizado. O navegador monta um `<button>` com um filho inerte. O [exemplo](../../examples/counter/src/press.rs) e os [testes de runtime](../../crates/rust-native-kit/tests/button_content.rs) cobrem conteúdo, cores e nomes.

Para quem escreve adaptadores: `Kind::Pressable` é um botão com conteúdo. Ele usa o opcode de criação 14, e o bit 0 do gap ativa os avisos de interação. O comando de texto atualiza o nome de acessibilidade e mantém o filho intacto.

## Aparência personalizada e estilos da web

Passe um valor ou uma closure que lê estado para `.background`, `.foreground` ou `.radius` nos controles que aceitam a propriedade. O raio se aplica a um fundo explícito. Um único binding de pintura combinado atualiza a superfície existente e pula resultados iguais. Estilos constantes não precisam de assinaturas de estado. Veja os [testes de pintura](../../crates/rust-native-kit/tests/appearance.rs). Para comportamentos específicos de uma plataforma, use as opções dela. Hosts diretos também podem expor o objeto nativo com [with_native e bind_native](../native/index.md).

Nas views que implementam `SizeExt`, `.web(...)` age sobre o elemento real. Os outros alvos verificam os tipos da closure e pulam o corpo. As chamadas estáticas `.class`, `.attr` e `.css` acrescentam classes, definem um atributo de texto confiável ou uma propriedade CSS inline. Use `.class_if` para uma classe condicional, `.attr_by` para um atributo de texto e `.css_by` para um estilo inline que depende do estado. Valores ligados a estado são atualizados de forma independente. Mantenha um só dono para cada propriedade inline, porque uma pintura nativa posterior pode gravá-la de novo.

%%code 7%%

Fundos, cores de primeiro plano, raios e bordas de botão pintados aceitam variáveis CSS. Os valores em Rust são o fallback. Essas variáveis são herdadas pelos descendentes. Limite-as ao seletor desejado ou redefina uma variável com `initial` para usar o fallback do Rust.

%%code 8%%
