<!-- english: 0aa1e6ce4e42 -->
# Animação

Movimento de propriedades, transições em etapas e interrupção.

Uma view pode se mover, aparecer em fade, girar ou mudar de escala sem alterar a caixa medida. Anime só as propriedades de que precisa. Os deslocamentos horizontal e vertical são em unidades lógicas, positivos para a direita e para baixo. A rotação é em graus. A opacidade fica entre 0 e 1.

%%code 1%%

- Declare as propriedades iniciais antes de montar. O último `.animation(rule)` que combinar vale para as mudanças seguintes. `animate(rule, || ...)` o substitui nos canais correspondentes durante um lote síncrono. Um controle novo ou reconectado recebe os valores finais.
- Passe um `Animatable` direto a um modificador para poder ler a posição sob demanda. `get()` lê o destino pedido. `current()` lê a posição na última view nativa anexada e, se não houver nenhuma, retorna o destino. `stop()` também segura a posição exibida. Em um arraste, guarde a origem retornada e use `snap_to(origin + delta)`. Um comando `animate_to` é confirmado no fim da expressão, ou explicitamente com `start()`.
- Uma timeline é dona dos campos referenciados pelos handles dela. Em clipes consecutivos sobre um mesmo valor, um precisa começar onde o outro terminou. Um grupo paralelo termina depois da maior soma de atraso e duração. Use `play()`, `pause()`, `resume()`, `reverse()`, `progress(fraction)` para ir a um ponto e pausar, e `cancel()` para congelar sem disparar `on_finish`. `position()` lê sob demanda o progresso decorrido. Gravações manuais substituem o canal correspondente da timeline. Descartar a tela encerra o timer dela.
- Entre os limites de cada etapa, quem faz a interpolação é o host. Uma repetição primeiro confirma os valores iniciais em um turno separado da interface. Os timers das etapas seguem as durações nominais. O easing exato, a física de mola, o agendamento do compositor e a velocidade ao soltar variam conforme o host. Ir a um ponto avalia uma curva determinística em Rust. Com movimento reduzido, os destinos são aplicados na hora. Um renderizador personalizado sem relógio de animação também conclui as timelines na hora.

Experimente [motion](../../examples/counter/src/motion.rs), [dock](../../examples/counter/src/dock.rs) e [reveal](../../examples/counter/src/reveal.rs) nos hosts em Rust ou, na web, com os fragmentos `#motion`, `#dock` e `#reveal`. Os renderizadores alternativos em Kotlin e C#, só de comandos, não implementam os hooks nativos de movimento.

## Tempo e substituição de views

`Animation::bezier(0.3, 1.5, 0.5, 1.0).duration_ms(700)` deixa a escala passar um pouco do valor final e depois voltar. Os pontos de controle horizontais precisam estar em 0..=1. `sample(fraction)` avalia a curva normalizada para um teste ou para ir a um ponto. Um clipe de timeline aceita a mesma regra com `.using(rule)`. Em `Timeline::together`, dê canais separados às propriedades simultâneas.

Use `rust_native::press_motion(button("Open"), 0.96, 120, open)` quando o botão deve completar a animação de pressionado antes de abrir um diálogo. Um toque rápido espera o resto desse intervalo. Um toque demorado não acrescenta atraso. Vários acionamentos durante a mesma animação contam como um só. Se o toque for cancelado, nada é chamado. O acionamento por teclado e o movimento reduzido pulam o atraso.

`switch_view(key, build).transition(Transition::fade())` anima as substituições com a transição nativa de página. A primeira montagem, chaves iguais e o movimento reduzido pulam a transição. Mantenha acima dessa região o estado que precisa sobreviver.

No iOS e no Android, substituir uma página de novo interrompe a troca anterior. No iOS, uma condicional simples também pode remover um editor que está com o foco. O host conclui o novo layout junto com o fechamento do teclado. Mantenha o seletor e qualquer cabeçalho permanente fora do ramo que é trocado. Teste os dois sentidos com as [verificações de interrupção](../transition-testing.md).

A transição nativa pode recortar nos limites da região que muda. Para um deslize de borda a borda com texto recuado, dê a `switch_view` a largura inteira e coloque o padding horizontal dentro de cada página em movimento. Assim o texto atravessa a margem ao sair. Uma margem externa estreita o viewport e pode cortar textos e bordas de botões durante o movimento.
