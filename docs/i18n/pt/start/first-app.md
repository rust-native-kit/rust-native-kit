<!-- english: ea08d587e29b -->
# Seu primeiro app

Aqui você cria um contador e faz mudanças nele com o app aberto. Use o projeto criado no [início rápido](quick-start.md).

## Escreva uma tela

As abas do app ficam em `src/app.rs`, e cada tela tem uma pasta em `src/screens`. Troque o conteúdo de `src/screens/home/mod.rs` por este:

%%code 1%%

Rode `rnkit dev web` e aperte os botões. Os testes que vêm no projeto procuram a tela que você acabou de substituir, então adapte ou remova esses testes ao escrever as suas telas.

- `#[screen]` marca uma função que retorna uma tela. Ela roda uma única vez, quando a tela abre.
- `state(|| 0)` cria um valor que pertence à tela. `count` pode ser copiado para quantas closures você quiser.
- `col!` e `row!` organizam os filhos em coluna e em linha.
- `text(move || ...)` lê `count`. Por isso, ao apertar um botão, só esse texto é atualizado, e os botões ficam como estão.

## Mude o código com o app aberto

Com o `rnkit dev` ainda rodando, acrescente um terceiro botão dentro de `row!` e salve:

%%code 2%%

O botão aparece na hora. Se o código não compilar, o terminal mostra o erro e o app continua na última tela que funcionava. Corrija e salve de novo.

## Crie um componente

Transforme a linha de botões em um componente que recebe o valor do incremento:

%%code 3%%

Na tela, use `stepper(count, 1)` e `stepper(count, 10)`. Os dois alteram o mesmo número.

## Rode no celular

%%code 4%%

O mesmo código agora usa os controles do UIKit ou do Android. Para usar um iPhone de verdade, você precisa ativar o Developer Mode e ter um certificado Apple Development. Os detalhes sobre dispositivos estão em [Executar e editar um app](run.md).

## Próximos passos

- [Estado](../guide/state.md): compartilhe dados entre telas.
- [Navegação](../guide/navigation.md): acrescente abas e telas de detalhes.
- [Testes](../testing.md): confira o app em todas as plataformas.
