# SFH-Bevy

非官方 Rust / Bevy 0.15.3 横版射击项目。这里发布的是可阅读、修改和检查的源码。GitHub 的 Download ZIP 只包含项目文件，目前没有可玩的公开发行包。

## 阅读代码

- src/main.rs 和 src/menu.rs 负责启动、菜单与对局配置。
- src/battle.rs、src/nav.rs 和 src/combat.rs 负责对局、机器人寻路与武器逻辑。
- src/world.rs、src/deploy.rs 和 src/motion.rs 处理地图碰撞、部署与场景运动。
- src/mix.rs 管理音效优先级、过期时间和并发上限。
- src/rig.rs、src/doll.rs 和 src/events.rs 处理角色动画、物理与战斗反馈。

## 检查源码

安装稳定版 Rust、Python 3.10+ 和 Bevy 所需的平台开发依赖。在仓库根目录执行

    python check_source.py

脚本在临时副本中生成空白测试数据，执行 cargo check --tests --locked。初次使用 Cargo 会下载依赖。此命令检查代码和测试能否编译，不运行游戏或测试，也不会写入本地素材目录。

## 完整构建所需的本地输入

直接运行 cargo build 需要另行准备以下兼容数据。仓库没有包含原版游戏、素材包或完整的数据生成流程。

- src 下的 catalog.rs、nodes.rs、optics.rs、sound_bank.rs、stages.rs、supply_data.rs、weapon_frames.rs。类型和数组长度可参考 check_source.py。
- assets 下的 poses.bin、weapon_speed.csv、weapons.csv、movement.txt，以及 world 下的碰撞掩码和导航数据。
- 运行时还需要图片、字体和音频。package_windows.py 列出本地 Windows 打包所用的目录及文件。只对你有权使用的数据执行打包。

本项目与 Sky9 Games 无隶属关系。MIT 许可仅适用于本项目的原创代码。原游戏、品牌、第三方素材与依赖的权利归各自权利人所有。
