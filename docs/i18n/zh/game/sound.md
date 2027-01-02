<!-- english: f70e2170606b -->
# 声音

在 `assets.json` 中以 `audio` 类型注册一个 WAV 或 Ogg Vorbis 文件。选中一个对象，在 **Project** 中选择声音，然后按 **Assign**。瀑布声或音乐这样设置就够了。

## 在代码中使用

%%code 1%%

声音分为五组：`Music`、`Effects`、`Voice`、`Ambience` 和 `Ui`。每组的音量可以单独调节，适合放进选项菜单。最多同时播放 32 个声音，超出时优先保留重要的和响亮的。

## 位置

有位置的声音会随距离减弱，并从相应的方向传来。把 **Audio listener** 放在相机或主角身上。

| 添加 | 适用于 |
| --- | --- |
| Reverb zone | 大厅、洞穴。**Decay** 是回声消失所需的时间。 |
| Sound zone，High cut 500 | 水下 |
| Sound zone，Low cut 400 和 High cut 3000 | 收音机、电话 |
| Sound zone，播放 `voice` 时 Quieter by 0.6 | 有人说话时，音乐自动变轻 |

隔着墙，声音会变闷。中间隔着什么，由你的游戏来判断：

%%code 2%%

## 节奏游戏

`SongClock` 跟随实际听到的声音，而不是电脑的时钟。`Lane` 判定一次按键。

%%code 3%%

请让玩家自己设置耳机的延迟。
