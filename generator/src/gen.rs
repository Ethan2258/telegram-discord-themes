//! 主生成编排器：构建两款主题的三端产物。
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use indexmap::IndexMap;
use serde_json::{json, Value};
use zip::ZipArchive;

use crate::gen_android::build_android;
use crate::gen_desktop::build_desktop;
use crate::gen_ios::build_ios;
use crate::ramps::Snapper;
use crate::spec::{all_themes, build_palette};

pub fn run_gen(gen_dir: &Path, upstream_dir: &Path, out_dir: &Path) -> Result<(), String> {
    if !upstream_dir.join("ThemeColors.java").is_file() {
        return Err("Telegram sources missing: run `tg-theme fetch` first.".to_string());
    }
    fs::create_dir_all(out_dir).map_err(|e| format!("failed to create out dir: {e}"))?;

    for spec in all_themes() {
        let wall4 = spec.wall4();
        let p = build_palette(&spec);
        let tones_vals: Vec<&'static str> = spec.tones.iter().map(|&(_, v)| v).collect();
        let names_vals: Vec<&'static str> = spec.names.iter().map(|&(_, v)| v).collect();
        let snap_spec = spec.to_snap_spec(&tones_vals, &names_vals);

        let mut snapper_a = Snapper::new(&snap_spec);
        let (_, a_count) = build_android(&spec, &p, &wall4, upstream_dir, out_dir, &mut snapper_a)?;

        let mut snapper_d = Snapper::new(&snap_spec);
        let (_, d_count) = build_desktop(&spec, &p, &wall4, upstream_dir, out_dir, &mut snapper_d)?;

        let mut snapper_i = Snapper::new(&snap_spec);
        build_ios(&spec, &p, &wall4, gen_dir, out_dir, &mut snapper_i)?;

        println!(
            "{}: {a_count} Android keys, {d_count} desktop keys -> {}",
            spec.title,
            out_dir.display()
        );
    }
    Ok(())
}

/// 把三端成品主题的内容写进 `themes.js`，预览页（`previews/index.html`）直接读它画图，
/// 所以预览里的每个颜色都是主题文件里真实的颜色。
pub fn write_preview_data(theme_dir: &Path) -> Result<(), String> {
    let read = |name: String| {
        fs::read_to_string(theme_dir.join(&name)).map_err(|e| format!("failed to read {name}: {e}"))
    };
    let mut themes: IndexMap<&str, Value> = IndexMap::new();
    for spec in all_themes() {
        let name = format!("Discord {}", spec.title);
        let size = |ext: &str| {
            let file = format!("{name}.{ext}");
            fs::metadata(theme_dir.join(&file))
                .map(|m| m.len())
                .map_err(|e| format!("failed to read {file}: {e}"))
        };
        let mut desktop = String::new();
        File::open(theme_dir.join(format!("{name}.tdesktop-theme")))
            .map_err(|e| e.to_string())
            .and_then(|f| ZipArchive::new(f).map_err(|e| e.to_string()))
            .and_then(|mut z| {
                z.by_name("colors.tdesktop-theme")
                    .map_err(|e| e.to_string())?
                    .read_to_string(&mut desktop)
                    .map_err(|e| e.to_string())
            })
            .map_err(|e| format!("failed to read {name}.tdesktop-theme: {e}"))?;
        themes.insert(
            spec.key,
            json!({
                "dark": spec.dark,
                "android": read(format!("{name}.attheme"))?,
                "ios": read(format!("{name}.tgios-theme"))?,
                "desktop": desktop,
                "bytes": {
                    "android": size("attheme")?,
                    "ios": size("tgios-theme")?,
                    "desktop": size("tdesktop-theme")?,
                },
            }),
        );
    }
    let text = serde_json::to_string(&themes).map_err(|e| e.to_string())?;
    fs::write(
        theme_dir.join("themes.js"),
        format!("window.THEMES = {text};\n"),
    )
    .map_err(|e| e.to_string())
}
