# Discord 风格 Telegram 主题

[![check](https://github.com/Ethan2258/telegram-discord-themes/actions/workflows/check.yml/badge.svg)](https://github.com/Ethan2258/telegram-discord-themes/actions/workflows/check.yml)
[![release](https://img.shields.io/github/v/release/Ethan2258/telegram-discord-themes?label=%E6%9C%80%E6%96%B0%E7%89%88%E6%9C%AC)](https://github.com/Ethan2258/telegram-discord-themes/releases/latest)

把 Discord 的两款渐变主题带到 Telegram：**复古雨云 Retro Raincloud**（浅色）和 **黄昏 Dusk**（深色）。
Android、iPhone、电脑三端都有，聊天背景用的是 Telegram 原生的四色动态渐变，跟 Discord 一样会缓缓流动。

[English](#english)

**复古雨云 Retro Raincloud**

![复古雨云：聊天列表、聊天和设置](previews/preview%20Retro%20Raincloud.png)

**黄昏 Dusk**

![黄昏：聊天列表、聊天和设置](previews/preview%20Dusk.png)

<details>
<summary><b>iPhone 和电脑版</b></summary>

![iPhone](previews/preview%20iOS.png)

![电脑版复古雨云](previews/preview%20Retro%20Raincloud%20desktop.png)

![电脑版黄昏](previews/preview%20Dusk%20desktop.png)

</details>

> 预览图是用主题文件里的颜色、照着客户端源码的布局画的示意图，不是真机截图；里面的聊天、名字和消息都是虚构的。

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

**安卓版想更像 Discord？** 可以打开紧凑模式：收到的消息没有气泡，头像、名字和时间排在一行，两款主题都给它配好了颜色。
在「设置」最底部连点两次版本号，再打开 **Compact Mode**。它是 Telegram 藏在调试菜单里的开关，以后的版本可能会挪走。

<img src="previews/compact.png" width="600" alt="紧凑模式，左边是复古雨云，右边是黄昏">

## 设计

![配色](previews/swatch.png)

| | 复古雨云 | 黄昏 |
|---|---|---|
| 强调色 | `#606aa9` 灰蓝紫 | `#7c82b8` 雾紫 |
| 聊天背景（四色动态渐变） | `#bfcdd7` `#c9cadc` `#aec0cc` `#cfd2e1` | `#323c53` `#31374c` `#2d2839` `#2e2d40` |
| 我的消息气泡 | 淡雾紫渐变 `#e0e2f7` → `#d2d6f0`，深色字 | 蓝紫渐变 `#4a5079` → `#3e446a`，白字 |

- **颜色出处**：渐变色标、角度、遮罩不透明度和文字颜色都取自 Discord 客户端 CSS
  （`--bg-gradient-*`、`--custom-theme-background`、`--bg-overlay-*`、文字 token）。
  背景色按 Telegram 动态渐变的四个取色点重新摆放，让复古雨云的对角走向、黄昏的上下走向和 Discord 一致。
- **克制的调色板**：界面颜色都取自一小套设计 token（带色调的中性色阶、强调色阶、红绿橙三组状态色）。
  安卓版每个主题约 120 种颜色，Telegram 自带的默认主题是 398 种。
  群聊昵称、头像、文件类型、代码高亮、统计图表、Premium 渐变也都换成了同一色系的莫兰迪色，没有 Telegram 原版的高饱和蓝绿。
- **深色界面也跟着变**：图片查看器、语音聊天、通话这些 Telegram 永远画成深色的界面，用的是主题自己的深色和强调色。
- **读得清**：正文和说明文字的对比度至少 4.5:1，图标和按钮上的粗体字至少 3:1，几处例外写在下面的「校验」里；照片、贴纸、GIF 上的时间和回复文字保持白色。
  未选中的单选圈、复选框清楚可见；同一个元素在浅色和深色主题里用同一种角色色。

| 聊天细节 | 深色界面 |
|:---:|:---:|
| ![聊天细节](previews/details.png) | ![深色界面](previews/darkui.png) |

![头像、角标、控件、按钮和图表](previews/elements.png)

## 校验

每次提交，GitHub Actions 都会从固定版本的 Telegram 源文件重新生成主题，再用内置校验器（`tg-theme check`）检查：

- **对比度**：每个主题检查 401 组颜色搭配（安卓 268、电脑 74、iPhone 59）。每一组都在客户端源码里核实过确实会画在一起，
  不是按名字猜的；清单和各自的要求在 [`pairs.rs`](generator/src/pairs.rs)。
- **已知的例外**：有几处 Telegram 把同一个颜色用在差别很大的两种底色上，没法两头都顾到。黄昏安卓版主按钮上的白字是 3.7:1；
  复古雨云里，图片查看器弹窗的红色「取消」是 3.1:1，电脑版群通话里链接预览的小字不到 2:1。
- **键名**：每个颜色项都在 Telegram 当前的键表里（Android `ThemeColors.java`、电脑 `colors.palette`），而且一个不漏，
  不会落回 Telegram 的默认颜色。
- **格式**：每一行都能被 Telegram 的解析方式读出来；iPhone 文件的结构和 Telegram-iOS 的主题解码器逐项对过。
- **不像 Telegram 蓝**：三端每个颜色和 Telegram 自己的几种蓝色都要拉开距离（CIELAB 色差 ΔE ≥ 15）。
- **不留原色**：安卓和电脑版里没有哪个鲜艳的颜色还和 Telegram 的默认值几乎一样（ΔE < 3）。
  只有 YouTube 的品牌红和 Telegram Stars 的金色是故意保留的。
- **没有漂移**：仓库里的 `themes/` 必须和生成器的输出一致。

还没有在真机上逐屏核对过。发现哪里不对，欢迎开 issue 附截图。

## 常见问题

**为什么有的地方还是蓝色？**
主题只能改 Telegram 开放出来的颜色，下面这些写死在客户端里，主题管不到：

- 安卓：设置页的彩色图标、图片和快拍编辑器、钱包、一部分礼物；
- iPhone：没设头像的联系人和群、收藏夹的图标、玻璃效果的底色、底部标签栏里没选中的文字。

第三方客户端自己加的界面通常也改不了。除了这些还看到蓝色，欢迎开 issue 附截图，能用主题改的都会改。

## 更新记录

- **v1.1.0**（2026-12-26）：对照三个客户端的源码，核对颜色实际画在什么底色上，改掉了一批看不清的地方。
  - 两款主题：紧凑模式的消息时间、静音聊天和文件夹的未读数、搜索框的提示字更清楚；
  - 复古雨云：iPhone 密码锁界面的白色数字和按钮原来压在浅色底上，几乎看不见，现在换成深色底；
    下拉归档的提示条、红色文字、日期、输入框的提示字、录音试听条也更清楚；
  - 黄昏：未读数、红色按钮（终止会话、转让所有权等）、电脑版的主按钮和文件图标更清楚；
    原来有 6 个安卓颜色和 51 个电脑版颜色没写进主题，显示的是 Telegram 的默认色，现在都补上了；
  - 统计图表、存储空间、Premium 星标、礼物角标、代码块的竖线、「系统版本太旧」提示条换成主题自己的颜色；
  - 默认头像的红、橙、紫、粉调柔和了一些；
  - 预览图按客户端的真实布局重画，新增 iPhone、紧凑模式和控件的图；
  - 自己生成和重画预览都不再需要 Python。
- **v1.0.2**（2026-12-14）：清掉容易被看成 Telegram 默认蓝的颜色。
  - 青色、蓝色的默认头像（没设头像的联系人和群）改成莫兰迪青绿和雾紫蓝，原来青色头像的上半截几乎就是 Telegram 的天蓝；
  - 黄昏的电脑版统计图表原本没写进主题，用的是客户端内置的 Telegram 蓝，现在跟着主题配色；
  - 电脑版设置页的图标底色、Premium 渐变的起点、语音聊天顶栏也一起调整；
  - 预览图里的头像改用主题自己的头像渐变，不再画一个亮蓝色的圆。
- **v1.0.1**（2026-12-09）：预览图里的聊天、名字和消息换成虚构的。主题配色没有变化。
- **v1.0.0**（2026-12-09）：首个版本，三端六个主题文件和下载合集。发布前把三端每个颜色项都核对了一遍：
  - 黄昏主题里贴纸旁的回复、GIF 提示、媒体预览时长原本是近黑色字，几乎看不见，改回白色；
  - 消息里的「拒绝 / 接受」按钮不再用 Telegram 默认的淡黄、淡绿底，改用主题自己的红和绿；
  - 未选中的单选圈和复选框、表情面板图标、播放器时间等提到 3:1 以上，输入框占位文字比正文浅一级；
  - 电脑版的输入框下划线、小关闭叉、滑块轨道，iOS 的占位文字和清除按钮也按同样规则调整。

## 自己生成

生成、校验和打包都由 `generator/` 里的 Rust 命令行工具 `tg-theme` 完成，只需要安装 Rust stable（`cargo`）。
重画预览图另外需要 Chrome 或 Chromium；装了 Roboto、Open Sans、Inter 和 Noto Sans CJK 字体，画出来会更接近真机。

```sh
sh generator/build.sh              # 生成 → 校验 → 写入 themes/ → 打包 zip
sh generator/build.sh --check      # 只生成和校验，并确认 themes/ 是最新的（CI 用这个）
sh generator/build.sh --previews   # 同时重画 previews/（找不到浏览器时，用环境变量 CHROME 指定它的路径）
```

改颜色从 `generator/src/spec.rs` 的 `all_themes()` 开始。想跟上 Telegram 新增的颜色项：

```sh
cargo run --manifest-path generator/Cargo.toml --release -- fetch --latest   # 取上游最新的 Telegram 源文件
sh generator/build.sh                                                        # 重新生成并校验，没问题再更新 generator/src/fetch.rs 里的固定版本
```

发布新版本：推一个 `v*` 标签（如 `v1.2.0`），或者在 Actions → release → Run workflow 里填新的版本号，会自动打包并发布 Release。
用已有的版本号再跑一次，会替换那个版本里的文件。发布后记得在上面的「更新记录」里补一条。

```
themes/        六个主题文件，按 android / ios / desktop 分
previews/      预览图
generator/
  Cargo.toml, Cargo.lock     Rust 工程配置与锁文件（二进制名：tg-theme）
  src/
    main.rs                  命令行入口（fetch / gen / check / package / preview-data）
    spec.rs, color.rs        主题规格、调色板计算、重着色与自由渐变壁纸渲染
    gen.rs, gen_android.rs, gen_desktop.rs, gen_ios.rs   三端主题生成器
    ramps.rs                 设计 token 与 CIELAB 颜色吸附
    fixers.rs, autopair.rs   前景/背景配对与三端对比度自动修复
    pairs.rs                 对比度要求表：哪个颜色画在哪个底色上，至少要多清楚
    check.rs                 全量校验与逐字节 / 壁纸逐像素基准比对
    fetch.rs                 下载固定版本的 Telegram 上游源文件
    package.rs               确定性打包下载用的 zip
  ios_template.tgios-theme   iOS 主题模板
  previews/                  预览图页面（index.html、mock.js、style.css），颜色直接读自生成好的主题文件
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
The previews use the colours in the theme files and follow the layout in the apps' source, but they are drawings, not
screenshots; every chat, name and message in them is made up.

**Install:** send the file to Saved Messages, open it on the device, then tap Apply. Each app has its own format:
`.attheme` for Android, `.tgios-theme` for iOS, `.tdesktop-theme` for Windows, macOS and Linux.
Background only: [Retro Raincloud](https://t.me/bg/bfcdd7~c9cadc~aec0cc~cfd2e1),
[Dusk](https://t.me/bg/323c53~31374c~2d2839~2e2d40).

**Closer to Discord on Android:** compact mode drops the bubbles around incoming messages and puts the avatar, name and time on
one line, and both themes have colours for it. In Settings, tap the version number at the very bottom twice, then turn on
**Compact Mode**. It is a switch in Telegram's debug menu, so a later version may move it.

**Design:** gradient stops, angle, overlay opacities and text colours come from Discord's client CSS. UI colours come from
a small token set: the Android themes use about 120 colours each, against 398 in Telegram's own default. Names, avatars,
code highlighting and charts share one muted family, and the screens Telegram always draws dark (media viewer, voice
chats, calls) follow the theme too.

**Validation:** CI regenerates the themes from pinned Telegram sources and runs `tg-theme check`:

- 401 colour pairs per theme (268 Android, 74 desktop, 59 iOS) meet their contrast target. Each pair was confirmed in the
  app's source, not guessed from names; the list is in [`pairs.rs`](generator/src/pairs.rs). Body and secondary text need
  4.5:1, icons and bold button labels at least 3:1.
- Known exceptions, where Telegram uses one colour on two very different surfaces: white text on Dusk's main Android button is
  3.7:1; in Retro Raincloud the red Cancel in the photo viewer's dialog is 3.1:1, and the small text of link previews inside
  desktop group calls is below 2:1.
- Every key exists in Telegram's current key lists and none is left out, so nothing falls back to a stock colour.
- Every line parses, and the iOS files match the structure of Telegram-iOS's theme decoder.
- No colour comes within ΔE 15 of Telegram's own blues, and on Android and desktop no vivid colour stays within ΔE 3 of its
  stock value. YouTube red and the Telegram Stars gold are kept on purpose.
- `themes/` matches the generator.

Not yet checked screen by screen on real devices.

**Why is something still blue?** Some colours are hard-coded in the apps and out of a theme's reach: on Android the settings
icons, the photo and story editor, the wallet and some gifts; on iPhone the default avatars, the Saved Messages icon, the
glass background and the unselected tab labels. If you see blue anywhere else, please open an issue with a screenshot.

**Changes**

- **v1.1.0** (2026-12-26): colours were checked against the surfaces the apps really draw them on, and a batch of hard-to-read
  spots is fixed. Both themes: compact-mode times, muted and folder counters, search placeholders. Retro Raincloud: the iPhone passcode
  screen, the archive bar, red text, dates and placeholders. Dusk: unread counters, red buttons, desktop main buttons and file
  icons, plus 6 Android and 51 desktop colours that were missing and fell back to Telegram's defaults. Charts, storage usage, the
  Premium star, gift ribbons and code blocks now use the theme's own colours, and some default avatars are softer. The previews
  follow the apps' real layout, and Python is no longer needed.
- **v1.0.2** (2026-12-14): removes colours that read as Telegram's default blue: the cyan and blue default avatars, Dusk's desktop
  statistics charts (left on the client's built-in blue), a desktop settings icon, the start of the Premium gradient and the
  voice-chat bar. The previews draw avatars with the theme's own gradients.
- **v1.0.1** (2026-12-09): replaces the chats in the previews with made-up ones; colours unchanged.
- **v1.0.0** (2026-12-09): first release, after a key-by-key review on all three platforms. Labels next to stickers and GIFs are
  white again in Dusk, accept / decline buttons in messages use the theme's red and green, and placeholders, unchecked controls
  and small icons were made clearly visible.

**Rebuild:** `sh generator/build.sh` needs only a Rust toolchain. Add `--check` to verify without changing `themes/`, or
`--previews` to redraw the previews as well, which needs Chrome or Chromium (set `CHROME` if it is not found). Push a `v*` tag,
or run the release workflow from Actions with a new version, to publish a release; re-running an existing version replaces its
files.

**License:** [MIT](LICENSE). Unofficial; not affiliated with Discord or Telegram.
