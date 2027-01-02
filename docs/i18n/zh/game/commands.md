<!-- english: 54981f272333 -->
# 命令

所有命令都以 `rnkit game` 开头。在项目文件夹内会使用当前项目，否则请传入 `--project PATH`。加上 `--help` 可以查看全部选项。

| 命令 | 作用 |
| --- | --- |
| `init NAME` | 创建项目。`--dimension 3d`、`--player`、`--touch`、`--tiles`、`--landscape`、`--multiplayer`、`--hz 120` |
| `add` | 把引擎添加到应用 |
| `run` | 运行已保存的场景。`--pair` 会打开两名玩家和一台服务器。 |
| `studio` | 打开编辑器。`--with-game` 包含你的 Rust 代码，`--check` 不开窗口检查场景。 |
| `level NAME` | 添加场景。`--from main` 复制一个场景，不写名称则列出全部。 |
| `test` | 运行测试。`--input-script FILE` 播放录制的输入。 |
| `doctor` | 找出缺少或有误的内容。`--target android`、`--json` |
| `build` | 生成应用。`--target macos`、`windows`、`ios`、`ios-sim`、`android` |
| `profile` | 测量每一帧 |
| `report` | 显示并比较测量结果 |
| `server` | 启动多人联机项目的服务器 |
| `sync` | 修改 `Cargo.toml` 后更新 `Cargo.lock` |
| `import` | 读取 Tiled 或 LDtk 的地图 |
| `tiles` | 把大型瓦片图层写成可以分块读取的文件 |

## 工具

编辑器和打包工具是独立的程序。第一个需要它们的命令会从 crates.io 安装到 `~/.rnkit/tools`。每个 `rnkit` 版本都有自己的一份，所以旧项目可以继续使用。设置 `RNKIT_HOME` 可以把它们放在别处。

## 更新

%%code 1%%

然后把 `Cargo.toml` 中 `rnkit-game` 的版本改成相同的版本号，再运行 `rnkit game sync` 和 `rnkit game test`。
