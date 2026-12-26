/// iOS `.tgios-theme` 生成器（精确对应 `gen.py` 的 `build_ios`）。
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

use crate::color::{mix, parse_hex_rgb, py_round_u8, rgb_to_f, Rgb, RgbF, BLACK, WHITE};
use crate::fixers::fix_ios;
use crate::ramps::Snapper;
use crate::spec::{fill_for_white, tone_on_out, Palette, ThemeSpec};

fn ios_hex_rgb(rgb: RgbF, alpha: Option<u8>) -> String {
    let r = py_round_u8(rgb[0]);
    let g = py_round_u8(rgb[1]);
    let b = py_round_u8(rgb[2]);
    match alpha {
        Some(a) if a != 255 => format!("{a:02x}{r:02x}{g:02x}{b:02x}"),
        _ => format!("{r:02x}{g:02x}{b:02x}"),
    }
}

fn ios_hex_str(h: &str, alpha: Option<u8>) -> String {
    ios_hex_rgb(rgb_to_f(parse_hex_rgb(h)), alpha)
}

fn format_template(tpl: &str, vars: &HashMap<&str, String>) -> Result<String, String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\{(\w+)\}").unwrap());
    let mut missing: Option<String> = None;
    let rendered = re.replace_all(tpl, |caps: &regex::Captures<'_>| {
        let key = &caps[1];
        if let Some(val) = vars.get(key) {
            val.clone()
        } else {
            missing = Some(key.to_string());
            String::new()
        }
    });
    if let Some(k) = missing {
        return Err(format!("missing iOS template placeholder: {{{k}}}"));
    }
    Ok(rendered.into_owned())
}

