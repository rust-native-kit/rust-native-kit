<!-- english: 6a43883dbc81 -->
---
layout: home
title: Rust Native Kit
titleTemplate: Apps nativos para iOS, Android, macOS, Windows e web em Rust
description: Crie apps nativos para iOS, Android, macOS, Windows e web com uma única base de código em Rust, com os controles de cada plataforma, hot reload e atualizações over-the-air.
hero:
  name: Rust Native Kit
  text: Apps nativos, escritos em Rust
  tagline: Uma só base de código em Rust para iOS, Android, macOS, Windows e web, com os controles nativos de cada plataforma.
  image:
    src: /icon.svg
    alt: Rust Native Kit
  actions:
    - theme: brand
      text: Comece aqui
      link: /start/quick-start
    - theme: alt
      text: Crie seu primeiro app
      link: /start/first-app
    - theme: alt
      text: GitHub
      link: https://github.com/rust-native-kit/rust-native-kit
features:
  - title: Controles nativos de verdade
    details: Um botão é um UIButton no iPhone, um Button do Android no Android, um Button do WinUI no Windows e um elemento button no navegador.
    link: /guide/controls
  - title: Hot reload
    details: Salve um arquivo e veja a mudança no app aberto, no simulador ou em um celular de verdade. Ele continua na mesma tela e preserva os estados simples.
    link: /start/hot-reload
  - title: Atualizações over-the-air
    details: Corrija um app já publicado enviando uma atualização assinada do seu próprio servidor. Se ela falhar, o app volta sozinho à versão anterior.
    link: /ota
  - title: Sua IA enxerga o app
    details: Todo app novo já vem com instruções para assistentes de IA. Eles podem ver o app em execução, apertar botões e conferir o próprio trabalho.
    link: /start/ai
  - title: O SDK inteiro à mão
    details: Use em uma tela qualquer classe de view da plataforma ou, quando a API compartilhada não bastar, chame o SDK direto do Rust.
    link: /native/
  - title: Só o que mudou é atualizado
    details: Cada propriedade observa o estado que lê. Quando ele muda, só ela é atualizada, e o resto da tela fica como está.
    link: /guide/state
  - title: Navegação do jeito de cada plataforma
    details: Declare abas, pilhas e links uma vez só. O gesto de voltar, o botão Voltar do sistema e o histórico do navegador funcionam como todo mundo espera.
    link: /guide/navigation
  - title: Um teste, cinco plataformas
    details: Escreva um cenário de interface em Rust e rode no app de verdade em cada plataforma.
    link: /testing
---

<img class="showcase" src="/hero.webp" alt="O mesmo app de viagens no iPhone, no macOS, em um navegador e no Android">

## Uma tela é uma função em Rust

%%code 1%%

::: warning Projeto em fase inicial
A API ainda muda de uma versão para outra.
:::
