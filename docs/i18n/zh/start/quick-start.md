<!-- english: 58308258d2c6 -->
# 快速开始

几条命令就能创建并打开一个应用。Web 平台需要的工具最少，适合第一次尝试。

## 1. 安装

你需要 [Rust](https://rustup.rs)。如果要跑 Web 平台，还需要 [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/)。

%%code 1%%

运行 `rnkit doctor`，看看各平台的工具装好了没有。缺少工具时，它会给出安装命令，并询问是否立即执行。

已经有应用了？迁移项目或发布 OTA 更新之前，请先看[升级到 0.4](./upgrade)。

## 2. 创建应用

%%code 2%%

用方向键和空格键选择平台。新应用自带两个标签页和一个详情界面。

## 3. 运行

%%code 3%%

把 `web` 换成 `ios`、`android`、`macos` 或 `windows`，就能在对应平台上运行。在 iOS 和 Android 上，CLI 会让你选择手机、平板或模拟器。让命令一直运行，改完代码保存，就能看到变化。

## 各平台需要的工具

| 平台 | 需要 |
| --- | --- |
| Web | wasm-pack 和 Rust 目标 `wasm32-unknown-unknown` |
| iOS | 装有 Xcode 的 Mac |
| macOS | 装有 Xcode 的 Mac |
| Android | JDK 17、Android SDK 36、NDK 27.1 和 Gradle 9.4.1 |
| Windows | Windows x64，装有 MSVC、Windows SDK 和 .NET 8 SDK |

准确的版本号和构建产物见[创建项目](projects.md)。

## 接下来

- 一步一步[编写第一个应用](first-app.md)。
- 了解[状态](../guide/state.md)和[布局](../guide/layout.md)的工作方式。
- 看看[新应用里有什么](projects.md#what-you-start-with)。
