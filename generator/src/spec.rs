/// 主题设计规格、调色板计算、重着色、暗色化与 4 点自由渐变壁纸渲染（对应 `gen.py` 上半部分）。
use std::collections::HashMap;
use std::sync::OnceLock;

use image::codecs::jpeg::JpegEncoder;
use image::{ColorType, RgbImage};
use indexmap::IndexMap;
use regex::Regex;

use crate::color::{
    contrast_f, hexc, hls_to_rgb, hsl_css, lum_f, mix, parse_hex_rgb, py_round, py_round_u8,
    rgb_to_f, rgb_to_hls, Rgb, RgbF, Rgba, BLACK, WHITE,
};
use crate::ramps::SnapSpec;

#[derive(Clone, Copy, Debug)]
pub struct ColorVal {
    pub rgb: RgbF,
    pub alpha: Option<u8>,
}

impl ColorVal {
    pub fn rgb(rgb: RgbF) -> Self {
        Self { rgb, alpha: None }
    }

    pub fn rgba(rgb: RgbF, alpha: u8) -> Self {
        Self {
            rgb,
            alpha: Some(alpha),
        }
    }

    pub fn from_u8(c: Rgb) -> Self {
        Self::rgb(rgb_to_f(c))
    }

    pub fn from_rgba_u8(c: Rgba) -> Self {
        Self::rgba([c[0] as f64, c[1] as f64, c[2] as f64], c[3])
    }

    pub fn from_hex(h: &str) -> Self {
        Self::from_u8(parse_hex_rgb(h))
    }

    pub fn to_rgba_u8(self) -> Rgba {
        [
            py_round_u8(self.rgb[0]),
            py_round_u8(self.rgb[1]),
            py_round_u8(self.rgb[2]),
            self.alpha.unwrap_or(255),
        ]
    }

    pub fn to_tdesk_hex(self) -> String {
        let r = py_round_u8(self.rgb[0]);
        let g = py_round_u8(self.rgb[1]);
        let b = py_round_u8(self.rgb[2]);
        match self.alpha {
            Some(a) => format!("#{r:02x}{g:02x}{b:02x}{a:02x}"),
            None => format!("#{r:02x}{g:02x}{b:02x}"),
        }
    }

    pub fn to_argb_hex(self) -> String {
        let [r, g, b, a] = self.to_rgba_u8();
        format!("#{a:02x}{r:02x}{g:02x}{b:02x}")
    }
}

pub fn round_rgb_f(c: RgbF) -> RgbF {
    [
        py_round(c[0]) as f64,
        py_round(c[1]) as f64,
        py_round(c[2]) as f64,
    ]
}

