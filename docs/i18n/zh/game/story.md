<!-- english: c6e902a2bd02 -->
# 界面、对话与物品

## 菜单和状态显示

显示在游戏上层的一切都是 **Widget**：文字标签、按钮、图片、计量条、摇杆和面板。选择 **Create → Add HUD button**，并以边缘或中心为基准放置，这样它就能适应各种屏幕。

- 面板会把子对象排成一行或一列，**Scroll children** 可以做出列表。
- **Several lines** 会让文字换行。韩文和日文可以在允许的位置从词中断开。
- 键盘和手柄可以直接在按钮之间移动，不需要额外处理。
- 使用 **Carry as** 和 **Accepts**，可以把物品从一处拖到另一处。

%%code 1%%

按钮只需用 `player.button("Resume")` 查找一次。

## 对话

把人物、物品和任务写在一个文本文件里，并以 `story` 类型注册。

%%code 2%%

1. 在 Studio 中选择 **Add dialogue panel**。外观可以修改，但要保留各部分的名称。
2. 给人物添加 **Talker**，并在 **Talk** 中填入 `elder`。

新项目不用写代码就能对话。人物说话时，主角会站着不动。

如果文件有错，游戏启动前就会报告文件名和行号。Studio 里也可以编辑这些文件。

| 行 | 作用 |
| --- | --- |
| `Name: words` | 某人说话。`: words` 是旁白。 |
| `> words`, `> [gold >= 10] words` | 一个回答，以及一个带条件的回答 |
| `if herb, not herbs.done` … `else` | 所有条件都必须成立 |
| `give`, `take`, `set` | 改变物品和数值 |
| `start`, `finish` | 任务。`finish` 收取物品并发放奖励。 |
| `tell open_gate` | 在 `ProjectScene::told` 中调用你的代码 |

## 物品和背包

`Progress` 保存背包、数值、任务和成就。存档时要把它一起保存。

%%code 3%%

**Add bag panel** 会创建一个有 24 格的背包，按 I 打开。拖动可以移动和合并物品。

## 其他语言

你写的原文就是翻译用的键。以 `texts` 类型和 `texts.ko` 这个 id 注册 `{ "Herb": "약초" }`，然后调用 `book.speak("ko")`。没有翻译的句子保持原样。`book.texts().template(&book.story)` 会生成交给译者的文件。

## 成就

%%code 4%%

`progress.new_achievements(&book.story)` 对每个成就只通知一次。之后可以交给 [Game Center 和 Google Play](/guide/scores)。
