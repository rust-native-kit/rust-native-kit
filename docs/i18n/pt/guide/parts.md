<!-- english: 49a28eed3454 -->
# Crie seu componente

Um botão com a sua cara, uma fileira de estrelas, um card: escreva uma função uma vez e, quando mais de um app precisar dela, transforme em pacote.

O kit traz as views de que todo app precisa. O resto você monta a partir delas, e o resultado se usa exatamente como uma view do kit. [O exemplo de avaliação](../../examples/rating/src/lib.rs) é um pacote completo com um só componente: uma fileira de estrelas.

%%code 1%%

## Um componente é uma função

Dentro de um app, um componente é uma função que retorna uma view. Marque-a com `#[component]` quando ela tiver estado próprio.

%%code 2%%

| Do que o componente precisa | Como ele recebe |
| --- | --- |
| Um valor que o componente também muda, como o número de estrelas | `State<T>`: o app e o componente leem e gravam o mesmo valor |
| Um valor que só o app muda | um valor simples, ou `impl Fn() -> T` para um que acompanha o estado |
| Um evento, como um toque | `impl Fn(...) + 'static`, chamado pelo componente |
| Opções que a maioria dos apps não altera | métodos em uma struct que a função retorna, cada um com um padrão |

Para opções, retorne uma struct e implemente `View` para ela. A struct guarda o que o app escolheu, e `into_node` constrói as views.

%%code 3%%

`row! {}.children(...)` recebe de um iterador qualquer quantidade de views. Se um botão não tem texto, dê a ele um `.label(...)` para os leitores de tela.

## Coloque em um pacote

Um pacote de componentes é uma biblioteca Rust comum.

%%code 4%%

%%code 5%%

- Indique `rust-native-kit` pela linha, `"0.2"`. O app escolhe a versão de patch. Se você também mantém um app 0.1, guarde para ele uma versão compatível do pacote compartilhado.
- Indique uma imagem do pacote com `asset!("assets/star.png")`. Ele aponta para a pasta do pacote, então o mesmo caminho em um app nunca entra em conflito. Veja [Imagens dentro de um pacote](images.md#images-inside-a-package).
- Uma fonte do pacote é indicada pela família, como uma fonte do app. Veja [Fontes dentro de um pacote](fonts.md#fonts-inside-a-package).

## Use em um app

%%code 6%%

Não precisa de mais nada: nem registro, nem mudança em projeto nativo. Enquanto você escreve o pacote ao lado de um app, diga ao `rnkit dev` para observar também a pasta dele:

%%code 7%%

Uma mudança nas telas do próprio app é recarregada na hora. Uma mudança no pacote recompila o app e o inicia do zero.

## Teste

Um componente pode ser testado sem dispositivo. `rnkit-test` oferece um renderizador que mantém as views na memória.

%%code 8%%

Rode `cargo test`. [O teste do exemplo](../../examples/rating/tests/rating.rs) é o arquivo inteiro.

## Um componente a partir de uma classe da plataforma

Quando nenhuma view do kit resolve, como no caso de um mapa ou de um player de vídeo, um componente pode usar uma classe de view da própria plataforma. Trata-se de uma função com um módulo para cada plataforma, veja [APIs da plataforma](../native/index.md). Defina também o que aparece nas outras plataformas:

%%code 9%%

Antes de escolher esse caminho, saiba que:

- Use [`#[native_view]`](../native/index.md#hot-reload-for-a-platform-view) para um objeto da plataforma que deve funcionar durante o hot reload. O app fornece a factory, e a tela envia os valores que ele mostra.
- Se o componente tem código próprio em Swift, Kotlin, C# ou JavaScript, esse código vai no mesmo pacote, veja [Pacotes nativos](../tools/packages.md).

## Publique

%%code 10%%

Um pacote de componentes é publicado como qualquer biblioteca Rust. Mantenha `assets/` entre os arquivos publicados: o Cargo inclui a pasta, a menos que `include` ou `exclude` no Cargo.toml a deixe de fora. Quando uma mudança quebrar os apps que usam o pacote, aumente o primeiro número da versão que não seja zero.
