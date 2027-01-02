<!-- english: 30af491a8b3e -->
# Gestos

Toque, toque longo, arraste, pinça e como eles se combinam.

`view()`, linhas, colunas, overlays e o canvas opcional aceitam `GestureExt`. Para uma ação principal, use um botão, que tem foco, teclado e acessibilidade nativos. Toques simples e observadores brutos não atrapalham a rolagem. Já arraste, pinça, deslize e rotação reservam a superfície para si, então não coloque controles nativos de entrada dentro dela.

%%code 1%%

- O [exemplo das estrelas](../../examples/counter/src/orbit.rs) usa a mesma árvore de gestos em todos os hosts. Use `--orbit` no macOS, `-orbit` no iOS, `screen=orbit` no Android, `--rust --orbit` no Windows e `#orbit` no navegador.
- Para ações simples, use `.on_tap`, `.on_double_tap`, `.on_long_press` e `.on_drag`. Os três primeiros recebem callbacks sem argumentos. Um segundo toque tem prioridade sobre o toque simples pendente. Um arraste curto não conta também como toque.
- `together!` permite o reconhecimento simultâneo. `race!` fica com o primeiro vencedor. `prefer!` espera pelas alternativas de maior prioridade. `sequence! { long_press(), drag() }` começa a medir o arraste no ponto em que o toque longo foi reconhecido. Implementações próprias de `Gesture` podem participar. Mantenha os efeitos em `deliver` para que os candidatos recusados não tenham efeito.
- Os eventos trazem o centroide, a translação acumulada, a escala, a rotação em radianos no sentido horário e a velocidade em unidades lógicas por segundo. Quando muda o número de dedos, o cálculo recomeça a partir dali. Para misturar caneta e toque, use `.input(Touch)` na navegação e `.on_pointer` com `PointerKind::Pen` na tinta. Um observador por ponto vê a transformação naquela amostra. Um observador por lote vê o resultado depois de processar a entrega nativa.
- Rode `cargo run --release -p rnkit-gesture --example input_cost` para medir só o reconhecimento em Rust. A medição não inclui o envio de eventos da plataforma, o layout, a pintura nem a latência da tela.
