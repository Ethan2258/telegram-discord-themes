/// 主生成编排器：构建两款主题的三端产物与 `palette.json`（对应 `gen.py` `main()`）。
use std::fs;
use std::path::Path;

use indexmap::IndexMap;
use serde_json::{json, Value};

use crate::gen_android::build_android;
use crate::gen_desktop::build_desktop;
use crate::gen_ios::build_ios;
use crate::ramps::Snapper;
use crate::spec::{all_themes, build_palette, ColorVal};

pub fn run_gen(gen_dir: &Path, upstream_dir: &Path, out_dir: &Path) -> Result<(), String> {
    if !upstream_dir.join("ThemeColors.java").is_file() {
        return Err("Telegram sources missing: run `tg-theme fetch` first.".to_string());
    }
    fs::create_dir_all(out_dir).map_err(|e| format!("failed to create out dir: {e}"))?;

    let mut summary: IndexMap<String, Value> = IndexMap::new();

    for spec in all_themes() {
        let wall4 = spec.wall4();
        let p = build_palette(&spec);
        let tones_vals: Vec<&'static str> = spec.tones.iter().map(|&(_, v)| v).collect();
        let names_vals: Vec<&'static str> = spec.names.iter().map(|&(_, v)| v).collect();
        let snap_spec = spec.to_snap_spec(&tones_vals, &names_vals);

        let mut snapper_a = Snapper::new(&snap_spec);
        let (a_path, a_count) =
            build_android(&spec, &p, &wall4, upstream_dir, out_dir, &mut snapper_a)?;

        let mut snapper_d = Snapper::new(&snap_spec);
        let (d_path, d_count) =
            build_desktop(&spec, &p, &wall4, upstream_dir, out_dir, &mut snapper_d)?;

        let mut snapper_i = Snapper::new(&snap_spec);
        build_ios(&spec, &p, &wall4, gen_dir, out_dir, &mut snapper_i)?;

        // 写出 palette.json 供离线示意图脚本读取
        let mut p_json: IndexMap<String, Value> = IndexMap::new();
        for (k, &rgb) in &p.rgb {
            p_json.insert(k.clone(), Value::String(ColorVal::rgb(rgb).to_tdesk_hex()));
        }
        p_json.insert(
            "sel_overlay".into(),
            Value::String(ColorVal::from_rgba_u8(p.sel_overlay).to_tdesk_hex()),
        );
        p_json.insert(
            "service".into(),
            Value::String(ColorVal::from_rgba_u8(p.service).to_tdesk_hex()),
        );
        p_json.insert("wall4".into(), json!(wall4));
        p_json.insert("out_grad".into(), json!(spec.out_grad));
        p_json.insert("accent".into(), json!(spec.accent));
        p_json.insert("title_color".into(), json!(spec.title_color));
        p_json.insert("on_accent".into(), json!(spec.on_accent));
        p_json.insert("out_accent".into(), json!(spec.out_accent));
        p_json.insert("out_text2".into(), json!(spec.out_text2));
        p_json.insert("saved_avatar".into(), json!(spec.saved_avatar));
        p_json.insert("accent_dark".into(), json!(spec.accent_dark));
        let names_map: IndexMap<&str, &str> = spec.names.into_iter().collect();
        let tones_map: IndexMap<&str, &str> = spec.tones.into_iter().collect();
        p_json.insert("names".into(), json!(names_map));
        p_json.insert("dark".into(), json!(spec.dark));
        p_json.insert("tones".into(), json!(tones_map));
        p_json.insert("out_text".into(), json!(spec.out_text));
        p_json.insert("out_ctl".into(), json!(spec.out_ctl));
        p_json.insert("out_ctl_on".into(), json!(spec.out_ctl_on));
        let bg_link = format!(
            "https://t.me/bg/{}",
            wall4
                .iter()
                .map(|c| c.trim_start_matches('#').to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join("~")
        );
        p_json.insert("bg_link".into(), json!(bg_link));

        summary.insert(
            spec.key.to_string(),
            json!({
                "android": a_path.file_name().unwrap().to_string_lossy(),
                "desktop": d_path.file_name().unwrap().to_string_lossy(),
                "P": p_json,
            }),
        );
        println!(
            "{}: {a_count} Android keys, {d_count} desktop keys -> {}",
            spec.title,
            out_dir.display()
        );
    }

    let json_text = serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("palette.json"), json_text.as_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}