pub struct ThemeSpec {
    pub key: &'static str,
    pub title: &'static str,
    pub zh: &'static str,
    pub dark: bool,
    pub stops: Vec<(RgbF, f64)>,
    pub overlay: RgbF,
    pub op_o1: f64,
    pub op_o2: f64,
    pub op_o3: f64,
    pub op_o4: f64,
    pub op_o5: f64,
    pub op_home: f64,
    pub wall_op: f64,
    pub list_op: f64,
    pub text: [(&'static str, &'static str); 8],
    pub surfaces: Vec<(&'static str, &'static str)>,
    pub wall_light: Option<[&'static str; 4]>,
    pub wall_top: Option<&'static str>,
    pub wall_bottom: Option<&'static str>,
    pub tertiary: &'static str,
    pub selection: &'static str,
    pub story_ring: [&'static str; 2],
    pub premium: [&'static str; 5],
    pub tones: [(&'static str, &'static str); 6],
    pub tint_h: f64,
    pub tint_s: f64,
    pub accent: &'static str,
    pub accent_dark: &'static str,
    pub on_accent: &'static str,
    pub title_color: &'static str,
    pub saved_avatar: [&'static str; 2],
    pub out_text: &'static str,
    pub out_text2: &'static str,
    pub out_accent: &'static str,
    pub bubble_in: Option<&'static str>,
    pub out_ctl: &'static str,
    pub out_ctl_on: &'static str,
    pub service: Rgba,
    pub out_grad: [&'static str; 4],
    pub names: [(&'static str, &'static str); 8],
}

impl ThemeSpec {
    pub fn brand(&self) -> RgbF {
        rgb_to_f(parse_hex_rgb(self.accent))
    }

    pub fn brand_dark(&self) -> RgbF {
        rgb_to_f(parse_hex_rgb(self.accent_dark))
    }

    pub fn text_hex(&self, k: &str) -> &'static str {
        self.text
            .iter()
            .find(|&&(name, _)| name == k)
            .map(|&(_, v)| v)
            .expect("valid text key")
    }

    pub fn surface_hex(&self, k: &str) -> &'static str {
        self.surfaces
            .iter()
            .find(|&&(name, _)| name == k)
            .map(|&(_, v)| v)
            .expect("valid surface key")
    }

    pub fn tone_hex(&self, k: &str) -> &'static str {
        self.tones
            .iter()
            .find(|&&(name, _)| name == k)
            .map(|&(_, v)| v)
            .expect("valid tone key")
    }

    pub fn name_hex(&self, k: &str) -> &'static str {
        self.names
            .iter()
            .find(|&&(name, _)| name == k)
            .map(|&(_, v)| v)
            .expect("valid name key")
    }

    pub fn wall4(&self) -> [String; 4] {
        if !self.dark {
            let wl = self.wall_light.unwrap();
            return [
                wl[0].to_string(),
                wl[1].to_string(),
                wl[2].to_string(),
                wl[3].to_string(),
            ];
        }
        let top = rgb_to_f(parse_hex_rgb(self.wall_top.unwrap()));
        let bottom = rgb_to_f(parse_hex_rgb(self.wall_bottom.unwrap()));
        [
            hexc(bottom),
            hexc(mix(bottom, top, 0.75)),
            hexc(top),
            hexc(mix(bottom, top, 0.25)),
        ]
    }

    pub fn to_snap_spec<'a>(
        &'a self,
        tones_buf: &'a [&'static str],
        names_buf: &'a [&'static str],
    ) -> SnapSpec<'a> {
        SnapSpec {
            dark: self.dark,
            accent: self.accent,
            accent_dark: self.accent_dark,
            brand: self.text_hex("brand"),
            title_color: self.title_color,
            link: self.text_hex("link"),
            out_accent: self.out_accent,
            saved_avatar: self.saved_avatar,
            selection: self.selection,
            fill: [self.surface_hex("fill"), self.surface_hex("fill_over")],
            danger: [
                self.text_hex("danger"),
                self.surface_hex("danger_text"),
                self.surface_hex("danger_bold"),
            ],
            online: [
                self.text_hex("online"),
                self.surface_hex("online_text"),
                self.surface_hex("online_text"),
            ],
            tones: tones_buf,
            names: names_buf,
        }
    }
}

