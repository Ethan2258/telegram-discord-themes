//! 打包下载合集 `Discord-Telegram-Themes.zip`（固定时间戳，确定性构建）。
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

const ROOT: &str = "Discord Telegram Themes";
const LAYOUT: &[(&str, &str, &str)] = &[
    ("Android", "android", "attheme"),
    ("iOS", "ios", "tgios-theme"),
    ("Desktop", "desktop", "tdesktop-theme"),
];
const THEMES: &[&str] = &["Retro Raincloud", "Dusk"];
const PREVIEWS: &[&str] = &[
    "preview Retro Raincloud.png",
    "preview Dusk.png",
    "preview iOS.png",
    "preview Retro Raincloud desktop.png",
    "preview Dusk desktop.png",
];

const GUIDE: &str = "Discord 风格 Telegram 主题
================================

两款主题：复古雨云 Retro Raincloud（浅色）、黄昏 Dusk（深色）。
Telegram 每个客户端的主题格式不同，按设备选对应文件夹里的文件：

  Android/   安卓手机、平板          .attheme
  iOS/       iPhone、iPad            .tgios-theme
  Desktop/   Windows、macOS、Linux   .tdesktop-theme

安装
  1. 把文件发到 Telegram 的「收藏夹」（Saved Messages）。
  2. 在这台设备上点开文件，再点「应用」。
  也可以把六个文件全发到收藏夹，每台设备点各自格式的那个。

只想换聊天背景（四色动态渐变）
  复古雨云: https://t.me/bg/bfcdd7~c9cadc~aec0cc~cfd2e1
  黄昏:     https://t.me/bg/323c53~31374c~2d2839~2e2d40

预览图在 Previews/ 里（用主题文件里的颜色画的示意图，不是真机截图）。
非官方作品，与 Discord、Telegram 无关。


Discord-style Telegram themes
=============================

Retro Raincloud (light) and Dusk (dark). Each Telegram app has its own theme format:

  Android/   Android phones and tablets   .attheme
  iOS/       iPhone and iPad              .tgios-theme
  Desktop/   Windows, macOS, Linux        .tdesktop-theme

Install: send the file to Saved Messages, open it on that device, then tap Apply.
Background only: use the two t.me/bg links above. Previews/ has mock-ups, not screenshots. Unofficial.
";

pub fn run_package(repo_dir: &Path, themes_dir: &Path, zip_path: &Path) -> Result<(), String> {
    if let Some(parent) = zip_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create zip dir: {e}"))?;
    }
    let file = File::create(zip_path).map_err(|e| format!("failed to create zip: {e}"))?;
    let mut z = ZipWriter::new(file);
    let stamp = DateTime::from_date_and_time(2024, 1, 1, 0, 0, 0).expect("valid fixed timestamp");
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(stamp)
        .unix_permissions(0o644);

    z.start_file(format!("{ROOT}/README.txt"), opts)
        .map_err(|e| e.to_string())?;
    z.write_all(GUIDE.replace('\n', "\r\n").as_bytes())
        .map_err(|e| e.to_string())?;

    for (folder, src, ext) in LAYOUT {
        for t in THEMES {
            let name = format!("Discord {t}.{ext}");
            let data = fs::read(themes_dir.join(src).join(&name))
                .map_err(|e| format!("missing theme {src}/{name}: {e}"))?;
            z.start_file(format!("{ROOT}/{folder}/{name}"), opts)
                .map_err(|e| e.to_string())?;
            z.write_all(&data).map_err(|e| e.to_string())?;
        }
    }

    for p in PREVIEWS {
        let preview_path = repo_dir.join("previews").join(p);
        if preview_path.is_file() {
            let data = fs::read(&preview_path).map_err(|e| e.to_string())?;
            z.start_file(format!("{ROOT}/Previews/{p}"), opts)
                .map_err(|e| e.to_string())?;
            z.write_all(&data).map_err(|e| e.to_string())?;
        }
    }

    z.finish().map_err(|e| e.to_string())?;
    println!("packaged {}", zip_path.display());
    Ok(())
}
