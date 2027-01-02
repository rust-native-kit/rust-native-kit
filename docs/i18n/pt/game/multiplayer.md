<!-- english: d428f4f96ee7 -->
# Multiplayer

Escreva o servidor na linguagem que quiser. A engine cuida do lado do jogo: conversar com o servidor, mostrar os outros e mostrar os seus movimentos sem esperar. Cada parte funciona sozinha, e nenhuma impõe um formato de mensagem.

%%code 1%%

## Conectar

%%code 2%%

| | Entrega | Criptografia |
| --- | --- | --- |
| `Link::websocket` | Tudo, em ordem | Sim |
| `Link::udp` | Rápida. Algumas se perdem ou chegam fora de ordem. | Não |
| `Link::open` | Do jeito que você escrever, com gRPC ou qualquer biblioteca sobre Tokio | Do jeito que você escrever |

Uma conexão que cai é refeita sozinha. `Open` chega todas as vezes, então diga ali quem você é. O que for enviado antes de `Open` se perde.

## Mostrar os outros

`Peers` sabe quem está presente e dá um lugar a cada um. Coloque na cena um objeto para cada lugar. Mesmo com 20 atualizações por segundo, o intervalo entre elas é preenchido e aparece com um décimo de segundo de atraso.

%%code 3%%

`Vec3` é só um exemplo. Guarde o que o seu servidor enviar e diga como misturar dois valores.

## Mostrar os seus movimentos na hora

`Predicted` aplica a entrada no mesmo instante e dá um número a ela. Envie os dois. O servidor responde com o estado dele e o número da última entrada já incluída. As que ele ainda não viu são aplicadas de novo por cima, então a correção não perde nada.

%%code 4%%

Comece com `Predicted::new(Vec2::ZERO, walk)`. Se cada jogador decide a própria posição, você não precisa disso: envie a sua e mostre os outros.

## O que precisa chegar

Com UDP, ou quando a conexão cai e volta, `Sent` guarda cada mensagem até o outro lado receber. `Received` entrega cada mensagem uma única vez e em ordem. O servidor só precisa dos números.

%%code 5%%

`Newest` serve para o caso oposto: ignora o que chega depois de algo mais novo.

## Vale lembrar

- Confira no servidor o que um jogador pode fazer. Um jogo modificado pode enviar qualquer coisa.
- Uma pergunta com uma única resposta não precisa de conexão. [`Later`](./code.md) consulta um servidor por HTTP ou gRPC enquanto o jogo continua.
- Use `wss://` para tudo que tenha nomes ou senhas.