pub fn all_themes() -> Vec<ThemeSpec> {
    vec![
        ThemeSpec {
            key: "retro_raincloud",
            title: "Retro Raincloud",
            zh: "复古雨云",
            dark: false,
            stops: vec![
                (hsl_css(202.0, 47.0, 42.9), 5.64),
                (hsl_css(241.0, 29.6, 61.0), 26.38),
                (hsl_css(241.0, 29.6, 61.0), 49.92),
                (hsl_css(202.0, 47.0, 42.9), 73.12),
            ],
            overlay: WHITE,
            op_o1: 0.9,
            op_o2: 0.8,
            op_o3: 0.7,
            op_o4: 0.6,
            op_o5: 0.3,
            op_home: 0.7,
            wall_op: 0.7,
            list_op: 0.85,
            text: [
                ("header", "#07080a"),
                ("normal", "#1e2128"),
                ("muted", "#4c5262"),
                ("interactive", "#3a3f4b"),
                ("link", "#4c5591"),
                ("brand", "#4c5591"),
                ("online", "#3f8f62"),
                ("danger", "#cc4b50"),
            ],
            surfaces: vec![
                ("list", "#eaeef5"),
                ("raised", "#f6f8fc"),
                ("panel", "#f6f8fc"),
                ("menu", "#f6f8fc"),
                ("sunken", "#dde2ec"),
                ("step", "#e3e8f1"),
                ("search", "#e3e8f1"),
                ("divider", "#d5dbe7"),
                ("bubble_in", "#ffffff"),
                ("bubble_in_sel", "#eaeef5"),
                ("hover", "#e3e8f1"),
                ("ripple", "#d5dbe7"),
                // fills that carry white labels, and red / green deep enough to be read as text
                ("fill", "#606aa9"),
                ("fill_over", "#525b96"),
                ("danger_text", "#b23a40"),
                // 粗体红字还会画在永远深色的图片查看器弹窗上，取两边都看得清的一档
                ("danger_bold", "#bf3d43"),
                ("online_text", "#2f7048"),
                ("muted_badge", "#747d91"),
                ("faint", "#8a93a6"),
                ("card", "#f6f8fc"),
            ],
            wall_light: Some(["#bfcdd7", "#c9cadc", "#aec0cc", "#cfd2e1"]),
            wall_top: None,
            wall_bottom: None,
            tertiary: "#646c7f",
            selection: "#dfe1ef",
            story_ring: ["#5b8199", "#8c8ab3"],
            premium: ["#4d7a8a", "#666fa8", "#606aa9", "#7468a3", "#806c98"],
            tones: [
                ("gallery", "#606aa9"),
                ("file", "#5a849c"),
                ("location", "#5a8a7c"),
                ("contact", "#a17d63"),
                ("poll", "#8580ac"),
                ("audio", "#a8768b"),
            ],
            tint_h: 222.0,
            tint_s: 0.22,
            accent: "#606aa9",
            accent_dark: "#525b96",
            on_accent: "#ffffff",
            title_color: "#3e4680",
            saved_avatar: ["#8f96c6", "#5a6299"],
            out_text: "#1e2128",
            out_text2: "#454a68",
            out_accent: "#3f4b84",
            bubble_in: Some("#ffffff"),
            out_ctl: "#606aa9",
            out_ctl_on: "#ffffff",
            service: [42, 60, 98, 0xb3],
            out_grad: ["#e0e2f7", "#d5d8f2", "#dde0f6", "#d2d6f0"],
            names: [
                ("Red", "#a8606f"),
                ("Orange", "#a57455"),
                ("Violet", "#7469a6"),
                ("Green", "#4f8576"),
                ("Cyan", "#4f8199"),
                ("Blue", "#5d68a1"),
                ("Pink", "#9e6488"),
                ("Yellow", "#94804c"),
            ],
        },
        ThemeSpec {
            key: "dusk",
            title: "Dusk",
            zh: "黄昏",
            dark: true,
            stops: vec![
                (hsl_css(293.0, 13.5, 36.3), 12.84),
                (hsl_css(223.0, 41.0, 69.4), 85.99),
            ],
            overlay: BLACK,
            op_o1: 0.85,
            op_o2: 0.8,
            op_o3: 0.7,
            op_o4: 0.5,
            op_o5: 0.4,
            op_home: 0.85,
            wall_op: 0.8,
            list_op: 0.8,
            text: [
                ("header", "#f7f8fb"),
                ("normal", "#e6e7ee"),
                ("muted", "#a8aabd"),
                ("interactive", "#c4c6d4"),
                ("link", "#aab1e0"),
                ("brand", "#b3b8e0"),
                ("online", "#6bb38c"),
                ("danger", "#de716a"),
            ],
            surfaces: vec![
                ("list", "#1c1a26"),
                ("raised", "#282636"),
                ("sunken", "#110f18"),
                ("step", "#24222f"),
                ("divider", "#2c2a3a"),
                ("bubble_in", "#211f2c"),
                ("bubble_in_sel", "#2c2a3a"),
                ("panel", "#24222f"),
                ("menu", "#282636"),
                ("hover", "#24222f"),
                ("ripple", "#2c2a3a"),
                ("search", "#2c2a3a"),
                // white on the accent itself is only 3.7:1, so labelled fills sit one step deeper
                ("fill", "#6a70a6"),
                ("fill_over", "#5b6196"),
                ("danger_text", "#de716a"),
                ("danger_bold", "#de716a"),
                ("online_text", "#6bb38c"),
                ("muted_badge", "#5f5d78"),
                ("faint", "#77758e"),
                ("card", "#211f2c"),
            ],
            wall_light: None,
            wall_top: Some("#2d2839"),
            wall_bottom: Some("#323c53"),
            tertiary: "#8d8fa5",
            selection: "#2e3150",
            story_ring: ["#a493b3", "#95a3c6"],
            premium: ["#567899", "#6a70a6", "#736a9e", "#7d6697", "#88668f"],
            tones: [
                ("gallery", "#9aa0d0"),
                ("file", "#8fb0c8"),
                ("location", "#8fbfae"),
                ("contact", "#cfae94"),
                ("poll", "#aaa2d0"),
                ("audio", "#cf9fb2"),
            ],
            tint_h: 255.0,
            tint_s: 0.14,
            accent: "#7c82b8",
            accent_dark: "#6a70a6",
            on_accent: "#ffffff",
            title_color: "#c8ccec",
            saved_avatar: ["#9aa0d0", "#666ca0"],
            out_text: "#ffffff",
            out_text2: "#c8ccec",
            out_accent: "#dfe1f2",
            bubble_in: None,
            out_ctl: "#ffffff",
            out_ctl_on: "#4a4860",
            service: [34, 30, 52, 0xb3],
            out_grad: ["#4a5079", "#41476f", "#4d537d", "#3e446a"],
            names: [
                ("Red", "#d89aa6"),
                ("Orange", "#d6ae90"),
                ("Violet", "#b2a7d6"),
                ("Green", "#94c2b3"),
                ("Cyan", "#94bcd0"),
                ("Blue", "#a7afd6"),
                ("Pink", "#d0a2c2"),
                ("Yellow", "#d0be90"),
            ],
        },
    ]
}

