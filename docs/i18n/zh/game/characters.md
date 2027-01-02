<!-- english: 7a4db8cfcad3 -->
# 角色与操作

选择 **Create → Add player and floor**，或者从 `rnkit game init --player` 开始。要把图片或模型变成玩家，选中它，再选择 **Make player from selection**。

| 模式 | 适用于 |
| --- | --- |
| Platformer | 横版视角，能跑、跳和冲刺。 |
| Top-down | 俯视角，八个方向，没有重力 |
| Walker | 3D，支持背后视角、固定侧面视角和第一人称 |

## 调出好手感

| 设置 | 作用 |
| --- | --- |
| Speed、Acceleration | 移动速度，以及加速到该速度的快慢 |
| Jump height、Time to apex | 跳跃高度和到达最高点的时间，重力由两者算出 |
| Coyote time | 刚离开边缘后的短时间内仍可以起跳 |
| Jump buffer | 落地前不久按下的跳跃也有效 |
| Air jumps、Dash speed | 空中跳跃次数和冲刺速度，设为零即关闭 |
| Step height、Max slope | 能走上多高的台阶和多陡的斜坡 |
| Camera lag、Yaw、Pitch、Distance | 相机如何跟随 |
| View、Look speed | `first_person` 是第一人称视角。用鼠标、右摇杆或拖动来转动。 |

梯子、移动平台、水和水流都不用写代码就能工作。到了深水里，3D 角色会游泳。

## 用代码读取和控制

%%code 1%%

如果角色由你的规则控制，把 **Control** 设为 **Game code**。

## 键盘、手柄和触屏

| | 键盘 | 手柄 |
| --- | --- | --- |
| 移动 | W A S D、方向键 | 左摇杆 |
| 视角 | 鼠标 | 右摇杆 |
| `Action::JUMP` | 空格键 | 下方按键 |
| `Action::ATTACK` | J、鼠标左键 | 左侧按键 |
| `Action::DODGE` | 左 Shift | 右侧按键 |
| `Action::INTERACT` | E | 上方按键 |
| `Action::GUARD` | L | 左肩键 |
| `Action::AIM` | Q、鼠标右键 | 右肩键 |
| `Action::MENU` | Escape | Start |
| `Action::INVENTORY` | I | Select |

`Action::new(slot)` 可以创建更多动作。`ActionMap` 用来改变按键对应的动作。

%%code 2%%

面向手机时，选择 **Create → Add touch controls**。摇杆和按钮就是普通的界面元素：可以移动、改颜色，并在手机屏幕比例下检查效果。支持两个拇指同时操作。

## 振动

`ctx.feel(Feel::Heavy)` 会让手机振动，正在使用手柄时手柄也会振动。可用的有 `Select`、`Light`、`Medium`、`Heavy` 和 `Success`。每个按钮都可以在 **Vibration** 下设置自己的振动。

## 汽车

给一个汽车大小的刚体添加 **Vehicle**。名称为 `Wheel 1` 到 `Wheel 4` 的四个子对象就是车轮，会滚动和转向。**Drive**、**Top speed**、**Grip** 和 **Spring travel** 决定它的驱动、最高速度、抓地力和悬挂行程。跳跃键是手刹。

%%code 3%%
