<!-- english: d77e4cacef45 -->
# Compras no app

O pacote `rnkit-store` vende produtos e assinaturas pela loja da plataforma: StoreKit 2 no iOS e no macOS, Google Play Billing no Android e Microsoft Store no Windows. A web não tem uma loja desse tipo, então ali toda chamada responde `StoreError::Unsupported`. O mesmo acontece antes do macOS 12.

## Configurar

%%code 1%%

Crie os produtos no App Store Connect, no Play Console e no Partner Center. Antes, aceite os contratos para apps pagos, senão as lojas não listam nenhum produto.

- **iOS, macOS**: ative In-App Purchase para o identificador. Teste com uma conta de sandbox ou pelo TestFlight.
- **Android**: envie uma vez um build assinado para uma faixa de teste e adicione-se como testador de licença. O pacote já traz a permissão de cobrança.
- **Windows**: o app precisa vir da loja como MSIX. Identifique os produtos pelo Store ID.

## Mostrar produtos e comprar

%%code 2%%

Mostre `product.price` como ele vem. A loja já escolheu a moeda. No Google Play, uma assinatura pode ter vários planos básicos, que ficam em `product.offers`. Passe o token de um deles a `Order::offer`.

`account` liga a compra a uma conta do seu serviço. Use um UUID aleatório que o seu servidor guarda para a conta. A Apple não aceita outra coisa.

## Receber outras compras

Renovações, compras feitas em outro dispositivo e pagamentos pendentes chegam mais tarde. Comece a escutar já na primeira tela do app:

%%code 3%%

A mesma compra pode chegar mais de uma vez, mesmo depois que `purchase` já a retornou. O servidor deve reconhecer a repetição e não entregar de novo.

## Concluir cada compra

Chame `finish` depois de entregar o que foi comprado, ou `consume` se for algo que se gasta, como moedas. Sem nenhum dos dois, o Google Play reembolsa a compra depois de três dias. Até lá, ela reaparece a cada abertura do app, por `listen` e `purchases`, então nada se perde se o app falhar no meio do caminho.

`purchases` retorna tudo o que o usuário tem no momento. Inclua no app um botão “Restaurar compras” que chame `restore`. A Apple exige esse botão e mostra uma tela de login.

## Validar a compra no servidor

Um app pode ser modificado no dispositivo de quem o usa. A resposta da loja dentro do app serve para desenhar uma tela, mas não para liberar algo que custa dinheiro a você. Envie `purchase.proof` ao servidor e deixe que ele decida:

| `store` | O que o servidor faz |
| --- | --- |
| `app_store` | Verifica a assinatura de `jws` até o certificado raiz da Apple, com a App Store Server Library dela. Compara o identificador do bundle, o produto e `appAccountToken` |
| `google_play` | Consulta `token` na Google Play Developer API e compara o produto e a conta. `signature` assina `purchase` com a chave do seu app |
| Microsoft | Não há prova na compra. Passe um ticket do seu servidor a `microsoft_store_key` e consulte a Microsoft Store com a chave que ela retorna |

Registre cada transação, para que a mesma prova não libere duas contas. As assinaturas também terminam, são reembolsadas e entram em período de carência enquanto o app está fechado. Inscreva o servidor nas App Store Server Notifications e nas notificações em tempo real do Google Play.

## O que não está incluído

Trocar de uma assinatura para outra no Google Play, ofertas promocionais assinadas por um servidor, pedidos de reembolso e pagamentos fora das lojas.
