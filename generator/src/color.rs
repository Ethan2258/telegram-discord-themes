//! 色彩基础类型与精确等价于 CPython 标准库的数学运算。

pub type Rgb = [u8; 3];
pub type Rgba = [u8; 4];
pub type RgbF = [f64; 3];

pub const WHITE: RgbF = [255.0, 255.0, 255.0];
pub const BLACK: RgbF = [0.0, 0.0, 0.0];

/// 与 Python 3 `round()` 完全一致的 IEEE 754 银行家舍入（round half to even）。
#[inline]
pub fn py_round(x: f64) -> i32 {
    x.round_ties_even() as i32
}

#[inline]
pub fn py_round_u8(x: f64) -> u8 {
    x.round_ties_even().clamp(0.0, 255.0) as u8
}

#[inline]
pub fn rgb_to_f(c: Rgb) -> RgbF {
    [c[0] as f64, c[1] as f64, c[2] as f64]
}

#[inline]
pub fn parse_hex_rgb(s: &str) -> Rgb {
    let h = s.trim_start_matches('#');
    let r = u8::from_str_radix(&h[0..2], 16).expect("valid hex r");
    let g = u8::from_str_radix(&h[2..4], 16).expect("valid hex g");
    let b = u8::from_str_radix(&h[4..6], 16).expect("valid hex b");
    [r, g, b]
}

/// 解析 `#rrggbb` 或 tdesktop 格式 `#rrggbbaa`。
#[inline]
pub fn parse_tdesk_hex(s: &str) -> (Rgb, u8) {
    let h = s.trim_start_matches('#');
    let rgb = parse_hex_rgb(h);
    let a = if h.len() == 8 {
        u8::from_str_radix(&h[6..8], 16).expect("valid hex a")
    } else {
        255
    };
    (rgb, a)
}

/// 对应 Python `hexc(rgb, a=255)`（用于 tdesktop / CSS / wall4）。
pub fn hexc(rgb: RgbF) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        py_round_u8(rgb[0]),
        py_round_u8(rgb[1]),
        py_round_u8(rgb[2])
    )
}

#[inline]
pub fn mix(top: RgbF, bottom: RgbF, a: f64) -> RgbF {
    [
        top[0] * a + bottom[0] * (1.0 - a),
        top[1] * a + bottom[1] * (1.0 - a),
        top[2] * a + bottom[2] * (1.0 - a),
    ]
}

/// 精确等价于 CPython `colorsys.rgb_to_hls(r, g, b)`（分量范围 0.0..=1.0）。
pub fn rgb_to_hls(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let maxc = r.max(g).max(b);
    let minc = r.min(g).min(b);
    let sumc = maxc + minc;
    let rangec = maxc - minc;
    let l = sumc / 2.0;
    if minc == maxc {
        return (0.0, l, 0.0);
    }
    let s = if l <= 0.5 {
        rangec / sumc
    } else {
        rangec / (2.0 - maxc - minc)
    };
    let rc = (maxc - r) / rangec;
    let gc = (maxc - g) / rangec;
    let bc = (maxc - b) / rangec;
    let h = if r == maxc {
        bc - gc
    } else if g == maxc {
        2.0 + rc - bc
    } else {
        4.0 + gc - rc
    };
    ((h / 6.0).rem_euclid(1.0), l, s)
}

fn hls_v(m1: f64, m2: f64, hue: f64) -> f64 {
    let hue = hue.rem_euclid(1.0);
    if hue < 1.0 / 6.0 {
        return m1 + (m2 - m1) * hue * 6.0;
    }
    if hue < 0.5 {
        return m2;
    }
    if hue < 2.0 / 3.0 {
        return m1 + (m2 - m1) * (2.0 / 3.0 - hue) * 6.0;
    }
    m1
}

/// 精确等价于 CPython `colorsys.hls_to_rgb(h, l, s)`。
pub fn hls_to_rgb(h: f64, l: f64, s: f64) -> (f64, f64, f64) {
    if s == 0.0 {
        return (l, l, l);
    }
    let m2 = if l <= 0.5 {
        l * (1.0 + s)
    } else {
        l + s - (l * s)
    };
    let m1 = 2.0 * l - m2;
    (
        hls_v(m1, m2, h + 1.0 / 3.0),
        hls_v(m1, m2, h),
        hls_v(m1, m2, h - 1.0 / 3.0),
    )
}

#[inline]
pub fn hsl_css(h_deg: f64, s_pct: f64, l_pct: f64) -> RgbF {
    let (r, g, b) = hls_to_rgb(h_deg / 360.0, l_pct / 100.0, s_pct / 100.0);
    [
        py_round(r * 255.0) as f64,
        py_round(g * 255.0) as f64,
        py_round(b * 255.0) as f64,
    ]
}

#[inline]
pub fn hls_rgb_u8(h_deg: f64, l: f64, s: f64) -> Rgb {
    let (r, g, b) = hls_to_rgb(h_deg / 360.0, l, s);
    [
        py_round_u8(r * 255.0),
        py_round_u8(g * 255.0),
        py_round_u8(b * 255.0),
    ]
}

/// WCAG 相对亮度（对齐 `autopair.py` / `gen.py` / `check.py` 阈值 `0.03928`）。
#[inline]
pub fn lum_f(c: RgbF) -> f64 {
    let f = |x: f64| {
        let v = x / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

#[inline]
pub fn lum_u8(c: Rgb) -> f64 {
    lum_f(rgb_to_f(c))
}

#[inline]
pub fn contrast_f(a: RgbF, b: RgbF) -> f64 {
    let la = lum_f(a);
    let lb = lum_f(b);
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[inline]
pub fn over_rgba_f(fg: Rgba, bg: RgbF) -> RgbF {
    let a = fg[3] as f64 / 255.0;
    [
        fg[0] as f64 * a + bg[0] * (1.0 - a),
        fg[1] as f64 * a + bg[1] * (1.0 - a),
        fg[2] as f64 * a + bg[2] * (1.0 - a),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_ties_even_matches_python() {
        assert_eq!(py_round(122.5), 122);
        assert_eq!(py_round(123.5), 124);
        assert_eq!(py_round(0.5), 0);
        assert_eq!(py_round(1.5), 2);
    }

    #[test]
    fn colorsys_roundtrip_matches_python() {
        let (h, l, s) = rgb_to_hls(
            0x60 as f64 / 255.0,
            0x6a as f64 / 255.0,
            0xa9 as f64 / 255.0,
        );
        let (r, g, b) = hls_to_rgb(h, l, s);
        assert_eq!(
            [
                py_round_u8(r * 255.0),
                py_round_u8(g * 255.0),
                py_round_u8(b * 255.0)
            ],
            [0x60, 0x6a, 0xa9]
        );
    }
}
