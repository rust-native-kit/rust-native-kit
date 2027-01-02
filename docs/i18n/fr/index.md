<!-- english: 6a43883dbc81 -->
---
layout: home
title: Rust Native Kit
titleTemplate: Apps natives iOS, Android, macOS, Windows et web en Rust
description: Créez des apps natives iOS, Android, macOS, Windows et web à partir d’une seule base de code Rust, avec les contrôles de chaque plateforme, le rechargement à chaud et les mises à jour à distance.
hero:
  name: Rust Native Kit
  text: Des apps vraiment natives, en Rust
  tagline: iOS, Android, macOS, Windows et le web avec une seule base de code Rust. Et sur chaque plateforme, les contrôles du système.
  image:
    src: /icon.svg
    alt: Rust Native Kit
  actions:
    - theme: brand
      text: Démarrer
      link: /start/quick-start
    - theme: alt
      text: Créer votre première app
      link: /start/first-app
    - theme: alt
      text: GitHub
      link: https://github.com/rust-native-kit/rust-native-kit
features:
  - title: Les contrôles de la plateforme
    details: Un bouton est un UIButton sur iPhone, un Button Android sur Android, un Button WinUI sous Windows et un élément button dans le navigateur.
    link: /guide/controls
  - title: Rechargement à chaud
    details: Enregistrez un fichier et l’app ouverte se met à jour, sur simulateur comme sur un vrai téléphone. Vous restez sur le même écran et les états simples sont conservés.
    link: /start/hot-reload
  - title: Mises à jour à distance
    details: Corrigez une app déjà publiée avec une mise à jour signée, envoyée depuis votre propre serveur. Si elle échoue, l’app revient d’elle-même en arrière.
    link: /ota
  - title: Votre IA voit l’app
    details: Chaque nouvelle app explique le kit aux assistants IA. Ils voient l’app tourner, appuient sur ses boutons et vérifient leur propre travail.
    link: /start/ai
  - title: Tout le SDK à portée de main
    details: Placez dans un écran n’importe quelle classe de vue d’une plateforme, ou appelez son SDK depuis Rust quand l’API commune ne suffit pas.
    link: /native/
  - title: Seul ce qui change est mis à jour
    details: Une propriété s’abonne à l’état qu’elle lit. Quand il change, elle seule est mise à jour, sans toucher au reste de l’écran.
    link: /guide/state
  - title: Une navigation naturelle
    details: Déclarez vos onglets, piles et liens une seule fois. Les gestes de retour, le bouton Retour du système et l’historique du navigateur fonctionnent comme on s’y attend.
    link: /guide/navigation
  - title: Un test, cinq plateformes
    details: Écrivez un scénario d’interface en Rust et lancez-le sur la vraie app, plateforme par plateforme.
    link: /testing
---

<img class="showcase" src="/hero.webp" alt="La même app de voyage sur iPhone, sur macOS, dans un navigateur et sur Android">

## Un écran est une fonction Rust

%%code 1%%

::: warning Version préliminaire
L’API change encore d’une version à l’autre.
:::
