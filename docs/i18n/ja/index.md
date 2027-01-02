<!-- english: 6a43883dbc81 -->
---
layout: home
title: Rust Native Kit
titleTemplate: Rust で作る iOS、Android、macOS、Windows、Web のネイティブアプリ
description: 1 つの Rust コードベースから、iOS、Android、macOS、Windows、Web のネイティブアプリを作れます。プラットフォーム純正のコントロール、ホットリロード、OTA アップデートにも対応しています。
hero:
  name: Rust Native Kit
  text: Rust で書くネイティブアプリ
  tagline: 1 つの Rust コードベースで、iOS、Android、macOS、Windows、Web へ。画面に並ぶのは、各プラットフォーム純正のコントロールです。
  image:
    src: /icon.svg
    alt: Rust Native Kit
  actions:
    - theme: brand
      text: はじめる
      link: /start/quick-start
    - theme: alt
      text: 最初のアプリを作る
      link: /start/first-app
    - theme: alt
      text: GitHub
      link: https://github.com/rust-native-kit/rust-native-kit
features:
  - title: プラットフォーム純正のコントロール
    details: 同じボタンが、iPhone では UIButton、Android では Android の Button、Windows では WinUI の Button、ブラウザでは button 要素になります。
    link: /guide/controls
  - title: ホットリロード
    details: ファイルを保存すると、シミュレータでも実機でも、開いているアプリにすぐ反映されます。見ていた画面はそのままで、単純な状態も残ります。
    link: /start/hot-reload
  - title: OTA アップデート
    details: リリース済みのアプリに、署名付きの修正を自分のサーバーから配信できます。うまく動かないアップデートは、自動で元に戻ります。
    link: /ota
  - title: AI にもアプリが見える
    details: 新しいアプリには、AI アシスタント向けのガイドが付いています。アシスタントは動いているアプリの画面を見て、ボタンを押し、自分の作業を確かめられます。
    link: /start/ai
  - title: SDK を丸ごと使える
    details: プラットフォームのビュークラスは、どれでも画面に置けます。共通 API で足りなければ、Rust から SDK を直接呼び出せます。
    link: /native/
  - title: 変わったところだけを更新
    details: プロパティは、読んでいる状態を自動で購読します。状態が変わると更新されるのはそのプロパティだけで、画面のほかの部分はそのままです。
    link: /guide/state
  - title: プラットフォームになじむナビゲーション
    details: タブ、スタック、リンクの宣言は一度だけ。戻るジェスチャーも、システムの戻るボタンも、ブラウザの履歴も、使い慣れたとおりに動きます。
    link: /guide/navigation
  - title: テストは 1 つ、プラットフォームは 5 つ
    details: UI のシナリオを Rust で一度書けば、各プラットフォームの実際のアプリで実行できます。
    link: /testing
---

<img class="showcase" src="/hero.webp" alt="iPhone、macOS、ブラウザ、Android で動く、同じ 1 つの旅行アプリ">

## 画面は、Rust の関数

%%code 1%%

::: warning 開発の初期段階です
API は、まだバージョンによって変わることがあります。
:::