pub fn avatar_tone_hex(col: &str) -> &'static str {
    match col {
        "Red" => "#d06478",
        "Orange" => "#d58a55",
        "Violet" => "#8a6fd2",
        "Green" => "#47a08a",
        "Cyan" => "#4993a2",
        "Blue" => "#6e6fbc",
        "Pink" => "#c665b0",
        "Yellow" => "#c9a046",
        _ => panic!("unknown avatar tone {col}"),
    }
}

pub fn avatar_pair(col: &str) -> (RgbF, RgbF) {
    let tone = parse_hex_rgb(avatar_tone_hex(col));
    let (h, l, s) = rgb_to_hls(
        tone[0] as f64 / 255.0,
        tone[1] as f64 / 255.0,
        tone[2] as f64 / 255.0,
    );
    let shift = if col == "Cyan" { 8.0 } else { 14.0 };
    let (tr, tg, tb) = hls_to_rgb(
        (h + shift / 360.0).rem_euclid(1.0),
        (l + 0.11).min(0.80),
        (s * 0.98).min(1.0),
    );
    let (br, bg, bb) = hls_to_rgb(
        (h - 6.0 / 360.0).rem_euclid(1.0),
        (l - 0.05).max(0.25),
        (s * 1.06).min(1.0),
    );
    (
        [
            py_round(tr * 255.0) as f64,
            py_round(tg * 255.0) as f64,
            py_round(tb * 255.0) as f64,
        ],
        [
            py_round(br * 255.0) as f64,
            py_round(bg * 255.0) as f64,
            py_round(bb * 255.0) as f64,
        ],
    )
}

pub fn fill_for_white(c: RgbF, ratio: f64) -> RgbF {
    let mut rgb = c;
    if contrast_f(WHITE, rgb) >= ratio {
        return rgb;
    }
    let (h, mut l, mut s) = rgb_to_hls(rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0);
    s *= 0.8;
    while contrast_f(WHITE, rgb) < ratio && l > 0.0 {
        l -= 0.01;
        let (r, g, b) = hls_to_rgb(h, l, s);
        rgb = [
            py_round(r * 255.0) as f64,
            py_round(g * 255.0) as f64,
            py_round(b * 255.0) as f64,
        ];
    }
    rgb
}

pub fn ensure_contrast(fg: RgbF, bgs: &[RgbF], ratio: f64) -> RgbF {
    let mut cur = fg;
    let (h, mut l, s) = rgb_to_hls(cur[0] / 255.0, cur[1] / 255.0, cur[2] / 255.0);
    let darker = lum_f(bgs[0]) > 0.4;
    for _ in 0..100 {
        if bgs.iter().all(|&b| contrast_f(cur, b) >= ratio) {
            return cur;
        }
        l = if darker {
            (l - 0.01).max(0.0)
        } else {
            (l + 0.01).min(1.0)
        };
        let (r, g, b) = hls_to_rgb(h, l, s);
        cur = [
            py_round(r * 255.0) as f64,
            py_round(g * 255.0) as f64,
            py_round(b * 255.0) as f64,
        ];
    }
    cur
}

/// 气泡里的红和绿：对比度够就用原色，不够时浅气泡取加深档、深气泡取提亮档（都是 `ramps.rs` 里的现成色阶）。
pub fn tone_on(c: RgbF, bg: RgbF, ratio: f64) -> RgbF {
    if contrast_f(c, bg) >= ratio {
        return c;
    }
    let f = |v: f64| {
        if lum_f(bg) < 0.2 {
            py_round(v * 0.55 + 255.0 * 0.45) as f64
        } else {
            py_round(v * 0.78) as f64
        }
    };
    [f(c[0]), f(c[1]), f(c[2])]
}

