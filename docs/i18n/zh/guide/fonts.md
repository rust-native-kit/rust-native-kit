<!-- english: 77bd63934e30 -->
# 字体

应用自带的字体，以及文字的字体、行高和字间距。

在应用 Cargo.toml 的 `[package.metadata.rnkit.app]` 下列出字体文件，路径相对于应用根目录。

%%code 1%%

用字体族名称指定字体。文字的字重决定使用哪个文件。

%%code 2%%

构建时会读取每个文件的字体族和字重，并打印出来：

%%code 3%%

代码里要用这一行显示的字体族名称。同一款字体，无论粗细，用的都是同一个名称。文件名叫什么都可以。

应用没有列出的字体族会当作系统字体，例如 `Georgia`。如果两边都没有这个字体族，就使用平台的默认字体。

## 行高和字间距

%%code 4%%

两者都以点为单位，适用于任何字体，不写 `.font(...)` 也可以。字间距为负数时，文字会靠得更近。

## 下划线和删除线

`.underline()` 在文字下方画线，`.strikethrough()` 在文字中间画线。屏幕阅读器不会读出这两种线。如果删除线表示内容已经取消，请在周围的文字中说明。

## 字体文件的要求

- 只含一个字体的 TrueType 和 OpenType 文件：`.ttf` 和 `.otf`。不接受字体集合（`.ttc`）和网页字体（`.woff2`）。
- 路径在 `assets/` 下，每个文件最大 32 MiB。
- 同一字体族的每种字重和倾斜只能有一个文件。如果第二个文件的字体族、字重和倾斜都相同，构建会拒绝。
- 字体族缺少某个字重时，使用最接近的字重。

## 构建后的位置

RNKit 把文件复制到 `rnkit-fonts/`，文件名中包含字体族和字重。

| 平台 | 应用如何找到字体 |
| --- | --- |
| iOS | Info.plist 中的 `UIAppFonts` |
| macOS | Info.plist 中的 `ATSApplicationFontsPath` |
| Android | `assets/rnkit-fonts/` |
| Windows | 程序旁边的 `rnkit-fonts/` |
| Web | `rnkit-fonts.css`，每个文件对应一个 `@font-face` |

不要在 Cargo.toml 的 plist 表中写 `UIAppFonts` 或 `ATSApplicationFontsPath`，构建会自动写入。

在 Web 上，请把 `rnkit-fonts/` 和 `rnkit-fonts.css` 与网站的其他部分一起提供。字体文件到达之前，文字以后备字体显示。

## 包内的字体

库在 `[package.metadata.rnkit]` 下列出自己的字体，依赖它的每个应用都会得到这些字体。

%%code 5%%

库的代码和应用的代码都用同样的方式指定字体族。

## 许可证

把字体放进应用，就等于在分发字体文件。请确认字体的许可证允许嵌入到应用中。
