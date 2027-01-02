<!-- english: 298fe8d6a130 -->
# 敌人与寻路

## 巡逻

选择 **Create → Add patrol**。场景中的数字是巡逻点，可以拖动，需要停留的地方设置 **Wait**。设置 **Target** 之后，对象会发现目标、追赶并攻击。

要绕开墙壁，在 2D 中选择 **Avoid tile walls**，在 3D 中添加 **Floor navigation** 并选择地面。在 3D 中，路线可以经过楼梯、斜坡，也可以跨越楼层。**Navigation link** 可以加入一处跳跃、一架梯子或一扇能上锁的门。

![Studio 中绘制出的绕过瓦片墙的路线](/game/studio-tile-route.webp)

## 用几行文字编写 AI 行为

给有巡逻路线的对象添加 **Brain**。

%%code 1%%

每一步，它都会从上往下找出第一个符合条件的行来执行。`distance` 是到目标的路程，`home` 是到出发点的路程。其他值都由你决定：

%%code 2%%

| 行 | 作用 |
| --- | --- |
| `first`, `repeat 3`, `within 2` | 采用第一个成功的、重复三次、两秒后放弃 |
| `patrol`, `stand`, `return` | 沿巡逻点行走、站立、返回 |
| `chase 1.5`, `flee 8` | 靠近目标，或远离目标 |
| `wait 0.8`, `play attack` | 等待、通知动画器 |
| `set anger 1`, `say hit`, `ask gate` | 保存一个值、通知游戏、等待游戏的回答 |

![Studio 中一名守卫的行为脚本](/game/studio-brain.webp)

游戏运行时，Studio 会标出正在执行的那一行。

## 大量单位

对于策略游戏，`ai::crowd` 可以框选单位，为每个单位在目标处分配位置，并让它们在行走时互不重叠。

%%code 3%%

## 用种子生成关卡

%%code 4%%

只要种子相同，在任何设备上生成的地牢都一样。所有可通行的格子互相连通，`start` 和 `end` 相距很远。`Plan::caves` 生成洞穴。`Dice` 还可以用 `weighted` 抽取奖励，并且可以存档。