/// 同 [`tone_on`]，用在自己的气泡上：按渐变里最不利的那个颜色取档。
pub fn tone_on_out(spec: &ThemeSpec, c: RgbF, ratio: f64) -> RgbF {
    let worst = spec
        .out_grad
        .iter()
        .map(|h| rgb_to_f(parse_hex_rgb(h)))
        .min_by(|&x, &y| contrast_f(c, x).total_cmp(&contrast_f(c, y)))
        .expect("the outgoing gradient has colours");
    tone_on(c, worst, ratio)
}

fn grad_at(stops: &[(RgbF, f64)], t: f64) -> RgbF {
    if t <= stops[0].1 {
        return stops[0].0;
    }
    for w in stops.windows(2) {
        let ((c0, p0), (c1, p1)) = (w[0], w[1]);
        if t <= p1 {
            let f = if p1 == p0 { 0.0 } else { (t - p0) / (p1 - p0) };
            return mix(c1, c0, f);
        }
    }
    stops.last().unwrap().0
}

fn surface(spec: &ThemeSpec, op: f64) -> RgbF {
    let t = if !spec.dark { 38.0 } else { 50.0 };
    mix(spec.overlay, grad_at(&spec.stops, t), op)
}

pub struct Palette {
    pub rgb: IndexMap<String, RgbF>,
    pub sel_overlay: Rgba,
    pub service: Rgba,
}

impl Palette {
    pub fn get(&self, k: &str) -> RgbF {
        *self
            .rgb
            .get(k)
            .unwrap_or_else(|| panic!("missing palette key {k}"))
    }
}

pub fn build_palette(spec: &ThemeSpec) -> Palette {
    let mut rgb: IndexMap<String, RgbF> = IndexMap::new();
    let wall_mid = surface(spec, spec.wall_op);
    let list = surface(spec, spec.list_op);
    let mut raised = surface(spec, spec.op_o1);
    let mut sunken = surface(spec, spec.op_o3);
    rgb.insert("wall_mid".into(), wall_mid);
    rgb.insert("list".into(), list);
    rgb.insert("raised".into(), raised);
    rgb.insert("sunken".into(), sunken);

    let g0 = rgb_to_f(parse_hex_rgb(spec.out_grad[0]));
    let g1 = rgb_to_f(parse_hex_rgb(spec.out_grad[1]));
    let bubble_out = mix(g0, g1, 0.5);

    let sel_overlay = if spec.dark {
        sunken = surface(spec, spec.op_home);
        raised = surface(spec, spec.op_o3);
        rgb.insert("sunken".into(), sunken);
        rgb.insert("raised".into(), raised);
        rgb.insert("bubble_in".into(), surface(spec, spec.op_o4));
        rgb.insert("bubble_in_sel".into(), surface(spec, spec.op_o5));
        rgb.insert("bubble_out".into(), bubble_out);
        rgb.insert("bubble_out_sel".into(), mix(WHITE, bubble_out, 0.08));
        rgb.insert("hover".into(), mix(WHITE, list, 0.06));
        rgb.insert("ripple".into(), mix(WHITE, list, 0.10));
        rgb.insert("divider".into(), mix(WHITE, list, 0.08));
        rgb.insert("panel".into(), surface(spec, spec.op_o3));
        rgb.insert("menu".into(), surface(spec, spec.op_o3));
        rgb.insert("muted_badge".into(), rgb_to_f(parse_hex_rgb("#4e5058")));
        rgb.insert("out_time".into(), rgb_to_f(parse_hex_rgb(spec.out_text2)));
        rgb.insert("active_row".into(), mix(BLACK, spec.brand(), 0.35));
        [255, 255, 255, 0x14]
    } else {
        rgb.insert(
            "bubble_in".into(),
            rgb_to_f(parse_hex_rgb(spec.bubble_in.unwrap())),
        );
        rgb.insert("bubble_in_sel".into(), surface(spec, spec.op_o2));
        rgb.insert("bubble_out".into(), bubble_out);
        rgb.insert("bubble_out_sel".into(), mix(BLACK, bubble_out, 0.08));
        rgb.insert("hover".into(), mix(BLACK, list, 0.04));
        rgb.insert("ripple".into(), mix(BLACK, list, 0.08));
        rgb.insert("divider".into(), mix(BLACK, list, 0.08));
        rgb.insert("panel".into(), surface(spec, spec.op_o1));
        rgb.insert("menu".into(), surface(spec, spec.op_o1));
        rgb.insert("muted_badge".into(), rgb_to_f(parse_hex_rgb("#8b8ea1")));
        rgb.insert("out_time".into(), rgb_to_f(parse_hex_rgb(spec.out_text2)));
        rgb.insert("active_row".into(), spec.brand());
        [0, 0, 0, 0x10]
    };

    for &(k, v) in &spec.text {
        rgb.insert(k.into(), rgb_to_f(parse_hex_rgb(v)));
    }
    for &(k, v) in &spec.surfaces {
        rgb.insert(k.into(), rgb_to_f(parse_hex_rgb(v)));
    }
    rgb.insert("tertiary".into(), rgb_to_f(parse_hex_rgb(spec.tertiary)));
    if !rgb.contains_key("search") {
        let s = rgb["sunken"];
        rgb.insert("search".into(), s);
    }

    Palette {
        rgb,
        sel_overlay,
        service: spec.service,
    }
}

