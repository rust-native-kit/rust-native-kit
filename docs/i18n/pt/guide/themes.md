<!-- english: 7b23fe194374 -->
# Temas e tamanho da janela

Estilos reutilizáveis, cores claras e escuras e layouts que acompanham a janela.

Um estilo é uma função em Rust. As regras de botão por estado valem para cada campo, nesta ordem de prioridade: desativado, pressionado, hover e foco. Um campo omitido fica com o próximo valor que combina e, por fim, com o estilo base. Um setter base posterior pode mudar o padrão sem remover as regras. O hover só existe com mouse ou outro dispositivo que o permita. Um botão desativado aparece esmaecido. Se você definir `.disabled(...)` ou `.opacity(...)`, vale a sua aparência.

%%code 1%%

`environment()` usa a janela atual. Leia `width()`, `height()`, `size()`, `width_class()`, `safe_area()`, `scale()`, `text_scale()`, `appearance()`, `right_to_left()`, `reduce_motion()`, `active()` ou `locale()` na closure de uma propriedade. As classes de largura são compacta, abaixo de 600 unidades lógicas, média, abaixo de 840, e expandida, a partir de 840. Um binding que lê só a classe pode ignorar redimensionamentos dentro dela. São pontos de quebra da janela, independentes da família do dispositivo e da largura de cada controle.

Para telas dobráveis no Android, ative `rust-native-kit/android-folds`. Leia `window.fold()` ou `window.folds()` para saber a postura atual e a geometria da dobradiça, separadas do tamanho da janela e das margens seguras. Uma tela comum ou um host sem provedor não informa nenhuma dobra. Veja o [exemplo de tela dobrável e a verificação no emulador](../../scripts/folds/README.md).

## Quando o app perde o foco

`active()` diz se o app está em primeiro plano, pronto para uso. Leia-o em um efeito para pausar o trabalho e retomá-lo depois.

%%code 2%%

| Plataforma | `active()` é false quando |
| --- | --- |
| iOS | outro app ou a tela de início cobre o app, a tela é bloqueada, ou o seletor de apps ou um sheet do sistema está aberto |
| Android | a activity está pausada: outro app ou activity está na frente, ou a tela está desligada |
| macOS | outro app está na frente |
| Windows | uma janela de outro programa está na frente |
| Web | a página está em uma aba atrás de outra ou em uma janela minimizada |

## O idioma do usuário

`locale()` é o primeiro idioma na lista de preferências do dispositivo ou do navegador.

%%code 3%%

`locale().tag()` é o nome completo, como `ko-KR` ou `zh-Hant-TW`. `language()` é `ko`, e `region()` é `Some("KR")`. O valor inicial é inglês, até o host informar outro idioma.

## Cores que acompanham a janela

Por padrão, os tokens de cor acompanham a janela. `Theme::preference(state(|| None))` pode trocar a aparência de um grupo de controles que usam `theme.bind(ACCENT)`. Limpar a preferência volta a seguir a aparência mais recente do sistema. `Theme::fixed(appearance)` é útil para prévias. Veja [tints](../../examples/counter/src/tints.rs) e [adaptive](../../examples/counter/src/adaptive.rs).

Os observadores nativos começam no primeiro uso e são compartilhados com as linhas embutidas. Hosts de comandos personalizados podem fornecer um `WindowSource` com `Connections::open_in` ou `reconnect_in`. Uma árvore desconectada mantém as últimas métricas. Antes do primeiro aviso, ela usa tamanho zero, modo claro e escala um. Sinais do sistema que um host não consegue observar ficam com os valores padrão.
