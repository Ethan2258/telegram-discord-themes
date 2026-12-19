# Discord 风格 Telegram 主题

[![check](https://github.com/Ethan2258/telegram-discord-themes/actions/workflows/check.yml/badge.svg)](https://github.com/Ethan2258/telegram-discord-themes/actions/workflows/check.yml)
[![release](https://img.shields.io/github/v/release/Ethan2258/telegram-discord-themes?label=%E6%9C%80%E6%96%B0%E7%89%88%E6%9C%AC)](https://github.com/Ethan2258/telegram-discord-themes/releases/latest)

把 Discord 的两款渐变主题带到 Telegram：**复古雨云 Retro Raincloud**（浅色）和 **黄昏 Dusk**（深色）。
Android、iOS、电脑三端都有，聊天背景用的是 Telegram 原生的四色动态渐变，跟 Discord 一样会缓缓流动。

[English](#english)

| 复古雨云 Retro Raincloud | 黄昏 Dusk |
|:---:|:---:|
| ![复古雨云](previews/preview%20Retro%20Raincloud.png) | ![黄昏](previews/preview%20Dusk.png) |

> 预览图是按主题颜色绘制的示意图，不是真机截图；里面的聊天、名字和消息都是虚构的。

## 下载

**[⬇ Discord-Telegram-Themes.zip](https://github.com/Ethan2258/telegram-discord-themes/releases/latest/download/Discord-Telegram-Themes.zip)**：两款主题、三个平台，按文件夹分好，附安装说明。
链接总是指向最新版本；历史版本和单独的文件在 [Releases](https://github.com/Ethan2258/telegram-discord-themes/releases)。

也可以只拿自己设备的那个文件：

| 平台 | 复古雨云（浅色） | 黄昏（深色） |
|---|---|---|
| Android | [`Discord Retro Raincloud.attheme`](themes/android/Discord%20Retro%20Raincloud.attheme) | [`Discord Dusk.attheme`](themes/android/Discord%20Dusk.attheme) |
| iPhone / iPad | [`Discord Retro Raincloud.tgios-theme`](themes/ios/Discord%20Retro%20Raincloud.tgios-theme) | [`Discord Dusk.tgios-theme`](themes/ios/Discord%20Dusk.tgios-theme) |
| Windows / macOS / Linux | [`Discord Retro Raincloud.tdesktop-theme`](themes/desktop/Discord%20Retro%20Raincloud.tdesktop-theme) | [`Discord Dusk.tdesktop-theme`](themes/desktop/Discord%20Dusk.tdesktop-theme) |

Telegram 三个客户端的主题格式互不通用，所以每个平台一份。

## 安装

1. 把文件发到 Telegram 的「收藏夹」（Saved Messages）。
2. 在要用的设备上点开文件，确认预览后点「应用」。

六个文件可以一次全发进收藏夹，每台设备点各自格式的那个就行，别的格式在这台设备上不会生效。

**只想换聊天背景？** 直接打开链接：

- 复古雨云：https://t.me/bg/bfcdd7~c9cadc~aec0cc~cfd2e1
- 黄昏：https://t.me/bg/323c53~31374c~2d2839~2e2d40

## 设计

![配色](previews/swatch.png)

| | 复古雨云 | 黄昏 |
|---|---|---|
| 强调色 | `#606aa9` 灰蓝紫 | `#7c82b8` 雾紫 |
| 聊天背景（四色动态渐变） | `#bfcdd7` `#c9cadc` `#aec0cc` `#cfd2e1` | `#323c53` `#31374c` `#2d2839` `#2e2d40` |
| 我的消息气泡 | 淡雾蓝渐变 `#e0e4f7` → `#d2d9f0`，深色字 | 蓝紫渐变 `#4a5079` → `#3e446a`，白字 |

- **颜色出处**：渐变色标、角度、遮罩不透明度和文字颜色都取自 Discord 客户端 CSS
  （`--bg-gradient-*`、`--custom-theme-background`、`--bg-overlay-*`、文字 token）。
  背景色按 Telegram 动态渐变的四个取色点重新摆放，让复古雨云的对角走向、黄昏的上下走向和 Discord 一致。
- **克制的调色板**：界面颜色收敛到一套设计 token（带色调的中性色阶、强调色阶、红绿橙三组状态色），每个主题约 40 种颜色。
  群聊昵称、头像、文件类型、代码高亮、Premium 渐变也都换成了同一色系的莫兰迪色，没有 Telegram 原版的高饱和蓝绿。
- **深色界面也跟着变**：图片查看器、语音聊天、通话这些 Telegram 永远画成深色的界面，用的是主题自己的深色和强调色。
- **读得清**：正文对比度 ≥ 4.5:1，次要文字和图标 ≥ 3:1，三端都逐项检查过；照片、贴纸、GIF 上的时间和回复文字保持白色。
  输入框占位文字比正文浅一级，未选中的单选圈、复选框清楚可见；同一个元素在浅色和深色主题里用同一种角色色。

| 聊天细节 | 深色界面 |
|:---:|:---:|
| ![聊天细节](previews/details.png) | ![深色界面](previews/darkui.png) |

更多：[电脑版复古雨云](previews/preview%20Retro%20Raincloud%20desktop.png) ·
[电脑版黄昏](previews/preview%20Dusk%20desktop.png) · [气泡（浅）](previews/bubbles_light.png) ·
[气泡（深）](previews/bubbles_dark.png) · [徽标与头像圈](previews/circles.png)

## 校验

每次提交，GitHub Actions 都会从固定版本的 Telegram 源文件重新生成主题，再用内置校验器（`tg-theme check`）检查：

- **键名**：每个颜色项都在 Telegram 当前的键表里（Android `ThemeColors.java`、电脑 `colors.palette`），
  没有落回 Telegram 默认蓝色的；iOS 文件的结构和 Telegram-iOS 的主题解码器逐项对过。
- **格式**：每一行都能被 Telegram 的解析方式读出来。
- **对比度**：正文、次要文字、图标分别达标，占位文字、未选中的单选圈 / 复选框、自己消息里的按钮也在内；
  照片、贴纸、GIF 上的文字保持浅色。
- **没有残留**：没有 Telegram 原版的天蓝、绿色（统计图表除外），也没有它默认的淡黄、淡绿底色。
- **不像 Telegram 蓝**：三端每个颜色和 Telegram 自己的几种蓝色都要拉开距离（CIELAB 色差 ΔE ≥ 15），
  电脑版没写进主题、由客户端内置默认值顶上的颜色也算在内。
- **没有漂移**：仓库里的 `themes/` 必须和生成器的输出一致。

还没有在真机上逐屏核对过。发现哪里不对，欢迎开 issue 附截图。

## 更新记录

- **v1.0.2**（2026-12-14）：清掉容易被看成 Telegram 默认蓝的颜色。
  - 青色、蓝色的默认头像（没设头像的联系人和群）改成莫兰迪青绿和雾紫蓝，原来青色头像的上半截几乎就是 Telegram 的天蓝；
  - 黄昏的电脑版统计图表原本没写进主题，用的是客户端内置的 Telegram 蓝，现在跟着主题配色；
  - 电脑版设置页的图标底色、Premium 渐变的起点、语音聊天顶栏也一起调整；
  - 预览图里的头像改用主题自己的头像渐变，不再画一个亮蓝色的圆。
  - 如果还在某个界面看到蓝色，多半是 Telegram 写死在代码里、主题管不到的颜色（第三方客户端自己加的界面也常这样）。
    欢迎开 issue 附截图，能用主题改的都会改。
- **v1.0.1**（2026-12-09）：预览图里的聊天、名字和消息换成虚构的。主题配色没有变化。
- **v1.0.0**（2026-12-09）：首个版本，三端六个主题文件和下载合集。发布前把三端每个颜色项都核对了一遍：
  - 黄昏主题里贴纸旁的回复、GIF 提示、媒体预览时长原本是近黑色字，几乎看不见，改回白色；
  - 消息里的「拒绝 / 接受」按钮不再用 Telegram 默认的淡黄、淡绿底，改用主题自己的红和绿；
  - 未选中的单选圈和复选框、表情面板图标、播放器时间等提到 3:1 以上，输入框占位文字比正文浅一级；
  - 电脑版的输入框下划线、小关闭叉、滑块轨道，iOS 的占位文字和清除按钮也按同样规则调整。

## 自己生成

主题编译、对比度修复、全量校验、4 点自由渐变壁纸渲染与压缩打包均由 `generator/` 下的纯 Rust CLI（`tg-theme`）完成，只需安装 Rust stable 工具链（`cargo`），无需任何 Python 依赖。
仅当需要额外重绘 `previews/` 离线示意图时，才需安装 Python 3.10+、numpy、Pillow 与文泉驿正黑 / DejaVu Sans / Noto Color Emoji 字体（Debian / Ubuntu：`fonts-wqy-zenhei fonts-dejavu-core fonts-noto-color-emoji`）。

```sh
sh generator/build.sh              # 生成 → 校验 → 写入 themes/ → 打包 zip
sh generator/build.sh --check      # 只生成和校验，并确认 themes/ 是最新的（CI 用这个）
sh generator/build.sh --previews   # 同时通过 generator/previews/*.py 重绘预览图并写入 previews/
```

改颜色从 `generator/src/spec.rs` 顶部的 `all_themes()` 开始。想跟上 Telegram 新增的颜色项：

```sh
cargo run --manifest-path generator/Cargo.toml --release -- fetch --latest   # 取上游最新的 Telegram 源文件
sh generator/build.sh                                                        # 重新生成并校验，没问题再更新 generator/src/fetch.rs 里的固定版本
```

发布新版本：推一个 `v*` 标签（如 `v1.1.0`），或者在 Actions → release → Run workflow 里填新的版本号，会自动打包并发布 Release。
用已有的版本号再跑一次，会替换那个版本里的文件。发布后记得在上面的「更新记录」里补一条。

```
themes/        六个主题文件，按 android / ios / desktop 分
previews/      预览图
generator/
  Cargo.toml, Cargo.lock     Rust 工程配置与锁文件（二进制名：tg-theme）
  src/
    main.rs                  命令行入口（fetch / gen / check / package）
    spec.rs, color.rs        主题规格、调色板计算、重着色与自由渐变壁纸渲染
    gen.rs, gen_android.rs, gen_desktop.rs, gen_ios.rs   三端主题生成器
    ramps.rs                 设计 token 与 CIELAB 颜色吸附
    fixers.rs, autopair.rs   前景/背景配对与三端对比度自动修复
    check.rs                 全量校验与逐字节 / 壁纸逐像素基准比对
    fetch.rs                 下载固定版本的 Telegram 上游源文件
    package.rs               确定性打包下载用的 zip
  ios_template.tgios-theme   iOS 主题模板
  previews/                  可选离线预览图渲染脚本（preview.py、details.py、darkui.py 等）
  build.sh                   一条命令跑完以上流程
```

## 许可

[MIT](LICENSE)。非官方作品，与 Discord、Telegram 无关；Discord 是 Discord Inc. 的商标。

---

## English

Discord's **Retro Raincloud** (light) and **Dusk** (dark) gradient themes for Telegram on Android, iOS and
desktop, with Telegram's native animated 4-colour chat background.

**Download:** [Discord-Telegram-Themes.zip](https://github.com/Ethan2258/telegram-discord-themes/releases/latest/download/Discord-Telegram-Themes.zip)
(both themes, all three platforms, with an install guide; always the latest version), or a single file from
[`themes/`](themes). Older versions are on the [Releases](https://github.com/Ethan2258/telegram-discord-themes/releases) page.
The previews are drawn from the theme colours, not screenshots; every chat, name and message in them is made up.

**Install:** send the file to Saved Messages, open it on the device, then tap Apply. Each app has its own format:
`.attheme` for Android, `.tgios-theme` for iOS, `.tdesktop-theme` for Windows, macOS and Linux.
Background only: [Retro Raincloud](https://t.me/bg/bfcdd7~c9cadc~aec0cc~cfd2e1),
[Dusk](https://t.me/bg/323c53~31374c~2d2839~2e2d40).

**Design:** gradient stops, angle, overlay opacities and text colours come from Discord's client CSS. UI colours snap to
a small token set (about 40 per theme), identity colours such as names, avatars and code highlighting use one muted
family, and the screens Telegram always draws dark (media viewer, voice chats, calls) follow the theme too.

**Validation:** CI regenerates the themes from pinned Telegram sources and runs `tg-theme check`: every key exists in
Telegram's current key lists and none falls back to a stock colour, every line parses, body text reaches 4.5:1 and
secondary text and icons 3:1 (placeholders, unchecked radio buttons and checkboxes and in-message buttons included),
labels over photos, stickers and GIFs stay light, no stock Telegram blue, green or pale default tint is left, no colour
comes within ΔE 15 of Telegram's own blues (desktop keys left on built-in defaults included), and
`themes/` matches the generator.
The iOS files were checked against Telegram-iOS's theme decoder. Not yet checked screen by screen on real devices.

**Changes:** v1.0.2 (2026-12-14) removes colours that read as Telegram's default blue: the cyan and blue default
avatars, Dusk's desktop statistics charts (left on the client's built-in blue), a desktop settings icon, the start of the
Premium gradient and the voice-chat bar; the previews draw avatars with the theme's own gradients. Blue that remains on
some screen is most likely hard-coded by Telegram (or by a third-party client) and out of a theme's reach; issues with a
screenshot are welcome.
v1.0.1 (2026-12-09) replaces the chats in the previews with made-up ones; colours unchanged.
v1.0.0 (2026-12-09) is the first release, after a key-by-key review on all three platforms: labels next to stickers and
GIFs are white again in Dusk, accept / decline buttons in messages use the theme's red and green, and placeholders,
unchecked controls and small icons were made clearly visible.

**Rebuild:** `sh generator/build.sh` (requires a Rust toolchain; pass `--check` to verify only, or `--previews` with Python + numpy + Pillow + fonts to redraw the mockup PNGs). Push a `v*` tag, or run the release workflow from Actions with a new version, to publish a
release; re-running an existing version replaces its files.

**License:** [MIT](LICENSE). Unofficial; not affiliated with Discord or Telegram.
