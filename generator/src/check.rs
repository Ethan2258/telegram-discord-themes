/// 全量主题校验器：覆盖键名、格式、WCAG 对比度、媒体暗底、Telegram 默认蓝 ΔE≥15、
/// 残留原色检查及 `--same-as` 逐字节 + 壁纸逐像素基准比对（精确对应 `check.py`）。
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;
use zip::ZipArchive;

use crate::color::{
    contrast_f, lum_u8, over_rgba_f, parse_hex_rgb, rgb_to_f, rgb_to_hls, Rgb, Rgba,
};
use crate::fixers::ios_rgba;
use crate::ramps::de;

const THEMES: &[&str] = &["Retro Raincloud", "Dusk"];
const BLUE_DE: f64 = 15.0;

const TELEGRAM_BLUES_HEX: &[&str] = &[
    "229af0", "298acf", "3e88f7", "4fa9f0", "50a8eb", "2f8cd8", "40a7e3", "168acd", "2ea6ff",
    "4e9ad4", "3a8ad5", "007aff", "0088ff", "5eb5f7", "64b5ef", "59a4e3", "39a4f5", "327fe5",
    "58a8ed",
];

fn telegram_blues() -> &'static [Rgb] {
    static BLUES: OnceLock<Vec<Rgb>> = OnceLock::new();
    BLUES.get_or_init(|| {
        TELEGRAM_BLUES_HEX
            .iter()
            .map(|h| parse_hex_rgb(h))
            .collect()
    })
}

fn is_telegram_blue(c: Rgba) -> bool {
    c[3] > 0x60
        && telegram_blues()
            .iter()
            .map(|&b| de([c[0], c[1], c[2]], b))
            .fold(f64::INFINITY, f64::min)
            < BLUE_DE
}

fn is_stock(c: Rgba) -> bool {
    let (h, l, s) = rgb_to_hls(
        c[0] as f64 / 255.0,
        c[1] as f64 / 255.0,
        c[2] as f64 / 255.0,
    );
    let hd = h * 360.0;
    s > 0.5
        && (0.3 < l && l < 0.85)
        && ((185.0..=215.0).contains(&hd) || (95.0..=175.0).contains(&hd))
}

fn platform_dir(ext: &str) -> &'static str {
    match ext {
        "attheme" => "android",
        "tgios-theme" => "ios",
        "tdesktop-theme" => "desktop",
        _ => panic!("unknown ext {ext}"),
    }
}

fn theme_file(root: &Path, name: &str, ext: &str) -> PathBuf {
    let nested = root
        .join(platform_dir(ext))
        .join(format!("Discord {name}.{ext}"));
    if nested.exists() {
        nested
    } else {
        root.join(format!("Discord {name}.{ext}"))
    }
}

type AndroidSources = (HashSet<String>, HashSet<String>, HashMap<String, Rgb>);

