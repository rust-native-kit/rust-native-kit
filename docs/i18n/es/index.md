<!-- english: 6a43883dbc81 -->
---
layout: home
title: Rust Native Kit
titleTemplate: Apps nativas para iOS, Android, macOS, Windows y la web en Rust
description: Crea apps nativas para iOS, Android, macOS, Windows y la web con un solo código en Rust, con controles propios de cada plataforma, recarga en caliente y actualizaciones OTA.
hero:
  name: Rust Native Kit
  text: Apps nativas, escritas en Rust
  tagline: Un solo código en Rust para iOS, Android, macOS, Windows y la web. Cada plataforma dibuja sus propios controles.
  image:
    src: /icon.svg
    alt: Rust Native Kit
  actions:
    - theme: brand
      text: Primeros pasos
      link: /start/quick-start
    - theme: alt
      text: Crea tu primera app
      link: /start/first-app
    - theme: alt
      text: GitHub
      link: https://github.com/rust-native-kit/rust-native-kit
features:
  - title: Los controles de cada plataforma
    details: Un botón es un UIButton en iPhone, un Button de Android en Android, un Button de WinUI en Windows y un elemento button en el navegador.
    link: /guide/controls
  - title: Recarga en caliente
    details: Guarda un archivo y la app abierta se actualiza, en el simulador o en un teléfono real. Sigues en la misma pantalla y el estado sencillo se conserva.
    link: /start/hot-reload
  - title: Actualizaciones OTA
    details: Envía correcciones firmadas a tu app publicada desde tu propio servidor. Si una actualización falla, se revierte sola.
    link: /ota
  - title: Tu IA puede ver la app
    details: Cada app nueva incluye una guía del kit para asistentes, que además pueden ver la app en marcha, pulsar sus botones y comprobar su propio trabajo.
    link: /start/ai
  - title: Todo el SDK a tu alcance
    details: Si la API común se queda corta, usa cualquier vista nativa de la plataforma o llama a su SDK desde Rust.
    link: /native/
  - title: Solo se actualiza lo que cambia
    details: Cada propiedad se suscribe al estado que lee. Cuando este cambia, se actualiza esa propiedad y el resto de la pantalla ni se toca.
    link: /guide/state
  - title: Navegación natural en cada plataforma
    details: Declara pestañas, pilas y enlaces una sola vez. Los gestos para volver, el botón Atrás del sistema y el historial del navegador funcionan como la gente espera.
    link: /guide/navigation
  - title: Una prueba, cinco plataformas
    details: Escribe un escenario de interfaz en Rust y ejecútalo en la app real de cada plataforma.
    link: /testing
---

<img class="showcase" src="/hero.webp" alt="La misma app de viajes en iPhone, macOS, un navegador y Android">

## Una pantalla es una función de Rust

%%code 1%%

::: warning Proyecto en fase temprana
La API todavía cambia entre versiones.
:::
