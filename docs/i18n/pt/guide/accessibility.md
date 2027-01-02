<!-- english: 89e3434de2fc -->
# Acessibilidade

Nomes, papéis e identificadores para tecnologias assistivas e testes.

[Lista de leitura](../../examples/counter/src/reading.rs) usa campos de texto e botões nativos. O texto visível do botão pode ser curto, enquanto o nome acessível identifica o livro.

%%code 1%%

Nomes e dicas aceitam literais e closures reativas. Inclua no nome o texto visível, para que o controle por voz funcione. Os títulos têm níveis de 1 a 6. Use um identificador de teste estável, sem tradução e sem dados do usuário. O ID de teste é separado do nome falado. Uma descrição estática não cria assinatura de estado. Mudar um rótulo falado reaproveita o controle montado. Nos testes em Rust, use `renderer.with_test_id("save-book")` e examine o `accessibility()` do controle.

| Host | Comportamento nativo |
| --- | --- |
| [UIKit](https://developer.apple.com/documentation/uikit/uiaccessibility) e [AppKit](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol) | Rótulo, dica ou ajuda e identificador. O UIKit aplica o trait de cabeçalho. O AppKit aplica o papel de título no macOS 26 ou mais recente. |
| [Android](https://developer.android.com/guide/topics/ui/accessibility/principles) | O nó nativo mantém a classe e as ações. Os editores mantêm o valor e usam a dica falada como nome. Os controles do kit expõem o ID de teste como nome de recurso do nó e a dica como texto de tooltip. Uma view fornecida por você mantém o próprio delegate e é dona desses campos. |
| [WinUI](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.automationproperties) | Nome de automação, texto de ajuda, ID e nível de título. |
| [Web](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) | Controles nativos usam nomes e descrições ARIA. Os títulos têm níveis. Os testes usam `data-testid`. Quando um texto simples precisa de outro nome falado, o host fornece um [texto visualmente oculto](https://www.w3.org/WAI/WCAG22/Techniques/css/C7) e esconde da árvore de acessibilidade só a cópia visual. |

O UIKit acompanha o Dynamic Type em textos simples e com estilo, títulos de botões, campos de texto, áreas de texto e linhas de texto nativas. Um tamanho, limite de linhas ou altura de linha explícitos continuam restringindo o conteúdo. Deixe espaço para letras maiores. O exemplo do iOS testa a troca da categoria de tamanho com os controles montados.

O host e a tecnologia assistiva decidem quando falar as dicas. Para ações, use um botão nativo. Dar nome a um grupo genérico não faz com que ele responda ao teclado. Nos testes do app, confira em cada alvo a escala do texto, a ordem do foco e o que o leitor de tela diz.