/// 永远深色的界面：通话、语音聊天、图片查看器。sky / violet / rose / green_mid / teal / accent_mid
/// 是渐变和按钮的底色，上面是白字，所以都压到 3.3:1 以上。
pub fn dark_ui(dark: bool) -> HashMap<&'static str, RgbF> {
    let entries: &[(&str, &str)] = if dark {
        &[
            ("bar", "#15141d"),
            ("bg", "#1c1a26"),
            ("raised", "#24222f"),
            ("dialog", "#24222f"),
            ("field", "#2c2a3a"),
            ("ripple", "#353347"),
            ("line", "#4a4860"),
            ("text", "#f7f8fb"),
            ("soft", "#c4c6d4"),
            ("sub", "#a8aabd"),
            ("icon", "#8d8fa5"),
            ("accent", "#aab1e0"),
            ("accent_mid", "#7c82b8"),
            ("sky", "#738fac"),
            ("violet", "#8f86bd"),
            ("rose", "#a77a96"),
            ("green", "#8fcca9"),
            ("green_mid", "#549a77"),
            ("teal", "#5b9391"),
            ("red", "#ec8a83"),
            ("red_mid", "#d0605d"),
        ]
    } else {
        &[
            ("bar", "#13161c"),
            ("bg", "#1a1e26"),
            ("raised", "#222731"),
            ("dialog", "#1c2028"),
            ("field", "#2a303b"),
            ("ripple", "#353c49"),
            ("line", "#4a5263"),
            ("text", "#f6f8fc"),
            ("soft", "#c5ccda"),
            ("sub", "#a8b0c1"),
            ("icon", "#8a93a6"),
            ("accent", "#a7aee0"),
            ("accent_mid", "#6c76b8"),
            ("sky", "#6b8ca8"),
            ("violet", "#8e84c2"),
            ("rose", "#a8768b"),
            ("green", "#8fcca9"),
            ("green_mid", "#529672"),
            ("teal", "#558f91"),
            ("red", "#ec8a83"),
            ("red_mid", "#cf5d5c"),
        ]
    };
    entries
        .iter()
        .map(|&(k, v)| (k, rgb_to_f(parse_hex_rgb(v))))
        .collect()
}

pub fn identity_colors(dark: bool) -> HashMap<&'static str, RgbF> {
    let entries: &[(&str, &str)] = if !dark {
        &[
            ("color_lightblue", "#6a87a6"),
            ("color_blue", "#5d6bae"),
            ("color_green", "#41845a"),
            ("color_lightgreen", "#66863c"),
            ("color_red", "#bb4a50"),
            ("color_orange", "#b16a36"),
            ("color_yellow", "#987425"),
            ("color_purple", "#7c65b6"),
            ("color_cyan", "#3d8286"),
            ("chart_indigo", "#45437f"),
            ("stories_circle_closeFriends1", "#93bf6a"),
            ("stories_circle_closeFriends2", "#4f9f72"),
            ("stories_circle_live1", "#d85f4a"),
            ("stories_circle_live2", "#c64d64"),
            ("file_red", "#c9646a"),
            ("file_yellow", "#cf9a55"),
            ("file_green", "#5a9a78"),
            ("file_blue", "#5a849c"),
        ]
    } else {
        &[
            // 这一组既当文字（金额、状态），又当底色压白字（标签、按钮），所以取两头都看得清的亮度：
            // 在列表上约 4.6:1，压白字约 3.7:1
            ("color_lightblue", "#6b87a5"),
            ("color_blue", "#7781bd"),
            ("color_green", "#57916b"),
            ("color_lightgreen", "#718d4c"),
            ("color_red", "#cf645e"),
            ("color_orange", "#c1703c"),
            ("color_yellow", "#a0803a"),
            ("color_purple", "#9177c6"),
            ("color_cyan", "#528e8e"),
            ("chart_indigo", "#aaa5df"),
            ("stories_circle_closeFriends1", "#b4d48a"),
            ("stories_circle_closeFriends2", "#6cb88e"),
            ("stories_circle_live1", "#d85f4a"),
            ("stories_circle_live2", "#c64d64"),
            ("file_red", "#d88585"),
            ("file_yellow", "#dcae74"),
            ("file_green", "#7fb79a"),
            ("file_blue", "#86aac0"),
        ]
    };
    entries
        .iter()
        .map(|&(k, v)| (k, rgb_to_f(parse_hex_rgb(v))))
        .collect()
}

