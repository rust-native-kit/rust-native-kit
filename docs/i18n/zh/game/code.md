<!-- english: d00d3449595a -->
# 游戏的组成

游戏是一个实现了 `GameScene` 的结构体。游戏时钟每走一步，就会调用一次 `update`。

%%code 1%%

新项目里已经有这样一个结构体，名为 `ProjectScene`。多场景、对话、背包和声音也由它处理，你只需往里面加自己的字段。

## 两个时钟

游戏时间每过一秒，规则固定运行 60 或 120 次，屏幕则能画多快就画多快。画面落在两步之间时，引擎会插值出中间的位置，所以不管刷新率是多少，运动都很流畅。

所以 `update` 不提供“距上一帧的时间”。`ctx.delta()` 是一步的时长，始终不变。无论手机多慢、电脑多快，跳跃的高度都一样。

## ScenePlayer

正在运行的场景由 player 管理。在这里做的修改不会影响已保存的文件。

| 你想做的事 | 调用 |
| --- | --- |
| 查找对象 | 开始时调用一次 `doc.find("Door")` |
| 读取位置 | `player.node(id)` |
| 移动 | `player.move_by(id, offset)`、`player.set_local(id, transform)` |
| 隐藏 | `player.set_visible(id, false)` |
| 推动刚体 | `player.apply_impulse(id, impulse)` |
| 查询碰到了什么 | `player.collisions()`、`player.touching(id)`、`player.contacts(id)` |
| 修改灯光、水或表面 | `player.set_light(..)`、`player.set_water(..)`、`player.set_surface(..)` |
| 查询按钮 | `player.ui().clicked(button)` |

在 Studio 中，**Copy Rust** 会复制一行用来查找所选对象的代码。

## 与外层应用通信

`Command` 是外部发进来的内容，`Event` 是游戏发出去的内容。[在应用中嵌入游戏](./apps.md)时两者都会用到。

%%code 2%%

## 等待耗时的操作

`Later` 在后台执行请求，游戏照常运行。购买、排行榜和访问自己的服务器都可以用它。

%%code 3%%

丢弃（drop）它，请求就会停止。

## 在测试中运行

`SceneTest` 不开窗口运行场景，电脑有多快就跑多快。

%%code 4%%

用 `click_button` 按按钮，用 `tap` 点按，用 `take_events` 读取事件。`rnkit game test` 会运行项目的所有测试。

有人给你演示了一个 bug？在 Studio 中用 **Input → Record** 把输入录下来，再回放，就能复现它：

%%code 5%%

## 底层是 Bevy

引擎建立在 [Bevy](https://bevy.org) 之上，`rnkit_game::bevy` 就是所用的那个版本。你可以用 `ScenePlayer::configure` 添加自己的系统，在 `GameScene::install` 中添加处理画面的插件。不过大多数游戏都用不到。