fn android_sources(upstream_dir: &Path) -> Result<AndroidSources, String> {
    let tc = fs::read_to_string(upstream_dir.join("ThemeColors.java"))
        .map_err(|e| format!("failed to read ThemeColors.java: {e}"))?;
    let name_re = Regex::new(r#"colorKeysMap\.put\((key_\w+),\s*"(\w+)"\)"#).unwrap();
    let def_key_re = Regex::new(r"defaultColors\[(key_\w+)\]").unwrap();
    let tint_re = Regex::new(r"defaultColors\[(key_\w+)\]\s*=\s*0x([0-9a-fA-F]{8});").unwrap();

    let mut names: HashMap<String, String> = HashMap::new();
    for caps in name_re.captures_iter(&tc) {
        names.insert(caps[1].to_string(), caps[2].to_string());
    }
    let known: HashSet<String> = names.values().cloned().collect();
    let mut with_default: HashSet<String> = HashSet::new();
    for caps in def_key_re.captures_iter(&tc) {
        if let Some(n) = names.get(&caps[1]) {
            with_default.insert(n.clone());
        }
    }
    let mut tints: HashMap<String, Rgb> = HashMap::new();
    for caps in tint_re.captures_iter(&tc) {
        if let Some(n) = names.get(&caps[1]) {
            if let Ok(x) = u32::from_str_radix(&caps[2], 16) {
                let rgb = [
                    ((x >> 16) & 255) as u8,
                    ((x >> 8) & 255) as u8,
                    (x & 255) as u8,
                ];
                let mx = rgb[0].max(rgb[1]).max(rgb[2]);
                let mn = rgb[0].min(rgb[1]).min(rgb[2]);
                if (x >> 24) > 0x30 && mx - mn > 12 {
                    tints.insert(n.clone(), rgb);
                }
            }
        }
    }
    Ok((known, with_default, tints))
}

fn desktop_palette(upstream_dir: &Path) -> Result<HashMap<String, String>, String> {
    let text = fs::read_to_string(upstream_dir.join("colors.palette"))
        .map_err(|e| format!("failed to read colors.palette: {e}"))?;
    let re = Regex::new(r"^(\w+):\s*([#\w]+)(?:\s*\|\s*(\w+))?;").unwrap();
    let mut pal = HashMap::new();
    for line in text.lines() {
        if let Some(caps) = re.captures(line) {
            pal.insert(caps[1].to_string(), caps[2].to_string());
        }
    }
    Ok(pal)
}

const ANDROID_PAIRS_BASE: &[(&str, &str, f64)] = &[
    ("chats_name", "windowBackgroundWhite", 4.5),
    ("chats_message", "windowBackgroundWhite", 4.5),
    ("chats_nameMessage", "windowBackgroundWhite", 4.5),
    ("chats_date", "windowBackgroundWhite", 3.0),
    ("telegram_color_text", "windowBackgroundWhite", 3.0),
    ("actionBarDefaultTitle", "actionBarDefault", 4.5),
    ("actionBarDefaultIcon", "actionBarDefault", 3.0),
    (
        "windowBackgroundWhiteBlackText",
        "windowBackgroundWhite",
        4.5,
    ),
    (
        "windowBackgroundWhiteGrayText",
        "windowBackgroundWhite",
        4.5,
    ),
    (
        "windowBackgroundWhiteBlueHeader",
        "windowBackgroundWhite",
        3.0,
    ),
    (
        "windowBackgroundWhiteLinkText",
        "windowBackgroundWhite",
        4.5,
    ),
    ("key_graySectionText", "graySection", 3.0),
    ("chats_unreadCounterText", "chats_unreadCounter", 3.0),
    ("chats_unreadCounterText", "chats_unreadCounterMuted", 3.0),
    ("chats_actionIcon", "chats_actionBackground", 3.0),
    ("chat_messageTextIn", "chat_inBubble", 4.5),
    ("chat_inTimeText", "chat_inBubble", 3.0),
    ("chat_messageLinkIn", "chat_inBubble", 4.5),
    ("chat_inFileNameText", "chat_inBubble", 4.5),
    ("chat_inInstant", "chat_inBubble", 3.0),
    ("chat_messageTextOut", "@out", 4.5),
    ("chat_outTimeText", "@out", 3.0),
    ("chat_messageLinkOut", "@out", 4.5),
    ("chat_outFileNameText", "@out", 4.5),
    ("chat_outReplyNameText", "@out", 4.5),
    ("chat_messagePanelText", "chat_messagePanelBackground", 4.5),
    ("chat_messagePanelHint", "chat_messagePanelBackground", 3.0),
    ("glass_tabSelectedText", "glass_targetMainTabs", 3.0),
    ("glass_tabUnselected", "glass_targetMainTabs", 3.0),
    ("dialogTextBlack", "dialogBackground", 4.5),
    ("dialogTextGray", "dialogBackground", 4.5),
    ("dialogTextBlue", "dialogBackground", 3.0),
    ("text_RedRegular", "windowBackgroundWhite", 3.0),
    ("dialogRoundCheckBoxCheck", "dialogRoundCheckBox", 3.0),
    ("chat_outMediaIcon", "chat_outLoader", 3.0),
    ("chat_serviceText", "@service", 3.0),
    (
        "windowBackgroundWhiteHintText",
        "windowBackgroundWhite",
        3.0,
    ),
    ("chat_messagePanelHint", "chat_messagePanelBackground", 3.0),
    ("dialogTextHint", "dialogBackground", 3.0),
    ("radioBackground", "windowBackgroundWhite", 3.0),
    ("checkboxSquareUnchecked", "windowBackgroundWhite", 3.0),
    ("dialogRadioBackground", "dialogBackground", 3.0),
    ("dialogCheckboxSquareUnchecked", "dialogBackground", 3.0),
    (
        "windowBackgroundWhiteBlueText4",
        "windowBackgroundWhite",
        4.5,
    ),
    ("windowBackgroundCheckText", "windowBackgroundChecked", 3.0),
    ("chat_emojiPanelBackspace", "chat_emojiPanelBackground", 3.0),
    (
        "chat_emojiBottomPanelIcon",
        "chat_emojiPanelBackground",
        3.0,
    ),
    ("player_time", "player_background", 3.0),
    ("returnToCallText", "returnToCallBackground", 3.0),
    (
        "passport_authorizeText",
        "passport_authorizeBackground",
        3.0,
    ),
    ("chat_msgIvButtonDangerOutText", "@out", 4.0),
    ("chat_msgIvButtonSuccessOutText", "@out", 4.0),
    ("chat_outPollWrongAnswer", "@out", 3.0),
    ("chat_outPollCorrectAnswer", "@out", 2.9),
];

const ANDROID_ON_MEDIA: &[&str] = &[
    "chat_mediaTimeText",
    "chat_mediaInfoText",
    "chat_mediaLoaderPhotoIcon",
    "chat_mediaProgress",
    "chat_mediaViews",
    "chat_mediaSentCheck",
    "chat_previewDurationText",
    "chat_previewGameText",
    "chat_stickerNameText",
    "chat_stickerReplyLine",
    "chat_stickerReplyNameText",
    "chat_stickerReplyMessageText",
    "chat_stickerViaBotNameText",
    "chat_gifSaveHintText",
];

const OUT_BUBBLE: &[&str] = &[
    "chat_outBubble",
    "chat_outBubbleGradient",
    "chat_outBubbleGradient2",
    "chat_outBubbleGradient3",
];
const WALL: &[&str] = &[
    "chat_wallpaper",
    "chat_wallpaper_gradient_to",
    "key_chat_wallpaper_gradient_to2",
    "key_chat_wallpaper_gradient_to3",
];

fn fail(errors: &mut Vec<String>, msg: String) {
    println!("  FAIL {msg}");
    errors.push(msg);
}

fn check_android(
    name: &str,
    theme_dir: &Path,
    upstream_dir: &Path,
    errors: &mut Vec<String>,
) -> Result<(), String> {
    let path = theme_file(theme_dir, name, "attheme");
    let (known, with_default, tints) = android_sources(upstream_dir)?;
    let optional_re = Regex::new(
        r"^(wallpaperFileOffset|chat_wallpaper_gradient_rotation|statisticChart\w*|premium\w*)$",
    )
    .unwrap();
    let stock_ok_re =
        Regex::new(r"^(statisticChart\w*|gift_\w*|premium\w*|stars\w*|color_\w*|avatar_\w*|calls_\w*|voipgroup_\w*|code_\w*)$").unwrap();
    let line_re = Regex::new(r"^(\w+)=(#[0-9a-f]{8}|-?\d+)$").unwrap();

    let text =
        fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let mut d: HashMap<String, Rgba> = HashMap::new();
    let mut seen: Vec<String> = Vec::new();

    for (idx, line) in text.lines().enumerate() {
        let Some(caps) = line_re.captures(line) else {
            fail(
                errors,
                format!("android {name}:{}: unparsable line {:?}", idx + 1, line),
            );
            continue;
        };
        let k = caps[1].to_string();
        let v = &caps[2];
        seen.push(k.clone());
        if let Some(hex) = v.strip_prefix('#') {
            let x = u32::from_str_radix(hex, 16).unwrap();
            d.insert(
                k,
                [
                    ((x >> 16) & 255) as u8,
                    ((x >> 8) & 255) as u8,
                    (x & 255) as u8,
                    (x >> 24) as u8,
                ],
            );
        }
    }

    let seen_set: HashSet<String> = seen.iter().cloned().collect();
    if seen.len() != seen_set.len() {
        fail(errors, format!("android {name}: duplicate keys"));
    }
    let unknown: BTreeSet<&String> = seen_set.difference(&known).collect();
    if !unknown.is_empty() {
        fail(
            errors,
            format!("android {name}: keys Telegram does not know: {unknown:?}"),
        );
    }
    let missing: Vec<&String> = with_default
        .difference(&seen_set)
        .filter(|k| !optional_re.is_match(k))
        .collect();
    if !missing.is_empty() {
        let mut m = missing;
        m.sort();
        fail(
            errors,
            format!("android {name}: keys left on Telegram defaults: {m:?}"),
        );
    }
    if !seen_set.contains("chat_outBubbleGradientAnimated") {
        fail(
            errors,
            format!("android {name}: outgoing bubble gradient is not animated"),
        );
    }

    let mut pairs: Vec<(String, String, f64)> = ANDROID_PAIRS_BASE
        .iter()
        .map(|&(f, b, r)| (f.to_string(), b.to_string(), r))
        .collect();
    for c in ["Red", "Orange", "Violet", "Green", "Cyan", "Blue", "Pink"] {
        for bg in ["chat_inBubble", "windowBackgroundWhite"] {
            pairs.push((format!("avatar_nameInMessage{c}"), bg.to_string(), 4.5));
        }
    }

    let base_rgba = d["windowBackgroundWhite"];
    let base = rgb_to_f([base_rgba[0], base_rgba[1], base_rgba[2]]);
    let mut bad = Vec::new();
    for (f, b, need) in &pairs {
        let bgs = if b == "@out" {
            OUT_BUBBLE
                .iter()
                .filter_map(|&k| d.get(k).map(|&c| over_rgba_f(c, base)))
                .collect::<Vec<_>>()
        } else if b == "@service" {
            if let Some(&svc) = d.get("chat_serviceBackground") {
                WALL.iter()
                    .filter_map(|&w| {
                        d.get(w)
                            .map(|&wc| over_rgba_f(svc, rgb_to_f([wc[0], wc[1], wc[2]])))
                    })
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        } else {
            d.get(b)
                .map(|&c| vec![over_rgba_f(c, base)])
                .unwrap_or_default()
        };
        let Some(&fg) = d.get(f) else {
            bad.push(format!("{f} / {b} missing"));
            continue;
        };
        if bgs.is_empty() {
            bad.push(format!("{f} / {b} missing"));
            continue;
        }
        let r = bgs
            .iter()
            .map(|&bg| contrast_f(over_rgba_f(fg, bg), bg))
            .fold(f64::INFINITY, f64::min);
        if r < *need {
            bad.push(format!("{f} on {b} {r:.2} < {need}"));
        }
    }
    if !bad.is_empty() {
        fail(errors, format!("android {name}: low contrast: {bad:?}"));
    }

    let dim: Vec<&str> = ANDROID_ON_MEDIA
        .iter()
        .copied()
        .filter(|&k| d.get(k).is_some_and(|&c| lum_u8([c[0], c[1], c[2]]) < 0.7))
        .collect();
    if !dim.is_empty() {
        fail(
            errors,
            format!("android {name}: text on media scrims is not light: {dim:?}"),
        );
    }

    let hits: Vec<&String> = d
        .iter()
        .filter(|(k, c)| {
            c[3] > 0x30
                && is_stock(**c)
                && !k.starts_with("statisticChart")
                && !k.starts_with("calls_")
                && !k.starts_with("avatar_")
        })
        .map(|(k, _)| k)
        .collect();
    if !hits.is_empty() {
        fail(
            errors,
            format!("android {name}: stock Telegram colours left: {hits:?}"),
        );
    }

    let mut blues: Vec<&String> = d
        .iter()
        .filter(|(_, c)| c[3] > 0x60 && is_telegram_blue(**c))
        .map(|(k, _)| k)
        .collect();
    blues.sort();
    if !blues.is_empty() {
        fail(
            errors,
            format!("android {name}: colours that read as Telegram blue: {blues:?}"),
        );
    }

    let left: Vec<&String> = d
        .iter()
        .filter(|(k, c)| tints.get(*k) == Some(&[c[0], c[1], c[2]]) && !stock_ok_re.is_match(k))
        .map(|(k, _)| k)
        .collect();
    if !left.is_empty() {
        fail(
            errors,
            format!("android {name}: Telegram tints left unthemed: {left:?}"),
        );
    }

    println!(
        "  android {name}: {} keys, {} contrast pairs checked",
        seen.len(),
        pairs.len()
    );
    Ok(())
}

const DESKTOP_PAIRS: &[(&str, &str, f64)] = &[
    ("windowFg", "windowBg", 4.5),
    ("windowSubTextFg", "windowBg", 4.5),
    ("windowBoldFg", "windowBg", 4.5),
    ("windowActiveTextFg", "windowBg", 3.0),
    ("dialogsNameFg", "dialogsBg", 4.5),
    ("dialogsTextFg", "dialogsBg", 4.5),
    ("dialogsDateFg", "dialogsBg", 3.0),
    ("dialogsUnreadFg", "dialogsUnreadBg", 3.0),
    ("dialogsUnreadFg", "dialogsUnreadBgMuted", 3.0),
    ("dialogsNameFgActive", "dialogsBgActive", 4.5),
    ("dialogsTextFgActive", "dialogsBgActive", 4.5),
    ("historyTextInFg", "msgInBg", 4.5),
    ("historyTextOutFg", "msgOutBg", 4.5),
    ("msgInDateFg", "msgInBg", 3.0),
    ("msgOutDateFg", "msgOutBg", 3.0),
    ("activeButtonFg", "activeButtonBg", 3.0),
    ("historyComposeAreaFgService", "historyComposeAreaBg", 3.0),
    ("sideBarTextFg", "sideBarBg", 3.0),
    ("boxTextFg", "boxBg", 4.5),
    ("lightButtonFg", "boxBg", 3.0),
    ("historyLinkInFg", "msgInBg", 4.5),
    ("historyLinkOutFg", "msgOutBg", 4.5),
    ("msgServiceFg", "msgServiceBg", 3.0),
    ("searchedTextMatchFg", "searchedTextMatchBg", 4.5),
];

const DESKTOP_ON_MEDIA: &[&str] = &["msgDateImgFg", "radialFg", "historyForwardChooseFg"];

fn resolve_desktop(
    k: &str,
    raw: &HashMap<String, String>,
    pal: &HashMap<String, String>,
    depth: usize,
) -> Option<Rgba> {
    if depth > 40 {
        return None;
    }
    let v = raw.get(k).or_else(|| pal.get(k))?;
    if let Some(hex) = v.strip_prefix('#') {
        let rgb = parse_hex_rgb(hex);
        let a = if hex.len() == 8 {
            u8::from_str_radix(&hex[6..8], 16).ok()?
        } else {
            255
        };
        Some([rgb[0], rgb[1], rgb[2], a])
    } else {
        resolve_desktop(v, raw, pal, depth + 1)
    }
}

fn check_desktop(
    name: &str,
    theme_dir: &Path,
    upstream_dir: &Path,
    errors: &mut Vec<String>,
) -> Result<(), String> {
    let path = theme_file(theme_dir, name, "tdesktop-theme");
    let pal = desktop_palette(upstream_dir)?;
    let data = fs::read(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let mut z = ZipArchive::new(Cursor::new(&data)).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = (0..z.len())
        .map(|i| z.by_index(i).unwrap().name().unwrap().into_owned())
        .collect();
    names.sort();
    if names != ["background.jpg", "colors.tdesktop-theme"] {
        fail(
            errors,
            format!("desktop {name}: unexpected archive contents {names:?}"),
        );
    }

    let mut colors_text = String::new();
    z.by_name("colors.tdesktop-theme")
        .map_err(|e| e.to_string())?
        .read_to_string(&mut colors_text)
        .map_err(|e| e.to_string())?;

    let line_re = Regex::new(r"^(\w+): (#[0-9a-f]{6}(?:[0-9a-f]{2})?|\w+);$").unwrap();
    let mut raw: HashMap<String, String> = HashMap::new();
    let mut keys: Vec<String> = Vec::new();
    for (idx, line) in colors_text.lines().enumerate() {
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        let Some(caps) = line_re.captures(line) else {
            fail(
                errors,
                format!("desktop {name}:{}: unparsable line {:?}", idx + 1, line),
            );
            continue;
        };
        keys.push(caps[1].to_string());
        raw.insert(caps[1].to_string(), caps[2].to_string());
    }

    let key_set: HashSet<&String> = keys.iter().collect();
    if keys.len() != key_set.len() {
        fail(errors, format!("desktop {name}: duplicate keys"));
    }
    let mut unknown: Vec<&String> = keys.iter().filter(|k| !pal.contains_key(*k)).collect();
    unknown.sort();
    if !unknown.is_empty() {
        fail(
            errors,
            format!("desktop {name}: keys Telegram does not know: {unknown:?}"),
        );
    }
    let mut dangling: Vec<&String> = raw
        .iter()
        .filter(|(_, v)| !v.starts_with('#') && !pal.contains_key(*v))
        .map(|(k, _)| k)
        .collect();
    dangling.sort();
    if !dangling.is_empty() {
        fail(
            errors,
            format!("desktop {name}: references to unknown keys: {dangling:?}"),
        );
    }

    let base_rgba = resolve_desktop("windowBg", &raw, &pal, 0).expect("windowBg exists");
    let base = rgb_to_f([base_rgba[0], base_rgba[1], base_rgba[2]]);
    let mut bad = Vec::new();
    for &(f, b, need) in DESKTOP_PAIRS {
        let fv = resolve_desktop(f, &raw, &pal, 0).unwrap();
        let bv = resolve_desktop(b, &raw, &pal, 0).unwrap();
        let bg = over_rgba_f(bv, base);
        let r = contrast_f(over_rgba_f(fv, bg), bg);
        if r < need {
            bad.push(format!("{f} on {b} {r:.2} < {need}"));
        }
    }
    if !bad.is_empty() {
        fail(errors, format!("desktop {name}: low contrast: {bad:?}"));
    }

    let dim: Vec<&str> = DESKTOP_ON_MEDIA
        .iter()
        .copied()
        .filter(|&k| {
            resolve_desktop(k, &raw, &pal, 0).is_some_and(|c| lum_u8([c[0], c[1], c[2]]) < 0.7)
        })
        .collect();
    if !dim.is_empty() {
        fail(
            errors,
            format!("desktop {name}: text on media scrims is not light: {dim:?}"),
        );
    }

    let hits: Vec<&String> = pal
        .keys()
        .filter(|k| {
            resolve_desktop(k, &raw, &pal, 0).is_some_and(|c| c[3] > 0x30 && is_stock(c))
                && !k.starts_with("statisticsChart")
                && !k.starts_with("mediaview")
                && !k.starts_with("call")
                && !k.starts_with("groupCall")
                && !k.starts_with("historyPeer")
                && !k.starts_with("settingsIconBg")
        })
        .collect();
    if !hits.is_empty() {
        fail(
            errors,
            format!("desktop {name}: stock Telegram colours left: {hits:?}"),
        );
    }

    let mut blues: Vec<&String> = pal
        .keys()
        .filter(|k| {
            resolve_desktop(k, &raw, &pal, 0).is_some_and(|c| c[3] > 0x60 && is_telegram_blue(c))
        })
        .collect();
    blues.sort();
    if !blues.is_empty() {
        fail(
            errors,
            format!("desktop {name}: colours that read as Telegram blue (including built-in defaults): {blues:?}"),
        );
    }

    println!(
        "  desktop {name}: {} keys, {} contrast pairs checked",
        keys.len(),
        DESKTOP_PAIRS.len()
    );
    Ok(())
}

const IOS_TEXT_KEYS: &[&str] = &[
    "name",
    "basedOn",
    "dark",
    "statusBar",
    "keyboard",
    "defaultWallpaper",
    "animateMessageColors",
    "bgType",
];

const IOS_PAIRS: &[(&str, &str, f64)] = &[
    ("chatList.title", "chatList.bg", 4.5),
    ("chatList.messageText", "chatList.bg", 4.5),
    ("chatList.dateText", "chatList.bg", 3.0),
    (
        "chatList.unreadBadgeActiveText",
        "chatList.unreadBadgeActiveBg",
        3.0,
    ),
    (
        "chatList.unreadBadgeInactiveText",
        "chatList.unreadBadgeInactiveBg",
        3.0,
    ),
    (
        "root.navBar.primaryText",
        "root.navBar.opaqueBackground",
        4.5,
    ),
    (
        "root.navBar.accentText",
        "root.navBar.opaqueBackground",
        3.0,
    ),
    ("root.tabBar.selectedText", "root.tabBar.background", 3.0),
    ("root.tabBar.text", "root.tabBar.background", 3.0),
    ("list.primaryText", "list.itemBlocksBg", 4.5),
    ("list.secondaryText", "list.itemBlocksBg", 4.5),
    ("list.accent", "list.itemBlocksBg", 3.0),
    (
        "chat.message.incoming.primaryText",
        "chat.message.incoming.bubble.withWp.bg",
        4.5,
    ),
    (
        "chat.message.incoming.secondaryText",
        "chat.message.incoming.bubble.withWp.bg",
        3.0,
    ),
    ("chat.message.outgoing.primaryText", "@out", 4.5),
    ("chat.message.outgoing.secondaryText", "@out", 3.0),
    ("chat.message.outgoing.fileTitle", "@out", 4.5),
    (
        "chat.inputPanel.inputText_v2",
        "chat.inputPanel.inputBg",
        4.5,
    ),
    (
        "chat.inputPanel.inputPlaceholder_v2",
        "chat.inputPanel.inputBg",
        3.0,
    ),
    (
        "chat.inputPanel.actionControlFg",
        "chat.inputPanel.actionControlBg",
        3.0,
    ),
    (
        "actionSheet.standardActionText",
        "actionSheet.opaqueItemBg",
        3.0,
    ),
    ("root.searchBar.inputText", "root.searchBar.inputFill", 4.5),
];

fn ios_leaves(text: &str, errors: &mut Vec<String>) -> HashMap<String, String> {
    let re = Regex::new(r"^( *)(\w+):(?: (.*))?$").unwrap();
    let mut out = HashMap::new();
    let mut stack: Vec<String> = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let Some(caps) = re.captures(line) else {
            fail(
                errors,
                format!("unparsable iOS line {}: {:?}", idx + 1, line),
            );
            continue;
        };
        let indent = caps[1].len();
        let depth = indent / 2;
        if indent % 2 != 0 || depth > stack.len() {
            fail(
                errors,
                format!("bad iOS indentation at line {}: {:?}", idx + 1, line),
            );
            continue;
        }
        stack.truncate(depth);
        stack.push(caps[2].to_string());
        if let Some(m) = caps.get(3) {
            out.insert(stack.join("."), m.as_str().trim().to_string());
        }
    }
    out
}

fn check_ios(
    name: &str,
    theme_dir: &Path,
    gen_dir: &Path,
    errors: &mut Vec<String>,
) -> Result<(), String> {
    let path = theme_file(theme_dir, name, "tgios-theme");
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let tpl_text =
        fs::read_to_string(gen_dir.join("ios_template.tgios-theme")).map_err(|e| e.to_string())?;
    let mut tpl_errs = Vec::new();
    let tpl = ios_leaves(&tpl_text, &mut tpl_errs);
    let leaves = ios_leaves(&text, errors);

    let tpl_keys: HashSet<&String> = tpl.keys().collect();
    let leaf_keys: HashSet<&String> = leaves.keys().collect();
    if tpl_keys != leaf_keys {
        let mut diff: Vec<&String> = tpl_keys.symmetric_difference(&leaf_keys).copied().collect();
        diff.sort();
        diff.truncate(20);
        fail(
            errors,
            format!("iOS {name}: key tree differs from the template: {diff:?}"),
        );
    }

    for (k, v) in &leaves {
        let leaf = k.rsplit_once('.').map_or(k.as_str(), |(_, l)| l);
        if IOS_TEXT_KEYS.contains(&leaf)
            || ((k.starts_with("passcode") || k.starts_with("chart")) && ios_rgba(v).is_none())
        {
            continue;
        }
        if ios_rgba(v).is_none() {
            fail(errors, format!("iOS {name}: {k}: {:?} is not a colour", v));
        }
    }

    let base_rgba = ios_rgba(&leaves["list.itemBlocksBg"]).unwrap();
    let base = rgb_to_f([base_rgba[0], base_rgba[1], base_rgba[2]]);
    let bglist_re = Regex::new(r"^chat\.message\.outgoing\.bubble\.withWp\.bgList\.\d$").unwrap();
    let mut outs: Vec<&String> = leaves.keys().filter(|k| bglist_re.is_match(k)).collect();
    outs.sort();
    let fallback_out = "chat.message.outgoing.bubble.withWp.bg".to_string();
    let out_keys: Vec<&String> = if outs.is_empty() {
        vec![&fallback_out]
    } else {
        outs
    };

    let mut bad = Vec::new();
    for &(f, b, need) in IOS_PAIRS {
        let Some(fv_str) = leaves.get(f) else {
            bad.push(format!("{f} / {b} missing"));
            continue;
        };
        if b != "@out" && !leaves.contains_key(b) {
            bad.push(format!("{f} / {b} missing"));
            continue;
        }
        let fv = ios_rgba(fv_str).unwrap();
        let bgs: Vec<_> = if b == "@out" {
            out_keys
                .iter()
                .map(|k| over_rgba_f(ios_rgba(&leaves[*k]).unwrap(), base))
                .collect()
        } else {
            vec![over_rgba_f(ios_rgba(&leaves[b]).unwrap(), base)]
        };
        let r = bgs
            .iter()
            .map(|&bg| contrast_f(over_rgba_f(fv, bg), bg))
            .fold(f64::INFINITY, f64::min);
        if r < need {
            bad.push(format!("{f} on {b} {r:.2} < {need}"));
        }
    }
    if !bad.is_empty() {
        fail(errors, format!("iOS {name}: low contrast: {bad:?}"));
    }

    let hits: Vec<&String> = leaves
        .iter()
        .filter(|(k, v)| {
            !k.starts_with("chart") && ios_rgba(v).is_some_and(|c| c[3] > 0x30 && is_stock(c))
        })
        .map(|(k, _)| k)
        .collect();
    if !hits.is_empty() {
        fail(
            errors,
            format!("iOS {name}: stock Telegram colours left: {hits:?}"),
        );
    }

    let mut blues: Vec<&String> = leaves
        .iter()
        .filter(|(_, v)| ios_rgba(v).is_some_and(|c| c[3] > 0x60 && is_telegram_blue(c)))
        .map(|(k, _)| k)
        .collect();
    blues.sort();
    if !blues.is_empty() {
        fail(
            errors,
            format!("iOS {name}: colours that read as Telegram blue: {blues:?}"),
        );
    }

    println!("  iOS {name}: {} values", leaves.len());
    Ok(())
}

fn report_first_line_diff(label: &str, a: &[u8], b: &[u8]) {
    let sa = String::from_utf8_lossy(a);
    let sb = String::from_utf8_lossy(b);
    let la: Vec<&str> = sa.lines().collect();
    let lb: Vec<&str> = sb.lines().collect();
    let mut shown = 0;
    for i in 0..la.len().max(lb.len()) {
        let xa = la.get(i).copied().unwrap_or("<EOF>");
        let xb = lb.get(i).copied().unwrap_or("<EOF>");
        if xa != xb {
            println!(
                "    diff {label} line {}: generated={xa:?} vs ref={xb:?}",
                i + 1
            );
            shown += 1;
            if shown >= 15 {
                break;
            }
        }
    }
}

fn check_same(
    name: &str,
    theme_dir: &Path,
    other_dir: &Path,
    errors: &mut Vec<String>,
) -> Result<(), String> {
    for ext in ["attheme", "tgios-theme", "tdesktop-theme"] {
        let a = theme_file(theme_dir, name, ext);
        let b = theme_file(other_dir, name, ext);
        let da = fs::read(&a).map_err(|e| format!("failed to read {}: {e}", a.display()))?;
        let db = fs::read(&b).map_err(|e| format!("failed to read {}: {e}", b.display()))?;

        if ext != "tdesktop-theme" {
            if da != db {
                report_first_line_diff(&format!("{name}.{ext}"), &da, &db);
                fail(
                    errors,
                    format!("{} differs from {}", b.display(), a.display()),
                );
            }
            continue;
        }

        let mut za = ZipArchive::new(Cursor::new(&da)).map_err(|e| e.to_string())?;
        let mut zb = ZipArchive::new(Cursor::new(&db)).map_err(|e| e.to_string())?;

        let mut ca = Vec::new();
        let mut cb = Vec::new();
        za.by_name("colors.tdesktop-theme")
            .map_err(|e| e.to_string())?
            .read_to_end(&mut ca)
            .map_err(|e| e.to_string())?;
        zb.by_name("colors.tdesktop-theme")
            .map_err(|e| e.to_string())?
            .read_to_end(&mut cb)
            .map_err(|e| e.to_string())?;
        if ca != cb {
            report_first_line_diff(&format!("{name}.tdesktop-theme"), &ca, &cb);
            fail(
                errors,
                format!("{}: colours differ from {}", b.display(), a.display()),
            );
        }

        let mut ja = Vec::new();
        let mut jb = Vec::new();
        za.by_name("background.jpg")
            .map_err(|e| e.to_string())?
            .read_to_end(&mut ja)
            .map_err(|e| e.to_string())?;
        zb.by_name("background.jpg")
            .map_err(|e| e.to_string())?
            .read_to_end(&mut jb)
            .map_err(|e| e.to_string())?;

        let ia = image::load_from_memory(&ja)
            .map_err(|e| format!("failed to decode generated jpg: {e}"))?
            .to_rgb8();
        let ib = image::load_from_memory(&jb)
            .map_err(|e| format!("failed to decode reference jpg: {e}"))?
            .to_rgb8();

        if ia.dimensions() != ib.dimensions() {
            fail(
                errors,
                format!(
                    "{}: wallpaper dimensions differ from {}",
                    b.display(),
                    a.display()
                ),
            );
        } else {
            let sum: u64 = ia
                .as_raw()
                .iter()
                .zip(ib.as_raw().iter())
                .map(|(&p, &q)| p.abs_diff(q) as u64)
                .sum();
            let mean = sum as f64 / ia.as_raw().len() as f64;
            if mean > 1.5 {
                fail(
                    errors,
                    format!(
                        "{}: wallpaper differs from {} (mean abs diff {mean:.3} > 1.5)",
                        b.display(),
                        a.display()
                    ),
                );
            }
        }
    }
    Ok(())
}

pub fn run_check(
    gen_dir: &Path,
    upstream_dir: &Path,
    theme_dir: &Path,
    same_as: Option<&Path>,
) -> Result<(), String> {
    let mut errors = Vec::new();
    for &n in THEMES {
        println!("== {n}");
        check_android(n, theme_dir, upstream_dir, &mut errors)?;
        check_desktop(n, theme_dir, upstream_dir, &mut errors)?;
        check_ios(n, theme_dir, gen_dir, &mut errors)?;
        if let Some(other) = same_as {
            check_same(n, theme_dir, other, &mut errors)?;
        }
    }
    if errors.is_empty() {
        println!("OK");
        Ok(())
    } else {
        println!("{} problem(s)", errors.len());
        Err("theme check failed".to_string())
    }
}
