<!-- english: 58308258d2c6 -->
# Início rápido

Em poucos comandos você cria um app e o vê rodando. Comece pela web, que é a plataforma que exige menos ferramentas.

## 1. Instale

Você precisa do [Rust](https://rustup.rs) e, para a web, do [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/).

%%code 1%%

Rode `rnkit doctor` para ver o que já está instalado para cada plataforma. Se faltar alguma coisa, ele mostra o comando de instalação e pergunta se pode executá-lo.

Já tem um app? Veja [Atualizar para a 0.4](./upgrade) antes de migrar um projeto ou publicar uma atualização OTA.

## 2. Crie um app

%%code 2%%

Escolha as plataformas com as setas e a barra de espaço. O app já vem com duas abas e uma tela de detalhes.

## 3. Execute

%%code 3%%

Em vez de `web`, você pode usar `ios`, `android`, `macos` ou `windows`. No iOS e no Android, a CLI pergunta qual celular, tablet ou simulador usar. Deixe o comando rodando: a cada arquivo salvo, o app se atualiza.

## Ferramentas de cada plataforma

| Plataforma | O que é preciso |
| --- | --- |
| Web | wasm-pack e o target `wasm32-unknown-unknown` do Rust |
| iOS | Um Mac com Xcode |
| macOS | Um Mac com Xcode |
| Android | JDK 17, Android SDK 36, NDK 27.1 e Gradle 9.4.1 |
| Windows | Windows x64 com MSVC, o Windows SDK e o .NET 8 SDK |

As versões exatas e os arquivos gerados estão em [Criar um projeto](projects.md).

## Próximos passos

- [Crie seu primeiro app](first-app.md) passo a passo.
- Entenda como funcionam o [estado](../guide/state.md) e o [layout](../guide/layout.md).
- Veja [o que já vem no projeto](projects.md#what-you-start-with).