pub fn build_ios(
    spec: &ThemeSpec,
    p: &Palette,
    wall4: &[String; 4],
    gen_dir: &Path,
    out_dir: &Path,
    snapper: &mut Snapper,
) -> Result<PathBuf, String> {
    let d = spec.dark;
    let a = spec.brand();
    let base = p.get("list");
    let step = if !d {
        mix(BLACK, base, 0.035)
    } else {
        p.get("step")
    };
    let out_ctl = rgb_to_f(parse_hex_rgb(spec.out_ctl));

    let mut vars: HashMap<&str, String> = HashMap::new();
    vars.insert("name", format!("Discord {}", spec.title));
    vars.insert("basedOn", if d { "night" } else { "day" }.to_string());
    vars.insert("dark", if d { "true" } else { "false" }.to_string());
    vars.insert("statusBar", if d { "white" } else { "black" }.to_string());
    vars.insert("keyboard", if d { "dark" } else { "light" }.to_string());
    vars.insert("bgType", if d { "dark" } else { "light" }.to_string());

    vars.insert("header", ios_hex_rgb(p.get("header"), None));
    vars.insert("normal", ios_hex_rgb(p.get("normal"), None));
    vars.insert("muted", ios_hex_rgb(p.get("muted"), None));
    vars.insert("tertiary", ios_hex_rgb(p.get("tertiary"), None));
    vars.insert("muted_a", ios_hex_rgb(p.get("muted"), Some(0x80)));
    vars.insert("interactive", ios_hex_rgb(p.get("interactive"), None));
    vars.insert("brand", ios_hex_rgb(p.get("brand"), None));
    vars.insert("link", ios_hex_rgb(p.get("link"), None));
    vars.insert("accent", ios_hex_rgb(a, None));
    vars.insert("onAccent", ios_hex_str(spec.on_accent, None));

    let warn_base = rgb_to_f(parse_hex_rgb(if !d { "#e3a23b" } else { "#f0b85c" }));
    vars.insert(
        "warnFill",
        ios_hex_rgb(fill_for_white(warn_base, 3.7), None),
    );
    vars.insert(
        "onlineFill",
        ios_hex_rgb(fill_for_white(p.get("online"), 3.7), None),
    );
    vars.insert(
        "dangerFill",
        ios_hex_rgb(fill_for_white(p.get("danger"), 4.4), None),
    );
    // 压白字的底色、当文字用的红和绿、设置页的卡片
    for (name, token) in [
        ("fill", "fill"),
        ("dangerText", "danger_text"),
        ("onlineText", "online_text"),
        ("faint", "faint"),
        ("card", "card"),
    ] {
        vars.insert(name, ios_hex_rgb(p.get(token), None));
    }
    vars.insert(
        "blocks",
        ios_hex_rgb(if d { p.get("sunken") } else { step }, None),
    );
    vars.insert(
        "modalBlocks",
        ios_hex_rgb(if d { base } else { step }, None),
    );
    vars.insert("modalCard", ios_hex_rgb(p.get("raised"), None));
    vars.insert(
        "dangerOut",
        ios_hex_rgb(tone_on_out(spec, p.get("danger"), 3.0), None),
    );
    vars.insert(
        "onlineOut",
        ios_hex_rgb(tone_on_out(spec, p.get("online"), 3.0), None),
    );
    // 密码锁界面的标题、数字和按钮文字在 Telegram-iOS 里写死为白色（PasscodeEntryControllerNode），
    // 所以浅色主题这里也必须用深底，不能跟着壁纸走
    let pass = if d {
        ["#323c53", "#2d2839", "#4a4e6e"]
    } else {
        ["#5d7396", "#4f578c", "#7480ad"]
    };
    vars.insert("passTop", ios_hex_str(pass[0], None));
    vars.insert("passBottom", ios_hex_str(pass[1], None));
    vars.insert("passButton", ios_hex_str(pass[2], None));
    vars.insert("accentSoft", ios_hex_rgb(mix(a, base, 0.4), None));
    vars.insert("accentFaint", ios_hex_rgb(a, Some(0x2e)));
    vars.insert("online", ios_hex_rgb(p.get("online"), None));
    vars.insert("danger", ios_hex_rgb(p.get("danger"), None));
    vars.insert("muted_badge", ios_hex_rgb(p.get("muted_badge"), None));

    let list_hex = ios_hex_rgb(base, None);
    vars.insert("list", list_hex.clone());
    vars.insert("list_a", ios_hex_rgb(base, Some(0xeb)));
    vars.insert("raised", ios_hex_rgb(p.get("raised"), None));
    vars.insert("raised_a", ios_hex_rgb(p.get("raised"), Some(0xeb)));
    vars.insert(
        "sunken",
        ios_hex_rgb(if !d { step } else { p.get("sunken") }, None),
    );
    vars.insert(
        "step",
        ios_hex_rgb(if !d { step } else { p.get("step") }, None),
    );
    vars.insert("search", ios_hex_rgb(p.get("search"), None));
    vars.insert(
        "pinned",
        ios_hex_rgb(mix(if !d { BLACK } else { WHITE }, base, 0.02), None),
    );
    vars.insert("selection", ios_hex_str(spec.selection, None));
    vars.insert("divider", ios_hex_rgb(p.get("divider"), None));
    vars.insert("sectionSep", ios_hex_rgb(p.get("divider"), None));
    vars.insert(
        "switchFrame",
        ios_hex_rgb(mix(p.get("muted"), base, 0.35), None),
    );
    vars.insert("scroll", ios_hex_rgb(p.get("muted"), Some(0x66)));
    vars.insert("sv0", ios_hex_str(spec.saved_avatar[0], None));
    vars.insert("sv1", ios_hex_str(spec.saved_avatar[1], None));
    vars.insert("ring0", ios_hex_str(spec.story_ring[0], None));
    vars.insert("ring1", ios_hex_str(spec.story_ring[1], None));
    vars.insert("inBubble", ios_hex_rgb(p.get("bubble_in"), None));
    vars.insert("inBubbleSel", ios_hex_rgb(p.get("bubble_in_sel"), None));
    vars.insert("out0", ios_hex_str(spec.out_grad[0], None));
    vars.insert("out1", ios_hex_str(spec.out_grad[1], None));
    vars.insert("out2", ios_hex_str(spec.out_grad[2], None));
    vars.insert("out3", ios_hex_str(spec.out_grad[3], None));
    vars.insert("outSel", ios_hex_rgb(p.get("bubble_out_sel"), None));
    vars.insert("outText", ios_hex_str(spec.out_text, None));
    vars.insert("outText2", ios_hex_str(spec.out_text2, None));
    vars.insert("outCtl", ios_hex_str(spec.out_ctl, None));
    vars.insert("outCtlOn", ios_hex_str(spec.out_ctl_on, None));
    vars.insert(
        "outCtlSoft",
        ios_hex_rgb(mix(out_ctl, p.get("bubble_out"), 0.4), None),
    );
    vars.insert("outFaint", ios_hex_str(spec.out_ctl, Some(0x33)));
    vars.insert("outAccent", ios_hex_str(spec.out_accent, None));
    vars.insert(
        "service",
        ios_hex_rgb(
            [
                p.service[0] as f64,
                p.service[1] as f64,
                p.service[2] as f64,
            ],
            Some(p.service[3]),
        ),
    );
    vars.insert(
        "wallpaper",
        format!(
            "{} motion",
            wall4
                .iter()
                .map(|c| c.trim_start_matches('#').to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join(" ")
        ),
    );

    let tpl = fs::read_to_string(gen_dir.join("ios_template.tgios-theme"))
        .map_err(|e| format!("failed to read ios_template.tgios-theme: {e}"))?;
    let rendered = format_template(&tpl, &vars)?;

    static LINE_RE: OnceLock<Regex> = OnceLock::new();
    static SKIP_PATH_RE: OnceLock<Regex> = OnceLock::new();
    static HEX6_RE: OnceLock<Regex> = OnceLock::new();
    static HEX8_RE: OnceLock<Regex> = OnceLock::new();
    let line_re = LINE_RE.get_or_init(|| Regex::new(r"^(\s*)(\w+):\s*(\S*)$").unwrap());
    let skip_path_re = SKIP_PATH_RE.get_or_init(|| {
        Regex::new(concat!(
            r"(^chart\.|defaultWallpaper|bgList|outgoing\.bubble\.with\w+\.(bg|gradientBg|highlightedBg)$|",
            r"outgoing\.mediaControlInnerBg$|storyUnseen\.|",
            r"passcode|serviceMessage|actionButtonsBg|shareButtonBg|stickerPlaceholder|disclosureActions)"
        ))
        .unwrap()
    });
    let hex6_re = HEX6_RE.get_or_init(|| Regex::new(r"^[0-9a-f]{6}$").unwrap());
    let hex8_re = HEX8_RE.get_or_init(|| Regex::new(r"^[0-9a-f]{8}$").unwrap());

    let mut raw_lines: Vec<String> = rendered.lines().map(ToOwned::to_owned).collect();
    let mut stack: Vec<String> = Vec::new();

    for line in &mut raw_lines {
        let Some(caps) = line_re.captures(line) else {
            continue;
        };
        let depth = caps[1].len() / 2;
        stack.truncate(depth);
        stack.push(caps[2].to_string());
        let kpath = stack.join(".");
        let v = caps[3].to_string();
        if skip_path_re.is_match(&kpath) {
            continue;
        }
        if hex6_re.is_match(&v) {
            let snapped = snapper.snap(parse_hex_rgb(&v));
            let repl = format!("{:02x}{:02x}{:02x}", snapped[0], snapped[1], snapped[2]);
            let pos = line.rfind(&v).unwrap();
            line.replace_range(pos..pos + v.len(), &repl);
        } else if hex8_re.is_match(&v) {
            let snapped = snapper.snap(parse_hex_rgb(&v[2..]));
            let repl = format!(
                "{}{:02x}{:02x}{:02x}",
                &v[..2],
                snapped[0],
                snapped[1],
                snapped[2]
            );
            let pos = line.rfind(&v).unwrap();
            line.replace_range(pos..pos + v.len(), &repl);
        }
    }

    let wall_rgbs: Vec<Rgb> = wall4.iter().map(|s| parse_hex_rgb(s)).collect();
    let joined = format!("{}\n", raw_lines.join("\n"));
    let (final_text, repaired) = fix_ios(&joined, &list_hex, &wall_rgbs, Some(snapper));
    println!(
        "   ios {}: {} contrast repairs {:?}",
        spec.title,
        repaired.len(),
        repaired
    );
    let out_path = out_dir.join(format!("Discord {}.tgios-theme", spec.title));
    fs::write(&out_path, final_text.as_bytes()).map_err(|e| e.to_string())?;
    Ok(out_path)
}
