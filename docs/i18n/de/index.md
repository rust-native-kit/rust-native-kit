<!-- english: 6a43883dbc81 -->
---
layout: home
title: Rust Native Kit
titleTemplate: Native Apps für iOS, Android, macOS, Windows und das Web in Rust
description: Baue native Apps für iOS, Android, macOS, Windows und das Web aus einer Rust-Codebasis, mit den Steuerelementen der Plattform, Hot Reload und Over-the-Air-Updates.
hero:
  name: Rust Native Kit
  text: Native Apps, geschrieben in Rust
  tagline: Eine Codebasis in Rust für iOS, Android, macOS, Windows und das Web, mit den echten Steuerelementen jeder Plattform.
  image:
    src: /icon.svg
    alt: Rust Native Kit
  actions:
    - theme: brand
      text: Loslegen
      link: /start/quick-start
    - theme: alt
      text: Erste App bauen
      link: /start/first-app
    - theme: alt
      text: GitHub
      link: https://github.com/rust-native-kit/rust-native-kit
features:
  - title: Echte native Steuerelemente
    details: Ein Button ist auf dem iPhone ein UIButton, unter Android ein Android-Button, unter Windows ein WinUI-Button und im Browser ein Button-Element.
    link: /guide/controls
  - title: Hot Reload
    details: Datei speichern, und die offene App zeigt die Änderung, im Simulator wie auf dem echten Telefon. Du bleibst auf demselben Screen, und einfache Werte bleiben erhalten.
    link: /start/hot-reload
  - title: Over-the-Air-Updates
    details: Liefere signierte Fixes von deinem eigenen Server an Apps, die schon veröffentlicht sind. Schlägt ein Update fehl, wird es automatisch zurückgenommen.
    link: /ota
  - title: Deine KI sieht die App
    details: Jede neue App bringt eine Anleitung für KI-Assistenten mit. Sie sehen die laufende App, drücken Buttons und prüfen so ihre eigene Arbeit.
    link: /start/ai
  - title: Zugriff auf das ganze SDK
    details: Reicht die gemeinsame API nicht, setzt du jede View-Klasse der Plattform direkt in einen Screen oder rufst ihr SDK aus Rust auf.
    link: /native/
  - title: Nur das Nötige wird aktualisiert
    details: Jede Eigenschaft abonniert den Zustand, den sie liest. Ändert er sich, wird nur diese Eigenschaft aktualisiert und der Rest des Screens bleibt unberührt.
    link: /guide/state
  - title: Navigation, wie man sie kennt
    details: Du legst Tabs, Stacks und Links einmal fest. Zurück-Gesten, die Zurück-Taste des Systems und der Browserverlauf funktionieren überall wie gewohnt.
    link: /guide/navigation
  - title: Ein Test, fünf Plattformen
    details: Schreib ein UI-Szenario in Rust und lass es auf jeder Plattform mit der echten App laufen.
    link: /testing
---

<img class="showcase" src="/hero.webp" alt="Dieselbe Reise-App auf dem iPhone, unter macOS, in einem Browser und auf Android">

## Ein Screen ist eine Rust-Funktion

%%code 1%%

::: warning Frühe Entwicklung
Die API ändert sich noch von Version zu Version.
:::