/// 统计图、存储空间和流量环形图的颜色：(Telegram 的颜色名, 身份色)。
/// 环形图上压着白字，折线画在列表上，所以直接用两头都看得清的身份色。
pub const CHART_LINES: [(&str, &str); 10] = [
    ("blue", "color_blue"),
    ("green", "color_green"),
    ("red", "color_red"),
    ("lightblue", "color_lightblue"),
    ("lightgreen", "color_lightgreen"),
    ("golden", "color_yellow"),
    ("orange", "color_orange"),
    ("purple", "color_purple"),
    ("cyan", "color_cyan"),
    // 只出现在折线图里，和蓝、紫靠明暗区分
    ("indigo", "chart_indigo"),
];

fn is_greenish_out_key(key: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(chat_out|chat_msgIv\w*Out|^historyScroll|SentIconFg)").unwrap()
    });
    if re.is_match(key) {
        return true;
    }
    let bytes = key.as_bytes();
    let mut start = 0;
    while let Some(rel) = key[start..].find("Out") {
        let end = start + rel + 3;
        if end == bytes.len() || bytes[end].is_ascii_uppercase() || bytes[end] == b'_' {
            return true;
        }
        start = start + rel + 1;
    }
    false
}

pub fn recolor(rgb: Rgb, spec: &ThemeSpec, key: &str) -> Rgb {
    let (h, l, s) = rgb_to_hls(
        rgb[0] as f64 / 255.0,
        rgb[1] as f64 / 255.0,
        rgb[2] as f64 / 255.0,
    );
    let hd = h * 360.0;
    let dark = spec.dark;
    let bluish = (185.0..=250.0).contains(&hd);
    let acc = parse_hex_rgb(spec.accent);
    let (ah, _, as_) = rgb_to_hls(
        acc[0] as f64 / 255.0,
        acc[1] as f64 / 255.0,
        acc[2] as f64 / 255.0,
    );
    let greenish_out = (60.0..=170.0).contains(&hd) && s > 0.12 && is_greenish_out_key(key);

    let (nh, nl, ns) = if (bluish && s > 0.35 && (l > 0.28 || !dark)) || greenish_out {
        (ah, l, s.min(as_))
    } else if s < 0.14 || (dark && bluish && l <= 0.28) || (bluish && s <= 0.35) {
        let mut nl = l;
        let mut ns = if dark || l > 0.8 { spec.tint_s } else { 0.05 };
        if dark && l > 0.85 {
            ns = 0.05;
        }
        if dark
            && l < 0.09
            && ["ackground", "Bg", "actionBar", "divider", "Panel", "Search"]
                .iter()
                .any(|t| key.contains(t))
        {
            nl = 0.09;
        }
        if !dark && l > 0.97 && (key.contains("ackground") || key.ends_with("Bg")) {
            nl = 0.965;
        }
        (spec.tint_h / 360.0, nl, ns)
    } else {
        return rgb;
    };

    let (r, g, b) = hls_to_rgb(nh, nl, ns);
    [
        py_round_u8(r * 255.0),
        py_round_u8(g * 255.0),
        py_round_u8(b * 255.0),
    ]
}

