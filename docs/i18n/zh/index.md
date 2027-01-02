<!-- english: 6a43883dbc81 -->
---
layout: home
title: Rust Native Kit
titleTemplate: 用 Rust 编写 iOS、Android、macOS、Windows 和 Web 原生应用
description: 用一套 Rust 代码构建 iOS、Android、macOS、Windows 和 Web 原生应用，使用平台自己的控件，支持热重载和 OTA 更新。
hero:
  name: Rust Native Kit
  text: 用 Rust 编写原生应用
  tagline: 一套 Rust 代码，覆盖 iOS、Android、macOS、Windows 和 Web。控件都是各平台原生的。
  image:
    src: /icon.svg
    alt: Rust Native Kit
  actions:
    - theme: brand
      text: 开始使用
      link: /start/quick-start
    - theme: alt
      text: 编写第一个应用
      link: /start/first-app
    - theme: alt
      text: GitHub
      link: https://github.com/rust-native-kit/rust-native-kit
features:
  - title: 平台自己的控件
    details: 按钮在 iPhone 上是 UIButton，在 Android 上是 Android Button，在 Windows 上是 WinUI Button，在浏览器里是 button 元素。
    link: /guide/controls
  - title: 热重载
    details: 保存文件，正在运行的应用立刻更新，模拟器和真机都支持。界面停在原处，简单的状态也会保留。
    link: /start/hot-reload
  - title: OTA 更新
    details: 从自己的服务器向已上线的应用推送带签名的修复。更新失败会自动回退。
    link: /ota
  - title: 你的 AI 能看到应用
    details: 新建的应用自带给 AI 助手的使用说明。助手能查看运行中的应用、点击按钮，并自己检查改得对不对。
    link: /start/ai
  - title: 整个 SDK 随你调用
    details: 共享 API 不够用时，可以把平台的任意视图类放进界面，或者从 Rust 调用平台的 SDK。
    link: /native/
  - title: 只更新变化的部分
    details: 属性读取了哪个状态，就订阅哪个状态。状态一变，只更新这个属性，界面其他部分不动。
    link: /guide/state
  - title: 符合平台习惯的导航
    details: 标签页、栈和链接只需声明一次。返回手势、系统返回键和浏览器历史记录都符合用户的习惯。
    link: /guide/navigation
  - title: 一个测试，五个平台
    details: 用 Rust 写一份 UI 测试场景，就能在每个平台的真实应用上运行。
    link: /testing
---

<img class="showcase" src="/hero.webp" alt="同一个旅行应用，分别运行在 iPhone、macOS、浏览器和 Android 上">

## 界面就是一个 Rust 函数

%%code 1%%

::: warning 早期开发阶段
不同版本之间，API 仍可能变化。
:::
