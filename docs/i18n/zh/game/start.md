<!-- english: 047db96bfa63 -->
# 第一个游戏

先准备好 Rust 1.97.1 或更高版本。Mac 上还要安装 Xcode，Windows 上还要安装 Visual Studio 的 C++ 生成工具。

%%code 1%%

第一次运行要编译引擎，得等几分钟，以后就只编译你自己的代码了。窗口打开后，你会看到一块地面和一个角色：W、A、S、D 行走，空格键跳跃。

## 选择模板

| 命令 | 内容 |
| --- | --- |
| `rnkit game init walk --dimension 3d --player` | 一个角色、一块地面和一台跟随的相机 |
| `rnkit game init walk --dimension 3d --player --landscape` | 同上，另有山丘、草地和湖泊 |
| `rnkit game init hop --player` | 横版视角，角色能跑、跳和冲刺 |
| `rnkit game init hop --player --tiles` | 同上，地面由你绘制的瓦片组成 |
| `rnkit game init room --multiplayer` | 两名玩家、共享的规则和一台服务器 |
| `rnkit game init empty` | 只有一个形状，其余全由你决定 |

`--player` 可以再配上 `--touch`，在屏幕上显示摇杆和按钮。规则默认每秒计算 60 次，加上 `--hz 120` 就是 120 次。

## 动手改一改

用引擎自带的编辑器 Studio 打开场景。第一次使用时，它会自动安装。

%%code 2%%

1. 在左侧列表中选中 **Player**。
2. 在右侧修改 **Jump height**（跳跃高度），然后按回车。
3. 点击 **Run game**。修改还没保存，但在游戏里已经生效了。
4. 点击 **Stop game** 停止游戏，满意的话再点击 **Save** 保存。

`--with-game` 会编译并运行项目的 Rust 代码。打开来历不明的项目时，不要加这个选项。

## 添加一条规则

规则写在 `src/lib.rs` 里。游戏时钟每走一步，就会调用一次 `ProjectScene::update`。下面这段代码的效果是：角色站上踏板，门就会打开：

%%code 3%%

踏板是一个 **Rigid body**（刚体），设为 **Fixed**（固定）并开启 **Sensor**（只感应，不阻挡）。门上有一个让它上移的 **Tween**，并且关闭了 **Start playing**。

对象只需在场景开始时按名称查找一次，把结果保存下来：

%%code 4%%

## 运行测试

%%code 5%%

测试时不会打开窗口。新项目自带一个测试，让场景运行一秒钟。用 `--player` 创建的项目还多一个测试，让角色行走、转身并跳两次。

## 打包分享

%%code 6%%

命令会显示应用的保存位置。手机平台、图标和上架商店的说明，见[发布游戏](./release.md)。

## 遇到问题时

%%code 7%%

`FIX` 会告诉你该改哪个文件、怎么改。`NOTE` 是可选的建议。
