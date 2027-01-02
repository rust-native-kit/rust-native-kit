<!-- english: 6a43883dbc81 -->
---
layout: home
title: Rust Native Kit
titleTemplate: Нативные приложения для iOS, Android, macOS, Windows и веба на Rust
description: Нативные приложения для iOS, Android, macOS, Windows и веба из общего кода на Rust: системные элементы управления, горячая перезагрузка и обновления по воздуху.
hero:
  name: Rust Native Kit
  text: Нативные приложения на Rust
  tagline: Общий код на Rust для iOS, Android, macOS, Windows и веба — и родные элементы управления на каждой платформе.
  image:
    src: /icon.svg
    alt: Rust Native Kit
  actions:
    - theme: brand
      text: Начать
      link: /start/quick-start
    - theme: alt
      text: Создать первое приложение
      link: /start/first-app
    - theme: alt
      text: GitHub
      link: https://github.com/rust-native-kit/rust-native-kit
features:
  - title: Родные элементы управления
    details: Кнопка — это UIButton на iPhone, Android Button на Android, WinUI Button на Windows и элемент button в браузере.
    link: /guide/controls
  - title: Горячая перезагрузка
    details: Сохранили файл — открытое приложение сразу обновилось, в симуляторе или на настоящем телефоне. Экран остаётся тот же, простое состояние не теряется.
    link: /start/hot-reload
  - title: Обновления по воздуху
    details: Доставляйте подписанные исправления в уже выпущенное приложение со своего сервера. Неудачное обновление откатится само.
    link: /ota
  - title: Ваш ИИ видит приложение
    details: В новом приложении уже есть инструкции для ИИ-ассистентов. Они видят его на ходу, нажимают кнопки и сами проверяют свою работу.
    link: /start/ai
  - title: Весь SDK под рукой
    details: Поместите на экран любой класс представления платформы или вызовите её SDK из Rust, когда общего API не хватает.
    link: /native/
  - title: Обновляется только то, что изменилось
    details: Каждое свойство подписано на то состояние, которое читает. При изменении обновляется только оно, остальной экран не затрагивается.
    link: /guide/state
  - title: Навигация, привычная для платформы
    details: Опишите вкладки, стеки и ссылки один раз. Жесты «назад», системная кнопка «Назад» и история браузера работают так, как привыкли пользователи.
    link: /guide/navigation
  - title: Один тест, пять платформ
    details: Напишите UI-сценарий на Rust и запускайте его в настоящем приложении на каждой платформе.
    link: /testing
---

<img class="showcase" src="/hero.webp" alt="Одно и то же приложение для путешествий на iPhone, macOS, в браузере и на Android">

## Экран — это функция на Rust

%%code 1%%

::: warning Ранняя стадия разработки
API ещё меняется от версии к версии.
:::