pub fn darkify(v: u32, spec: &ThemeSpec, key: &str) -> u32 {
    static TEXT_KEY_RE: OnceLock<Regex> = OnceLock::new();
    let text_re = TEXT_KEY_RE
        .get_or_init(|| Regex::new(r"(Text|Icon|Arrow|Line|Name|Progress|Check|Title)").unwrap());

    let a = (v >> 24) & 0xff;
    let mut rgb = [
        ((v >> 16) & 0xff) as u8,
        ((v >> 8) & 0xff) as u8,
        (v & 0xff) as u8,
    ];
    let (_, l, s_) = rgb_to_hls(
        rgb[0] as f64 / 255.0,
        rgb[1] as f64 / 255.0,
        rgb[2] as f64 / 255.0,
    );
    if a < 0xf0 {
        if s_ >= 0.14 {
            rgb = recolor(rgb, spec, key);
        }
        return (a << 24) | ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | (rgb[2] as u32);
    }
    if s_ < 0.14 {
        let mut nl = if l > 0.5 {
            0.09 + (1.0 - l) * 0.86
        } else {
            1.0 - l * 0.9
        };
        if l > 0.5 && nl < 0.09 {
            nl = 0.09;
        }
        let ns = if nl < 0.6 { spec.tint_s } else { 0.06 };
        let (r, g, b) = hls_to_rgb(spec.tint_h / 360.0, nl, ns);
        rgb = [
            py_round_u8(r * 255.0),
            py_round_u8(g * 255.0),
            py_round_u8(b * 255.0),
        ];
    } else {
        rgb = recolor(rgb, spec, key);
        let (h2, l2, s2) = rgb_to_hls(
            rgb[0] as f64 / 255.0,
            rgb[1] as f64 / 255.0,
            rgb[2] as f64 / 255.0,
        );
        if l2 > 0.85 {
            let (r, g, b) = hls_to_rgb(h2, 0.2, s2.min(0.22));
            rgb = [
                py_round_u8(r * 255.0),
                py_round_u8(g * 255.0),
                py_round_u8(b * 255.0),
            ];
        } else if l2 < 0.62 && text_re.is_match(key) {
            let (r, g, b) = hls_to_rgb(h2, 0.72, s2.min(0.6));
            rgb = [
                py_round_u8(r * 255.0),
                py_round_u8(g * 255.0),
                py_round_u8(b * 255.0),
            ];
        }
    }
    (a << 24) | ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | (rgb[2] as u32)
}

/// 确定性 SplitMix64 PRNG，用于给 2560x1600 自由渐变壁纸施加 `[-1, 1]` 三角抖动消除色带。
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    #[inline]
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64))
    }
}

const TG_POINTS: [(f64, f64); 4] = [(0.80, 0.90), (0.35, 0.75), (0.20, 0.10), (0.65, 0.25)];

/// 渲染 Telegram 4 色自由渐变壁纸并编码为 JPEG（quality=94）。
pub fn render_freeform_jpeg(cols: &[String; 4], w: u32, h: u32) -> Result<Vec<u8>, String> {
    let parsed: [RgbF; 4] = [
        rgb_to_f(parse_hex_rgb(&cols[0])),
        rgb_to_f(parse_hex_rgb(&cols[1])),
        rgb_to_f(parse_hex_rgb(&cols[2])),
        rgb_to_f(parse_hex_rgb(&cols[3])),
    ];
    let mut img = RgbImage::new(w, h);
    let mut rng = SplitMix64(2);
    let wf = w as f64;
    let hf = h as f64;

    for y in 0..h {
        let cy = y as f64 / hf - 0.5;
        for x in 0..w {
            let cx = x as f64 / wf - 0.5;
            let dist = (cx * cx + cy * cy).sqrt();
            let theta = (0.35 * dist).powi(2) * 0.8 * 8.0;
            let (st, ct) = theta.sin_cos();
            let px = (0.5 + cx * ct - cy * st).clamp(0.0, 1.0);
            let py = (0.5 + cx * st + cy * ct).clamp(0.0, 1.0);

            let mut acc = [0.0f64; 3];
            let mut wsum = 0.0f64;
            for (&(qx, qy), &col) in TG_POINTS.iter().zip(parsed.iter()) {
                let d = (0.9 - ((px - qx).powi(2) + (py - qy).powi(2)).sqrt())
                    .max(0.0)
                    .powi(4);
                acc[0] += d * col[0];
                acc[1] += d * col[1];
                acc[2] += d * col[2];
                wsum += d;
            }
            let r = py_round_u8(acc[0] / wsum + rng.next_f64() - rng.next_f64());
            let g = py_round_u8(acc[1] / wsum + rng.next_f64() - rng.next_f64());
            let b = py_round_u8(acc[2] / wsum + rng.next_f64() - rng.next_f64());
            img.put_pixel(x, y, image::Rgb([r, g, b]));
        }
    }

    let mut buf = Vec::new();
    let mut enc = JpegEncoder::new_with_quality(&mut buf, 94);
    enc.encode(img.as_raw(), w, h, ColorType::Rgb8.into())
        .map_err(|e| format!("JPEG encode error: {e}"))?;
    Ok(buf)
}
