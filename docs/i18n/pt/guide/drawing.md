<!-- english: bce672f27763 -->
# Desenho

Desenho vetorial em um canvas, com toque, mouse e caneta.

Ative a feature `canvas` de `rust-native-kit` no crate das telas e no host nativo correspondente. O [cartão-postal](../../examples/counter/src/ink.rs) roda com `--ink` no macOS, `-ink` no iOS, `screen=ink` no host Android em Rust, `--rust --ink` no Windows e `#ink` na web.

%%code 1%%

- As coordenadas começam no canto superior esquerdo, em unidades lógicas. Um redimensionamento da plataforma ajusta a escala dos caminhos e da entrada. Use `fill` ou `stroke` com um construtor de caminhos para linhas, segmentos quadráticos e cúbicos, círculos e retângulos arredondados. As cores aceitam `.with_alpha(0..=255)` ou `.opacity(0.0..=1.0)`.
- `.on_pointers(move |samples| ...)` recebe a entrega nativa, incluindo os pontos históricos quando o dispositivo os fornece. O runtime renderiza uma vez depois de processar um lote. Identifique os contatos por `(kind, id)`. Pressão e inclinação são opcionais. Depois de um traço cancelado, não chega nenhum evento de soltar. Abrir um modal, remover a superfície ou trocar o host cancela os contatos em aberto.
- Cada closure de desenho acompanha o estado que lê. Os adaptadores preservam o prefixo inalterado de caminhos completos. Core Graphics, o Canvas do Android, a geometria de caminhos do WinUI e o Path2D do navegador renderizam as formas. A cada mudança observada, a closure ainda constrói o desenho lógico completo. Para documentos muito grandes, use uma engine de desenho especializada.
- Forneça uma descrição acessível e controles para ações que possam ser feitas sem arrastar. No exemplo, quem usa o teclado pode acrescentar uma estrela, desfazer um traço ou limpar o desenho.
