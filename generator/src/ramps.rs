//! 设计 Token 色阶（中性 / 强调 / 语义色）与 CIELAB 距离颜色吸附器。
use std::collections::HashMap;
use std::sync::OnceLock;

use indexmap::IndexSet;
use regex::Regex;

use crate::color::{hls_rgb_u8, parse_hex_rgb, py_round_u8, rgb_to_f, rgb_to_hls, Rgb, RgbF};

#[inline]
fn lin_lab_f(c: f64) -> f64 {
    let v = c / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

pub fn lab_f(rgb: RgbF) -> (f64, f64, f64) {
    let (r, g, b) = (lin_lab_f(rgb[0]), lin_lab_f(rgb[1]), lin_lab_f(rgb[2]));
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f64| {
        if t > 0.008856 {
            t.powf(1.0 / 3.0)
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

pub fn lab(rgb: Rgb) -> (f64, f64, f64) {
    lab_f(rgb_to_f(rgb))
}

pub fn de_f(a: RgbF, b: RgbF) -> f64 {
    let (la, aa, ba) = lab_f(a);
    let (lb, ab, bb) = lab_f(b);
    ((la - lb).powi(2) + (aa - ab).powi(2) + (ba - bb).powi(2)).sqrt()
}

pub fn de(a: Rgb, b: Rgb) -> f64 {
    de_f(rgb_to_f(a), rgb_to_f(b))
}

pub const NEUTRAL_LIGHT: &[&str] = &[
    "#ffffff", "#fbfcfe", "#f6f8fc", "#f1f4f9", "#eaeef5", "#e3e8f1", "#dde2ec", "#d5dbe7",
    "#c5ccda", "#a8b0c1", "#8a93a6", "#747d91", "#646c7f", "#4c5262", "#3a3f4b", "#2a2e37",
    "#1e2128", "#07080a", "#000000",
];

pub const NEUTRAL_DARK: &[&str] = &[
    "#000000", "#0c0b11", "#110f18", "#15141d", "#1c1a26", "#211f2c", "#24222f", "#282636",
    "#2c2a3a", "#353347", "#4a4860", "#5f5d78", "#77758e", "#8d8fa5", "#a8aabd", "#c4c6d4",
    "#e6e7ee", "#f7f8fb", "#ffffff",
];

pub struct SnapSpec<'a> {
    pub dark: bool,
    pub accent: &'a str,
    pub accent_dark: &'a str,
    pub brand: &'a str,
    pub title_color: &'a str,
    pub link: &'a str,
    pub out_accent: &'a str,
    pub saved_avatar: [&'a str; 2],
    pub selection: &'a str,
    pub fill: [&'a str; 2],
    pub danger: [&'a str; 3],
    pub online: [&'a str; 3],
    pub tones: &'a [&'a str],
    pub names: &'a [&'a str],
}

/// 语义色家族：原色、浅底色、加深、提亮，再加上当文字用的深色档。
fn semantic_family(shades: [&str; 3], dark: bool) -> Vec<Rgb> {
    let mut fam = family_shades(parse_hex_rgb(shades[0]), dark).to_vec();
    for s in &shades[1..] {
        let c = parse_hex_rgb(s);
        if !fam.contains(&c) {
            fam.push(c);
        }
    }
    fam
}

fn family_shades(c: Rgb, dark: bool) -> [Rgb; 4] {
    let bg: Rgb = if !dark { [255, 255, 255] } else { [28, 26, 38] };
    [
        c,
        [
            py_round_u8(c[0] as f64 * 0.16 + bg[0] as f64 * 0.84),
            py_round_u8(c[1] as f64 * 0.16 + bg[1] as f64 * 0.84),
            py_round_u8(c[2] as f64 * 0.16 + bg[2] as f64 * 0.84),
        ],
        [
            py_round_u8(c[0] as f64 * 0.78),
            py_round_u8(c[1] as f64 * 0.78),
            py_round_u8(c[2] as f64 * 0.78),
        ],
        [
            py_round_u8(c[0] as f64 * 0.55 + 255.0 * 0.45),
            py_round_u8(c[1] as f64 * 0.55 + 255.0 * 0.45),
            py_round_u8(c[2] as f64 * 0.55 + 255.0 * 0.45),
        ],
    ]
}

fn hue_family(rgb: Rgb) -> Option<&'static str> {
    let (h, _, _) = rgb_to_hls(
        rgb[0] as f64 / 255.0,
        rgb[1] as f64 / 255.0,
        rgb[2] as f64 / 255.0,
    );
    let hd = h * 360.0;
    if !(16.0..340.0).contains(&hd) {
        return Some("red");
    }
    if (20.0..52.0).contains(&hd) {
        return Some("orange");
    }
    if (80.0..165.0).contains(&hd) {
        return Some("green");
    }
    None
}

fn min_by_de(candidates: &[Rgb], target: Rgb) -> Rgb {
    let mut best = candidates[0];
    let mut best_d = de(best, target);
    for &c in &candidates[1..] {
        let d = de(c, target);
        if d < best_d {
            best_d = d;
            best = c;
        }
    }
    best
}

pub struct Snapper {
    neutral: Vec<Rgb>,
    neutral_plus_accent: Vec<Rgb>,
    fam_red: Vec<Rgb>,
    fam_green: Vec<Rgb>,
    fam_orange: Vec<Rgb>,
    extra: Vec<Rgb>,
    sem: Vec<Rgb>,
    ah: f64,
    cache: HashMap<Rgb, Rgb>,
}

impl Snapper {
    pub fn new(spec: &SnapSpec<'_>) -> Self {
        let neutral_hex = if spec.dark {
            NEUTRAL_DARK
        } else {
            NEUTRAL_LIGHT
        };
        let neutral: Vec<Rgb> = neutral_hex.iter().map(|s| parse_hex_rgb(s)).collect();

        let a = parse_hex_rgb(spec.accent);
        let (h, l, s) = rgb_to_hls(
            a[0] as f64 / 255.0,
            a[1] as f64 / 255.0,
            a[2] as f64 / 255.0,
        );
        let steps: [f64; 13] = [
            0.97, 0.94, 0.89, 0.82, 0.74, 0.66, 0.58, 0.50, 0.42, 0.34, 0.26, 0.18, 0.12,
        ];
        let generated: Vec<Rgb> = steps
            .iter()
            .map(|&ll| {
                let mut k = 0.55 + 0.45 * (1.0 - (ll - 0.55).abs() / 0.45);
                if ll < l {
                    k *= 0.55 + 0.45 * (ll / l);
                    if spec.dark {
                        k *= 0.62;
                    }
                }
                hls_rgb_u8(h * 360.0, ll, s * k)
            })
            .collect();

        let anchor_strs = [
            spec.accent,
            spec.accent_dark,
            spec.brand,
            spec.title_color,
            spec.link,
            spec.out_accent,
            spec.saved_avatar[0],
            spec.saved_avatar[1],
            spec.selection,
            spec.fill[0],
            spec.fill[1],
        ];
        let mut ramp_set: IndexSet<Rgb> = IndexSet::new();
        for s_hex in anchor_strs {
            ramp_set.insert(parse_hex_rgb(s_hex));
        }
        let mut ramp: Vec<Rgb> = ramp_set.into_iter().collect();
        for c in generated {
            if ramp.iter().all(|&x| de(c, x) >= 7.0) && neutral.iter().all(|&n| de(c, n) >= 5.0) {
                ramp.push(c);
            }
        }

        let fam_red = semantic_family(spec.danger, spec.dark);
        let fam_green = semantic_family(spec.online, spec.dark);
        let fam_orange = family_shades(
            parse_hex_rgb(if !spec.dark { "#e3a23b" } else { "#f0b85c" }),
            spec.dark,
        )
        .to_vec();
        let mut extra = Vec::with_capacity(spec.tones.len() + spec.names.len());
        for &t in spec.tones {
            extra.push(parse_hex_rgb(t));
        }
        for &n in spec.names {
            extra.push(parse_hex_rgb(n));
        }

        let mut sem = Vec::with_capacity(12 + extra.len());
        sem.extend_from_slice(&fam_red);
        sem.extend_from_slice(&fam_green);
        sem.extend_from_slice(&fam_orange);
        sem.extend_from_slice(&extra);

        let mut neutral_plus_accent = neutral.clone();
        neutral_plus_accent.extend_from_slice(&ramp);

        Self {
            neutral,
            neutral_plus_accent,
            fam_red,
            fam_green,
            fam_orange,
            extra,
            sem,
            ah: h * 360.0,
            cache: HashMap::new(),
        }
    }

    fn family_f(&self, rgb: RgbF) -> Option<&[Rgb]> {
        let (ll, aa, bb) = lab_f(rgb);
        let chroma = aa.hypot(bb);
        if chroma < 6.0 || !(4.0..=98.5).contains(&ll) {
            return Some(&self.neutral);
        }
        let (h, _, _) = rgb_to_hls(rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0);
        let hd = h * 360.0;
        let diff = (hd - self.ah).abs();
        let d = diff.min(360.0 - diff);
        if d <= 32.0 {
            return Some(&self.neutral_plus_accent);
        }
        None
    }

    fn family(&self, rgb: Rgb) -> Option<&[Rgb]> {
        self.family_f(rgb_to_f(rgb))
    }

    pub fn snap(&mut self, rgb: Rgb) -> Rgb {
        if let Some(&cached) = self.cache.get(&rgb) {
            return cached;
        }
        // 已经是设计 token 的颜色原样保留，只有推算出来的中间色才吸附
        if self.neutral_plus_accent.contains(&rgb) || self.sem.contains(&rgb) {
            return rgb;
        }
        let res = if let Some(fam) = self.family(rgb) {
            min_by_de(fam, rgb)
        } else {
            let (_, aa, bb) = lab(rgb);
            if let Some(hf) = hue_family(rgb) {
                if aa.hypot(bb) > 12.0 {
                    let slice = match hf {
                        "red" => &self.fam_red[..],
                        "green" => &self.fam_green[..],
                        "orange" => &self.fam_orange[..],
                        _ => unreachable!(),
                    };
                    min_by_de(slice, rgb)
                } else {
                    let best = min_by_de(&self.extra, rgb);
                    if de(best, rgb) < 22.0 {
                        best
                    } else {
                        rgb
                    }
                }
            } else {
                let best = min_by_de(&self.extra, rgb);
                if de(best, rgb) < 22.0 {
                    best
                } else {
                    rgb
                }
            }
        };
        self.cache.insert(rgb, res);
        res
    }

    pub fn candidates_f(&self, rgb: RgbF) -> Vec<Rgb> {
        let mut list = self.family_f(rgb).unwrap_or(&self.sem).to_vec();
        list.sort_by(|&a, &b| de_f(rgb_to_f(a), rgb).total_cmp(&de_f(rgb_to_f(b), rgb)));
        list
    }
}

/// 不参与吸附的颜色项（正则，从键名开头匹配）：本来就需要自己一套颜色的地方，和逐个核对过对比度的底色。
const PROTECTED: &[&str] = &[
    // 头像、名字、代码高亮、统计图、Premium、礼物、快拍
    r"avatar_|code_|statistic|premium|gift|stories_circle|historyPeer|rank",
    // 聊天背景和自己的气泡
    r"chat_wallpaper|key_chat_wallpaper|chat_outBubble$|chat_outBubbleGradient|chat_outBubbleSelected",
    r"chat_compact_outBackground|msgOutBg|chat_serviceBackground|msgServiceBg",
    // 永远深色的界面：图片查看器、通话、语音聊天
    r"voipgroup_|mediaview|call[A-Z]|calls_|groupCall|chat_editMediaButton|returnToCall|youtube|photoEditor|songCover",
    // 支付和钱包
    r"wallet_|wallet(Title|Top|Balance)|credits|currency|paymentsTip|passport",
    // 压着白字的彩色底
    r"color_|settingsIconBg|fill_RedNormal$|chat_attach\w*Background$|chat_attachContactText|msgFile\dBg|stickerPan|outdat",
    r"botKb\w*(Primary|Danger|Success)Bg|trayCounterBg$|titleButtonCloseBg\w*Over$",
];

pub fn is_protected(key: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(&format!("^(?:{})", PROTECTED.join("|"))).unwrap())
        .is_match(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{contrast_f, hexc, mix, WHITE};
    use crate::spec::{all_themes, avatar_pair, ThemeSpec};

    fn snapped(spec: &ThemeSpec, tokens: &[(&str, &str)]) -> Vec<String> {
        let tones: Vec<&str> = spec.tones.iter().map(|&(_, v)| v).collect();
        let names: Vec<&str> = spec.names.iter().map(|&(_, v)| v).collect();
        let snap_spec = spec.to_snap_spec(&tones, &names);
        let mut snapper = Snapper::new(&snap_spec);
        tokens
            .iter()
            .filter_map(|&(k, v)| {
                let c = parse_hex_rgb(v);
                let s = snapper.snap(c);
                (s != c).then(|| format!("{k} {v} -> {}", hexc(rgb_to_f(s))))
            })
            .collect()
    }

    /// `spec.rs` 里写的颜色必须原样出现在主题里。新加的 token 要放进色阶，否则会被悄悄换成最近的一档。
    #[test]
    fn design_tokens_survive_snapping() {
        let mut moved = Vec::new();
        for spec in all_themes() {
            let mut tokens: Vec<(&str, &str)> = spec.text.to_vec();
            tokens.extend(&spec.surfaces);
            tokens.extend(&spec.tones);
            tokens.extend(&spec.names);
            tokens.extend([
                ("tertiary", spec.tertiary),
                ("selection", spec.selection),
                ("accent", spec.accent),
                ("accent_dark", spec.accent_dark),
                ("on_accent", spec.on_accent),
                ("title_color", spec.title_color),
                ("out_text", spec.out_text),
                ("out_text2", spec.out_text2),
                ("out_accent", spec.out_accent),
                ("out_ctl", spec.out_ctl),
                ("out_ctl_on", spec.out_ctl_on),
            ]);
            moved.extend(snapped(&spec, &tokens));
        }
        assert!(moved.is_empty(), "{moved:#?}");
    }

    /// 默认头像上的白色首字母，压在渐变中间那一段上。
    #[test]
    fn avatar_letters_are_readable() {
        for col in ["Red", "Orange", "Violet", "Green", "Cyan", "Blue", "Pink"] {
            let (top, bottom) = avatar_pair(col);
            let r = contrast_f(WHITE, mix(top, bottom, 0.5));
            assert!(r >= 3.0, "{col}: {r:.2}");
        }
    }

    #[test]
    fn fills_carry_white_text() {
        for spec in all_themes() {
            for k in ["fill", "fill_over"] {
                let r = contrast_f(WHITE, rgb_to_f(parse_hex_rgb(spec.surface_hex(k))));
                assert!(r >= 4.5, "{} {k}: {r:.2}", spec.title);
            }
        }
    }
}
