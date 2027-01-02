<!-- english: 4e8a1adcf347 -->
# Multiplayer

Escreva o servidor na linguagem que quiser. A engine cuida do lado do jogo: conversar com o servidor, mostrar os outros e mostrar os seus movimentos sem esperar. Cada parte funciona sozinha, e nenhuma impõe um formato de mensagem.

%%code 1%%

## Conectar

%%code 2%%

| | Entrega | Criptografia |
| --- | --- | --- |
| `Link::websocket` | Tudo, em ordem | Sim |
| `Link::udp` | Rápida. Algumas se perdem ou chegam fora de ordem. | Não |
| `Link::quic` | Rápida e criptografada. Algumas se perdem ou chegam fora de ordem. | Sim |
| `Link::open` | Do jeito que você escrever, com gRPC ou qualquer biblioteca sobre Tokio | Do jeito que você escrever |

`Link::quic(Quic::new("play.example.com:7000"))` precisa de `rnkit game add --quic` e de um servidor com certificado, como um site. Cada mensagem é um datagrama QUIC, e quase toda linguagem tem uma biblioteca para isso. O servidor precisa usar o mesmo nome de protocolo, que é `rnkit-game` se você não escolher outro com `.protocol(...)`. Para um servidor no seu próprio computador, passe o certificado dele para `.trust(...)`.

Uma conexão que cai é refeita sozinha. `Open` chega todas as vezes, então diga ali quem você é. O que for enviado antes de `Open` se perde.

## Mostrar os outros

`Peers` sabe quem está presente e dá um lugar a cada um. Coloque na cena um objeto para cada lugar. Mesmo com 20 atualizações por segundo, o intervalo entre elas é preenchido e aparece com um décimo de segundo de atraso.

%%code 3%%

`Vec3` é só um exemplo. Guarde o que o seu servidor enviar e diga como misturar dois valores.

## Mostrar os seus movimentos na hora

`Predicted` aplica a entrada no mesmo instante e dá um número a ela. Envie os dois. O servidor responde com o estado dele e o número da última entrada já incluída. As que ele ainda não viu são aplicadas de novo por cima, então a correção não perde nada.

%%code 4%%

Comece com `Predicted::new(Vec2::ZERO, walk)`. Se cada jogador decide a própria posição, você não precisa disso: envie a sua e mostre os outros.

## Todos calculam a mesma partida

Em uma luta, uma corrida ou um jogo de bola com poucos jogadores, envie só as entradas. `Together` calcula a partida inteira em cada aparelho. Até a entrada do outro chegar, ele supõe que a última continua. Se o outro apertou algo diferente, ele volta àquele tick e calcula de novo a partir dali, antes da próxima imagem. Ninguém espera um servidor, e todos terminam com o mesmo estado.

%%code 5%%

Comece com `Together::new(me, 2, [0, 0], fight).delay(2)`. O servidor só repassa as mensagens e não precisa conhecer as regras.

- `settled` é o último estado que não pode mais mudar. Decida ali quem venceu e toque os sons que precisam estar certos.
- O mesmo estado e as mesmas entradas precisam dar o mesmo resultado em todo aparelho. Não use relógio nem números aleatórios de fora do estado. Decimais podem variar entre tipos de computador, então calcule com inteiros quando um celular joga contra um PC.
- O estado é copiado a cada tick, então mantenha-o pequeno. Com muitos jogadores ou um mundo grande, envie posições.

## O que precisa chegar

Com UDP, ou quando a conexão cai e volta, `Sent` guarda cada mensagem até o outro lado receber. `Received` entrega cada mensagem uma única vez e em ordem. O servidor só precisa dos números.

%%code 6%%

`Newest` serve para o caso oposto: ignora o que chega depois de algo mais novo.

## Vale lembrar

- Confira no servidor o que um jogador pode fazer. Um jogo modificado pode enviar qualquer coisa.
- Uma pergunta com uma única resposta não precisa de conexão. [`Later`](./code.md) consulta um servidor por HTTP ou gRPC enquanto o jogo continua.
- Use `wss://` para tudo que tenha nomes ou senhas.
