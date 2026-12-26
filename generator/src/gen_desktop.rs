/// Desktop `.tdesktop-theme` 主题构建器（精确对应 `gen.py` Desktop 部分）。
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use indexmap::IndexMap;
use regex::Regex;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::color::{mix, parse_hex_rgb, parse_tdesk_hex, rgb_to_f, Rgba, BLACK, WHITE};
use crate::fixers::fix_desktop;
use crate::ramps::{is_protected, Snapper};
use crate::spec::{
    avatar_pair, avatar_tone_hex, dark_ui, darkify, ensure_contrast, fill_for_white,
    identity_colors, recolor, render_freeform_jpeg, round_rgb_f, ColorVal, Palette, ThemeSpec,
    CHART_LINES,
};

pub fn tdesk_base(upstream_dir: &Path, dark: bool) -> Result<Vec<(String, String)>, String> {
    static LINE_RE: OnceLock<Regex> = OnceLock::new();
    let line_re =
        LINE_RE.get_or_init(|| Regex::new(r"^(\w+):\s*([#\w]+)(?:\s*\|\s*\w+)?;").unwrap());

    let path = if dark {
        upstream_dir.join("nightdt").join("colors.tdesktop-theme")
    } else {
        upstream_dir.join("colors.palette")
    };
    let text =
        fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let mut entries = Vec::new();
    for line in text.lines() {
        if let Some(caps) = line_re.captures(line) {
            entries.push((caps[1].to_string(), caps[2].to_string()));
        }
    }
    Ok(entries)
}

fn tdesk_dark_ui(spec: &ThemeSpec, p: &Palette) -> IndexMap<String, ColorVal> {
    let r = dark_ui(spec.dark);
    let rc = |k: &str| ColorVal::rgb(round_rgb_f(r[k]));
    let rca = |k: &str, a: u8| ColorVal::rgba(round_rgb_f(r[k]), a);

    let entries: Vec<(&str, ColorVal)> = vec![
        ("mediaviewBg", rca("bg", 0xeb)),
        ("mediaviewCaptionBg", rca("bar", 0x80)),
        ("mediaviewMenuBg", rc("raised")),
        ("mediaviewMenuBgOver", rc("field")),
        ("mediaviewMenuBgRipple", rc("ripple")),
        ("mediaviewMenuFg", rc("text")),
        ("mediaviewTextLinkFg", rc("accent")),
        ("mediaviewPlaybackActive", rc("soft")),
        ("mediaviewPlaybackActiveOver", rc("text")),
        ("mediaviewPlaybackInactive", rc("raised")),
        ("mediaviewPlaybackInactiveOver", rc("line")),
        ("callBg", rca("bg", 0xf2)),
        ("callBgOpaque", rc("bg")),
        ("callBgButton", rca("bg", 0x7f)),
        ("callNameFg", rc("text")),
        ("callStatusFg", rc("sub")),
        ("callIconFgActive", rc("bar")),
        ("callAnswerBg", rc("green_mid")),
        (
            "callAnswerRipple",
            ColorVal::rgb(round_rgb_f(mix(BLACK, r["green_mid"], 0.15))),
        ),
        ("callAnswerBgOuter", rca("green_mid", 0x26)),
        ("callHangupBg", rc("red_mid")),
        (
            "callHangupRipple",
            ColorVal::rgb(round_rgb_f(mix(BLACK, r["red_mid"], 0.15))),
        ),
        ("callArrowFg", ColorVal::rgb(round_rgb_f(p.get("online")))),
        (
            "callArrowMissedFg",
            ColorVal::rgb(round_rgb_f(p.get("danger"))),
        ),
        (
            "callBarBgMuted",
            ColorVal::rgb(round_rgb_f(p.get("muted_badge"))),
        ),
        ("groupCallBg", rc("bg")),
        ("groupCallActiveFg", rc("accent")),
        ("groupCallMembersBg", rc("raised")),
        ("groupCallMembersBgOver", rc("field")),
        ("groupCallMembersBgRipple", rc("ripple")),
        ("groupCallMembersFg", rc("text")),
        ("groupCallMemberActiveIcon", rc("green")),
        ("groupCallMemberActiveStatus", rc("green")),
        ("groupCallMemberInactiveIcon", rc("icon")),
        ("groupCallMemberInactiveStatus", rc("accent")),
        ("groupCallMemberMutedIcon", rc("red")),
        ("groupCallMemberNotJoinedStatus", rc("sub")),
        ("groupCallIconFg", rc("text")),
        ("groupCallLive1", rc("green_mid")),
        ("groupCallLive2", rc("teal")),
        ("groupCallMuted1", rc("accent_mid")),
        ("groupCallMuted2", rc("sky")),
        ("groupCallForceMutedBar1", rc("rose")),
        ("groupCallForceMutedBar2", rc("violet")),
        ("groupCallForceMutedBar3", rc("accent_mid")),
        ("groupCallForceMuted1", rc("sky")),
        ("groupCallForceMuted2", rc("violet")),
        ("groupCallForceMuted3", rc("red_mid")),
        ("groupCallMenuBg", rc("raised")),
        ("groupCallMenuBgOver", rc("field")),
        ("groupCallMenuBgRipple", rc("ripple")),
        ("groupCallLeaveBg", rca("red_mid", 0x7f)),
        ("groupCallLeaveBgRipple", rca("red_mid", 0x9e)),
    ];
    entries
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect()
}

fn tdesk_identity(spec: &ThemeSpec, p: &Palette) -> IndexMap<String, ColorVal> {
    let id = identity_colors(spec.dark);
    let mut ov: IndexMap<String, ColorVal> = IndexMap::new();
    for (line, color) in CHART_LINES {
        let (first, rest) = line.split_at(1);
        ov.insert(
            format!("statisticsChartLine{}{rest}", first.to_uppercase()),
            ColorVal::rgb(id[color]),
        );
    }
    let entries: Vec<(&str, ColorVal)> = vec![
        // 窗口顶部「系统版本太旧」的提示条，上面是白字
        (
            "outdateSoonBg",
            ColorVal::rgb(fill_for_white(id["color_orange"], 4.5)),
        ),
        (
            "outdatedBg",
            ColorVal::rgb(fill_for_white(p.get("danger"), 4.5)),
        ),
        ("mediaviewFileRedCornerFg", ColorVal::rgb(id["file_red"])),
        (
            "mediaviewFileYellowCornerFg",
            ColorVal::rgb(id["file_yellow"]),
        ),
        (
            "mediaviewFileGreenCornerFg",
            ColorVal::rgb(id["file_green"]),
        ),
        ("mediaviewFileBlueCornerFg", ColorVal::rgb(id["file_blue"])),
        (
            "paymentsTipActive",
            ColorVal::rgb(round_rgb_f(p.get("online_text"))),
        ),
        (
            "searchedTextMatchBg",
            ColorVal::from_hex(if !spec.dark { "#f1d58f" } else { "#efd49a" }),
        ),
        (
            "searchedTextMatchFg",
            ColorVal::from_hex(if !spec.dark { "#1e2128" } else { "#15141d" }),
        ),
        (
            "searchedTextCurrentMatchFg",
            ColorVal::from_hex(if !spec.dark { "#1e2128" } else { "#15141d" }),
        ),
    ];
    ov.extend(entries.into_iter().map(|(k, v)| (k.to_string(), v)));
    ov
}

fn tdesk_overrides(spec: &ThemeSpec, p: &Palette) -> IndexMap<String, ColorVal> {
    let d = spec.dark;
    let brand = spec.brand();
    let brand_dark = spec.brand_dark();
    let out_text = rgb_to_f(parse_hex_rgb(spec.out_text));
    let out_accent = rgb_to_f(parse_hex_rgb(spec.out_accent));
    let on_accent = rgb_to_f(parse_hex_rgb(spec.on_accent));
    let out_ctl = rgb_to_f(parse_hex_rgb(spec.out_ctl));
    let out_ctl_on = rgb_to_f(parse_hex_rgb(spec.out_ctl_on));

    let mut ov: IndexMap<String, ColorVal> = IndexMap::new();
    let mut put = |k: &str, v: ColorVal| {
        ov.insert(k.to_string(), v);
    };

    put("windowBg", ColorVal::rgb(p.get("list")));
    put("windowFg", ColorVal::rgb(p.get("normal")));
    put("windowBgRipple", ColorVal::rgb(p.get("ripple")));
    put("windowFgOver", ColorVal::rgb(p.get("normal")));
    put("windowSubTextFg", ColorVal::rgb(p.get("muted")));
    put("windowSubTextFgOver", ColorVal::rgb(p.get("muted")));
    put("windowBoldFg", ColorVal::rgb(p.get("header")));
    put("windowBoldFgOver", ColorVal::rgb(p.get("header")));
    put("windowBgActive", ColorVal::rgb(brand));
    put("windowActiveTextFg", ColorVal::rgb(p.get("brand")));
    // 主按钮在电脑版有 160 多个样式在用，底色只当底色，可以放心取压白字够清楚的那一档
    put("activeButtonBg", ColorVal::rgb(p.get("fill")));
    put("activeButtonBgOver", ColorVal::rgb(p.get("fill_over")));
    // 按下的波纹：浅色主题往深走，深色主题往亮走，才和悬停色分得开
    put(
        "activeButtonBgRipple",
        ColorVal::rgb(if d {
            brand
        } else {
            mix(BLACK, p.get("fill_over"), 0.15)
        }),
    );
    put("lightButtonFg", ColorVal::rgb(p.get("brand")));
    put("lightButtonBgOver", ColorVal::rgb(p.get("hover")));
    put("lightButtonBgRipple", ColorVal::rgb(p.get("ripple")));
    put("titleFg", ColorVal::rgb(p.get("muted")));
    put("titleFgActive", ColorVal::rgb(p.get("normal")));
    put("dialogsBg", ColorVal::rgb(p.get("list")));
    put("dialogsNameFg", ColorVal::rgb(p.get("header")));
    put("dialogsTextFg", ColorVal::rgb(p.get("muted")));
    put("dialogsTextFgService", ColorVal::rgb(p.get("brand")));
    put("dialogsDraftFg", ColorVal::rgb(p.get("danger_text")));
    put("dialogsDateFg", ColorVal::rgb(p.get("tertiary")));
    put("dialogsUnreadBg", ColorVal::rgb(p.get("fill")));
    put("dialogsUnreadBgMuted", ColorVal::rgb(p.get("muted_badge")));
    put("dialogsSentIconFg", ColorVal::rgb(p.get("brand")));
    put("dialogsVerifiedIconBg", ColorVal::rgb(brand));
    put("dialogsMenuIconFg", ColorVal::rgb(p.get("interactive")));
    put("dialogsMenuIconFgOver", ColorVal::rgb(p.get("normal")));
    put("filterInputBorderFg", ColorVal::rgb(brand));
    put("sideBarBgRipple", ColorVal::rgb(p.get("ripple")));
    put("sideBarTextFg", ColorVal::rgb(p.get("muted")));
    put("sideBarTextFgActive", ColorVal::rgb(p.get("header")));
    put("sideBarIconFg", ColorVal::rgb(p.get("interactive")));
    put(
        "sideBarIconFgActive",
        ColorVal::rgb(if !d { brand } else { p.get("brand") }),
    );
    put("sideBarBadgeBg", ColorVal::rgb(p.get("fill")));
    put("sideBarBadgeBgMuted", ColorVal::rgb(p.get("muted_badge")));
    put("historyComposeAreaFg", ColorVal::rgb(p.get("normal")));
    put("historyComposeAreaFgService", ColorVal::rgb(p.get("muted")));
    put("historyComposeIconFg", ColorVal::rgb(p.get("interactive")));
    put("historyComposeIconFgOver", ColorVal::rgb(p.get("normal")));
    put("historySendIconFg", ColorVal::rgb(brand));
    put("historySendIconFgOver", ColorVal::rgb(brand_dark));
    put("historyComposeButtonBgOver", ColorVal::rgb(p.get("hover")));
    put(
        "historyComposeButtonBgRipple",
        ColorVal::rgb(p.get("ripple")),
    );
    put("historyReplyIconFg", ColorVal::rgb(brand));
    put("msgInBg", ColorVal::rgb(p.get("bubble_in")));
    put("msgInBgSelected", ColorVal::rgb(p.get("bubble_in_sel")));
    put("msgOutBg", ColorVal::rgb(p.get("bubble_out")));
    put("msgOutBgSelected", ColorVal::rgb(p.get("bubble_out_sel")));
    put("historyTextInFg", ColorVal::rgb(p.get("normal")));
    put("historyTextOutFg", ColorVal::rgb(out_text));
    put("msgInDateFg", ColorVal::rgb(p.get("tertiary")));
    put("msgOutDateFg", ColorVal::rgb(p.get("out_time")));
    put("msgInDateFgSelected", ColorVal::rgb(p.get("tertiary")));
    put("msgOutDateFgSelected", ColorVal::rgb(p.get("out_time")));
    put("historyOutIconFg", ColorVal::rgb(out_accent));
    put("historyOutIconFgSelected", ColorVal::rgb(out_accent));
    put("historyLinkInFg", ColorVal::rgb(p.get("link")));
    put("historyLinkOutFg", ColorVal::rgb(out_accent));
    put("msgInReplyBarColor", ColorVal::rgb(brand));
    put("msgInServiceFg", ColorVal::rgb(p.get("brand")));
    put("msgOutServiceFg", ColorVal::rgb(out_accent));
    put("msgServiceBg", ColorVal::from_rgba_u8(p.service));
    put("msgServiceFg", ColorVal::rgb(WHITE));
    put("msgServiceBgSelected", ColorVal::rgba(brand_dark, 0xb3));
    put("msgServiceFgSelected", ColorVal::rgb(WHITE));
    let shadow = if !d {
        ColorVal::from_rgba_u8([0, 0, 0, 0x14])
    } else {
        ColorVal::from_rgba_u8([0, 0, 0, 0x33])
    };
    put("msgInShadow", shadow);
    put("msgOutShadow", shadow);
    put("historyUnreadBarBg", ColorVal::rgb(p.get("panel")));
    put("historyUnreadBarFg", ColorVal::rgb(p.get("brand")));
    put("menuBgRipple", ColorVal::rgb(p.get("ripple")));
    put("menuIconFg", ColorVal::rgb(p.get("interactive")));
    put("menuIconFgOver", ColorVal::rgb(p.get("normal")));
    put("boxTextFg", ColorVal::rgb(p.get("normal")));
    put("boxTitleFg", ColorVal::rgb(p.get("header")));
    put("boxDivider", ColorVal::rgb(p.get("divider")));
    put("scrollBarBg", ColorVal::rgba(p.get("muted"), 0x55));
    put("scrollBarBgOver", ColorVal::rgba(p.get("muted"), 0x88));
    put("checkboxFg", ColorVal::rgb(p.get("muted")));
    put("sliderBgActive", ColorVal::rgb(brand));
    put("mediaPlayerActiveFg", ColorVal::rgb(brand));
    put("emojiIconFgActive", ColorVal::rgb(brand));
    put("profileVerifiedCheckBg", ColorVal::rgb(brand));
    put("profileVerifiedCheckFg", ColorVal::rgb(WHITE));
    put("introTitleFg", ColorVal::rgb(p.get("header")));
    put("introDescriptionFg", ColorVal::rgb(p.get("muted")));

    let base = p.get("list");
    let step = mix(if !d { BLACK } else { WHITE }, base, 0.035);
    let sel = rgb_to_f(parse_hex_rgb(spec.selection));

    put("boxBg", ColorVal::rgb(base));
    put("menuBg", ColorVal::rgb(base));
    put("boxSearchBg", ColorVal::rgb(base));
    put("contactsBg", ColorVal::rgb(base));
    put("introBg", ColorVal::rgb(base));
    put("lightButtonBg", ColorVal::rgb(base));
    put("filterInputActiveBg", ColorVal::rgb(base));
    put("emojiPanBg", ColorVal::rgb(base));
    put("notificationBg", ColorVal::rgb(base));
    put("windowShadowFgFallback", ColorVal::rgb(base));
    // 窗口标题栏：三个按钮平时和标题栏同色，悬停才有底色
    for k in [
        "titleBg",
        "titleBgActive",
        "titleButtonBg",
        "titleButtonBgActive",
        "titleButtonCloseBg",
        "titleButtonCloseBgActive",
    ] {
        put(k, ColorVal::rgb(base));
    }
    for k in ["titleButtonFg", "titleButtonCloseFg"] {
        put(k, ColorVal::rgb(p.get("tertiary")));
    }
    for k in ["titleButtonFgActive", "titleButtonCloseFgActive"] {
        put(k, ColorVal::rgb(p.get("interactive")));
    }
    for k in ["titleButtonFgOver", "titleButtonFgActiveOver"] {
        put(k, ColorVal::rgb(p.get("normal")));
    }
    for k in ["titleButtonBgOver", "titleButtonBgActiveOver"] {
        put(k, ColorVal::rgb(p.get("ripple")));
    }
    // 设置里"自定义通知"的示意小图
    put("notificationSampleNameFg", ColorVal::rgb(p.get("muted")));
    for k in ["notificationSampleTextFg", "notificationSampleCloseFg"] {
        put(k, ColorVal::rgb(p.get("tertiary")));
    }
    put("topBarBg", ColorVal::rgb(base));
    put("historyComposeAreaBg", ColorVal::rgb(base));
    put("historyComposeButtonBg", ColorVal::rgb(base));
    put("historyPinnedBg", ColorVal::rgb(base));
    put("historyReplyBg", ColorVal::rgb(base));
    put("sideBarBg", ColorVal::rgb(step));
    put("sideBarBgActive", ColorVal::rgb(base));
    put("boxDividerBg", ColorVal::rgb(step));
    put(
        "boxDividerFg",
        if !d {
            ColorVal::from_rgba_u8([0, 0, 0, 0x0a])
        } else {
            ColorVal::from_rgba_u8([0, 0, 0, 0x33])
        },
    );
    put("windowBgOver", ColorVal::rgb(step));
    put("dialogsBgOver", ColorVal::rgb(step));
    put("menuBgOver", ColorVal::rgb(step));
    put("contactsBgOver", ColorVal::rgb(step));
    put("filterInputInactiveBg", ColorVal::rgb(step));
    put(
        "sliderBgInactive",
        ColorVal::rgb(mix(if !d { BLACK } else { WHITE }, base, 0.1)),
    );
    put("dialogsNameFgOver", ColorVal::rgb(p.get("header")));
    put("dialogsDateFgOver", ColorVal::rgb(p.get("tertiary")));
    put("dialogsTextFgOver", ColorVal::rgb(p.get("muted")));
    put("dialogsTextFgServiceOver", ColorVal::rgb(p.get("brand")));
    put("dialogsDraftFgOver", ColorVal::rgb(p.get("danger_text")));
    put("dialogsVerifiedIconBgOver", ColorVal::rgb(brand));
    put("dialogsVerifiedIconFgOver", ColorVal::rgb(on_accent));
    put("dialogsUnreadBgOver", ColorVal::rgb(p.get("fill")));
    put(
        "dialogsUnreadBgMutedOver",
        ColorVal::rgb(p.get("muted_badge")),
    );
    put("dialogsUnreadFgOver", ColorVal::rgb(on_accent));
    put("dialogsVerifiedIconFg", ColorVal::rgb(on_accent));
    put("dialogsVerifiedIconFgActive", ColorVal::rgb(on_accent));
    put("dialogsOnlineBadgeFg", ColorVal::rgb(p.get("online")));
    put("dialogsOnlineBadgeFgActive", ColorVal::rgb(p.get("online")));
    put("dialogsSendingIconFg", ColorVal::rgb(p.get("tertiary")));
    put("dialogsSendingIconFgOver", ColorVal::rgb(p.get("tertiary")));
    put(
        "dialogsSendingIconFgActive",
        ColorVal::rgb(p.get("tertiary")),
    );
    put(
        "dialogsRippleBgActive",
        ColorVal::rgb(mix(if d { WHITE } else { BLACK }, sel, 0.06)),
    );
    put("dialogsRippleBg", ColorVal::rgb(p.get("ripple")));
    put("dialogsBgActive", ColorVal::rgb(sel));
    put("dialogsNameFgActive", ColorVal::rgb(p.get("header")));
    put(
        "dialogsTextFgActive",
        ColorVal::rgb(ensure_contrast(p.get("muted"), &[sel], 4.5)),
    );
    put(
        "dialogsTextFgServiceActive",
        ColorVal::rgb(ensure_contrast(p.get("brand"), &[sel], 4.5)),
    );
    put(
        "dialogsDateFgActive",
        ColorVal::rgb(ensure_contrast(p.get("muted"), &[sel], 3.0)),
    );
    put("dialogsUnreadBgActive", ColorVal::rgb(p.get("fill")));
    put("dialogsUnreadFgActive", ColorVal::rgb(on_accent));
    put("dialogsSentIconFgActive", ColorVal::rgb(p.get("brand")));
    put(
        "dialogsUnreadBgMutedActive",
        ColorVal::rgb(p.get("muted_badge")),
    );
    put("dialogsDraftFgActive", ColorVal::rgb(p.get("danger_text")));
    put("dialogsVerifiedIconBgActive", ColorVal::rgb(brand));
    put("activeButtonFg", ColorVal::rgb(on_accent));
    put("activeButtonFgOver", ColorVal::rgb(on_accent));
    put(
        "activeButtonSecondaryFg",
        ColorVal::rgb(mix(on_accent, p.get("fill"), 0.85)),
    );
    put(
        "activeButtonSecondaryFgOver",
        ColorVal::rgb(mix(on_accent, p.get("fill_over"), 0.85)),
    );
    put("windowFgActive", ColorVal::rgb(WHITE));
    put("dialogsUnreadFg", ColorVal::rgb(on_accent));
    put("sideBarBadgeFg", ColorVal::rgb(on_accent));
    put("historyToDownBg", ColorVal::rgb(p.get("raised")));
    put(
        "shadowFg",
        if !d {
            ColorVal::from_rgba_u8([0, 0, 0, 0x14])
        } else {
            ColorVal::from_rgba_u8([0, 0, 0, 0x40])
        },
    );
    put("rankAdminFg", ColorVal::rgb(p.get("brand")));
    put(
        "rankOwnerFg",
        ColorVal::rgb(if !d { brand_dark } else { brand }),
    );

    let peer_order = [
        "Red", "Green", "Yellow", "Blue", "Violet", "Pink", "Cyan", "Orange",
    ];
    for (idx, col) in peer_order.iter().enumerate() {
        let i = idx + 1;
        let c = ensure_contrast(
            rgb_to_f(parse_hex_rgb(spec.name_hex(col))),
            &[p.get("list"), p.get("bubble_in")],
            4.5,
        );
        put(&format!("historyPeer{i}NameFg"), ColorVal::rgb(c));
    }
    for (idx, col) in peer_order.iter().enumerate() {
        let i = idx + 1;
        let c = ensure_contrast(
            rgb_to_f(parse_hex_rgb(spec.name_hex(col))),
            &[p.get("list"), p.get("bubble_in")],
            4.5,
        );
        put(&format!("historyPeer{i}NameFgSelected"), ColorVal::rgb(c));
    }
    for (idx, col) in peer_order.iter().enumerate() {
        let i = idx + 1;
        let (top, _) = avatar_pair(col);
        put(&format!("historyPeer{i}UserpicBg"), ColorVal::rgb(top));
    }
    for (idx, col) in peer_order.iter().enumerate() {
        let i = idx + 1;
        let (_, bot) = avatar_pair(col);
        put(&format!("historyPeer{i}UserpicBg2"), ColorVal::rgb(bot));
    }
    for &(k, col) in &[
        ("settingsIconBg1", "Red"),
        ("settingsIconBg2", "Green"),
        ("settingsIconBg3", "Orange"),
        ("settingsIconBg4", "Cyan"),
        ("settingsIconBg5", "Blue"),
        ("settingsIconBg6", "Violet"),
        ("settingsIconBg8", "Yellow"),
    ] {
        // 图标是白色的，橙和黄要压深一点才看得清
        let tone = rgb_to_f(parse_hex_rgb(avatar_tone_hex(col)));
        put(k, ColorVal::rgb(fill_for_white(tone, 3.1)));
    }
    put("settingsIconBgArchive", ColorVal::rgb(p.get("muted_badge")));

    // 机器人的彩色按钮：字是写死的白色，底色用实心，和 Discord 的按钮一样
    let danger_fill = fill_for_white(p.get("danger"), 4.4);
    let online_fill = fill_for_white(p.get("online"), 3.9);
    for (kind, c) in [
        ("Primary", p.get("fill")),
        ("Danger", danger_fill),
        ("Success", online_fill),
    ] {
        put(&format!("botKb{kind}Bg"), ColorVal::rgb(c));
        put(&format!("botKbInline{kind}Bg"), ColorVal::rgb(c));
    }
    for k in [
        "trayCounterBg",
        "titleButtonCloseBgOver",
        "titleButtonCloseBgActiveOver",
    ] {
        put(k, ColorVal::rgb(danger_fill));
    }
    put("settingsIconFg", ColorVal::rgb(WHITE));
    put("historyPeerUserpicFg", ColorVal::rgb(WHITE));
    put(
        "historyPeerSavedMessagesBg",
        ColorVal::from_hex(spec.saved_avatar[0]),
    );
    put(
        "historyPeerSavedMessagesBg2",
        ColorVal::from_hex(spec.saved_avatar[1]),
    );
    put("historyScrollBarBg", ColorVal::rgba(p.get("muted"), 0x55));
    put(
        "historyScrollBarBgOver",
        ColorVal::rgba(p.get("muted"), 0x88),
    );
    put("historyScrollBg", ColorVal::rgba(p.get("muted"), 0x18));
    put("historyScrollBgOver", ColorVal::rgba(p.get("muted"), 0x28));
    put("msgFileOutBg", ColorVal::rgb(out_ctl));
    put("msgFileOutBgOver", ColorVal::rgb(mix(BLACK, out_ctl, 0.08)));
    put(
        "msgFileOutBgSelected",
        ColorVal::rgb(mix(BLACK, out_ctl, 0.08)),
    );
    put("msgFileThumbLinkOutFg", ColorVal::rgb(out_accent));
    put("msgFileThumbLinkOutFgSelected", ColorVal::rgb(out_accent));
    put("callArrowFg", ColorVal::rgb(p.get("online")));
    put("callArrowMissedFg", ColorVal::rgb(p.get("danger")));
    put("premiumButtonBg1", ColorVal::from_hex(spec.premium[1]));
    put("premiumButtonBg2", ColorVal::from_hex(spec.premium[2]));
    put("premiumButtonBg3", ColorVal::from_hex(spec.premium[3]));
    put("premiumButtonFg", ColorVal::rgb(WHITE));
    put("premiumIconBg1", ColorVal::from_hex(spec.premium[1]));
    put("premiumIconBg2", ColorVal::from_hex(spec.premium[2]));
    put("premiumIconBg3", ColorVal::from_hex(spec.premium[3]));
    put("stickerPanPremium1", ColorVal::from_hex(spec.premium[1]));
    put("stickerPanPremium2", ColorVal::from_hex(spec.premium[3]));
    put("currencyFg", ColorVal::rgb(p.get("brand")));
    put("photoEditorItemBaseHandleFg", ColorVal::rgb(brand));
    put("dialogsPollIconFg", ColorVal::rgb(p.get("brand")));
    put("dialogsPollIconFgActive", ColorVal::rgb(p.get("brand")));
    put("dialogsPollIconFgOver", ColorVal::rgb(p.get("brand")));
    put("historyFileInIconFg", ColorVal::rgb(on_accent));
    put("historyFileInIconFgSelected", ColorVal::rgb(on_accent));
    put("historyFileOutIconFg", ColorVal::rgb(out_ctl_on));
    put("historyFileOutIconFgSelected", ColorVal::rgb(out_ctl_on));
    put("historyFileInRadialFg", ColorVal::rgb(on_accent));
    put("historyFileOutRadialFg", ColorVal::rgb(out_ctl_on));
    put("msgOutReplyBarColor", ColorVal::rgb(out_accent));
    put("profileStatusFgOver", ColorVal::rgb(p.get("muted")));
    put("dialogsArchiveFg", ColorVal::rgb(p.get("normal")));
    put("dialogsArchiveFgOver", ColorVal::rgb(p.get("normal")));
    put("emojiPanCategories", ColorVal::rgb(p.get("menu")));
    put("emojiPanHeaderBg", ColorVal::rgba(p.get("menu"), 0xf2));
    let mono_in = ensure_contrast(p.get("brand"), &[p.get("bubble_in")], 4.5);
    put("msgInMonoFg", ColorVal::rgb(mono_in));
    put("msgInMonoFgSelected", ColorVal::rgb(mono_in));
    put("contactsStatusFgOnline", ColorVal::rgb(p.get("brand")));
    put("msgWaveformInActive", ColorVal::rgb(brand));
    put("msgWaveformInActiveSelected", ColorVal::rgb(brand_dark));
    put(
        "msgWaveformInInactive",
        ColorVal::rgb(mix(brand, p.get("bubble_in"), 0.35)),
    );
    put(
        "msgWaveformInInactiveSelected",
        ColorVal::rgb(mix(brand, p.get("bubble_in"), 0.45)),
    );
    put("msgFileInBg", ColorVal::rgb(brand));
    put("msgFileInBgOver", ColorVal::rgb(brand_dark));
    put("msgFileInBgSelected", ColorVal::rgb(brand_dark));
    put("msgSelectOverlay", ColorVal::rgba(brand, 0x30));
    put("msgStickerOverlay", ColorVal::rgba(brand, 0x30));
    put("overviewPhotoSelectOverlay", ColorVal::rgba(brand, 0x40));
    put("msgDateImgBgSelected", ColorVal::rgba(brand_dark, 0xb3));
    put("msgWaveformOutActive", ColorVal::rgb(out_ctl));
    put("msgWaveformOutActiveSelected", ColorVal::rgb(out_ctl));
    put(
        "msgWaveformOutInactive",
        ColorVal::rgb(mix(out_ctl, p.get("bubble_out"), 0.4)),
    );
    put(
        "msgWaveformOutInactiveSelected",
        ColorVal::rgb(mix(out_ctl, p.get("bubble_out"), 0.5)),
    );
    put("msgOutMonoFg", ColorVal::rgb(out_accent));
    put(
        "historySendingOutIconFg",
        ColorVal::from_hex(spec.out_text2),
    );
    put("msgOutServiceFgSelected", ColorVal::rgb(out_accent));
    put(
        "msgOutShadowSelected",
        ColorVal::from_rgba_u8([0, 0, 0, 0x20]),
    );
    put("historyCallArrowInFg", ColorVal::rgb(p.get("online")));
    put("dialogsSentIconFgOver", ColorVal::rgb(p.get("brand")));
    // 文件类型色块，上面是白色的扩展名（overviewFileExtFg）
    for (idx, t) in ["file", "location", "audio", "contact"].iter().enumerate() {
        let i = idx + 1;
        let tile = fill_for_white(rgb_to_f(parse_hex_rgb(spec.tone_hex(t))), 3.7);
        put(&format!("msgFile{i}Bg"), ColorVal::rgb(tile));
        for (sfx, k) in [("Over", 0.18), ("Selected", 0.18), ("Dark", 0.3)] {
            put(
                &format!("msgFile{i}Bg{sfx}"),
                ColorVal::rgb(mix(BLACK, tile, k)),
            );
        }
    }

    // second pass over small places
    let ter = p.get("tertiary");
    put("placeholderFg", ColorVal::rgb(ter));
    put("placeholderFgActive", ColorVal::rgb(p.get("faint")));
    put("emojiIconFg", ColorVal::rgb(ter));
    put("emojiPanHeaderFg", ColorVal::rgb(p.get("muted")));
    put("menuSubmenuArrowFg", ColorVal::rgb(ter));
    put("boxTitleCloseFg", ColorVal::rgb(p.get("muted")));
    put("boxTitleAdditionalFg", ColorVal::rgb(ter));
    put("msgInReplyBarSelColor", ColorVal::rgb(brand));
    put("msgInServiceFgSelected", ColorVal::rgb(p.get("brand")));
    put(
        "sliderBgInactive",
        ColorVal::from_hex(if !d { "#c5ccda" } else { "#353347" }),
    );
    put(
        "inputBorderFg",
        ColorVal::from_hex(if !d { "#c5ccda" } else { "#4a4860" }),
    );
    put("smallCloseIconFg", ColorVal::rgb(ter));
    put("smallCloseIconFgOver", ColorVal::rgb(p.get("muted")));
    put("activeLineFgError", ColorVal::rgb(p.get("danger")));
    // 当文字用的红和绿（退出登录、删除按钮，用户名可用 / 已占用）
    // 按钮文字还会画在深色的语音聊天面板上，取折中档
    for k in ["attentionButtonFg", "attentionButtonFgOver"] {
        put(k, ColorVal::rgb(p.get("danger_bold")));
    }
    put("boxTextFgError", ColorVal::rgb(p.get("danger_text")));
    for k in ["boxTextFgGood", "secretChatFg"] {
        put(k, ColorVal::rgb(p.get("online_text")));
    }

    for (k, v) in tdesk_dark_ui(spec, p) {
        ov.insert(k, v);
    }
    for (k, v) in tdesk_identity(spec, p) {
        ov.insert(k, v);
    }
    ov
}

fn format_rgb_alpha(rgb: [u8; 3], a: u8) -> String {
    if a == 255 {
        format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
    } else {
        format!("#{:02x}{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2], a)
    }
}

pub fn build_desktop(
    spec: &ThemeSpec,
    p: &Palette,
    wall4: &[String; 4],
    upstream_dir: &Path,
    out_dir: &Path,
    snapper: &mut Snapper,
) -> Result<(PathBuf, usize), String> {
    static SNAP_RE: OnceLock<Regex> = OnceLock::new();
    static KV_RE: OnceLock<Regex> = OnceLock::new();
    static KEY_PREFIX_RE: OnceLock<Regex> = OnceLock::new();
    let snap_re = SNAP_RE
        .get_or_init(|| Regex::new(r"^(\w+): #([0-9a-fA-F]{6})([0-9a-fA-F]{2})?;$").unwrap());
    let kv_re = KV_RE.get_or_init(|| Regex::new(r"^(\w+): ([#\w]+);").unwrap());
    let key_prefix_re = KEY_PREFIX_RE.get_or_init(|| Regex::new(r"^(\w+):").unwrap());

    let light_base = tdesk_base(upstream_dir, false)?;
    let light_keys: HashSet<String> = light_base.iter().map(|(k, _)| k.clone()).collect();
    let mut base = tdesk_base(upstream_dir, spec.dark)?;
    let stale: Vec<String> = base
        .iter()
        .filter(|(k, _)| !light_keys.contains(k))
        .map(|(k, _)| k.clone())
        .collect();
    if !stale.is_empty() {
        println!(
            "   desktop {}: dropping keys Telegram no longer has: {:?}",
            spec.title, stale
        );
        base.retain(|(k, _)| light_keys.contains(k));
    }

    let keys: HashSet<String> = base.iter().map(|(k, _)| k.clone()).collect();
    let ov = tdesk_overrides(spec, p);

    let mut lines: Vec<String> = vec![
        format!("// Discord {} ({}) for Telegram Desktop", spec.title, spec.zh),
        "// Colours from Discord client CSS: gradient stops, angle, overlay opacities, text tokens."
            .to_string(),
        String::new(),
    ];

    for (k, v) in &base {
        let val = if let Some(cv) = ov.get(k) {
            cv.to_tdesk_hex()
        } else if v.starts_with('#') {
            let (rgb, a) = parse_tdesk_hex(v);
            format_rgb_alpha(recolor(rgb, spec, k), a)
        } else {
            v.clone()
        };
        lines.push(format!("{k}: {val};"));
    }

    for (k, cv) in &ov {
        if !keys.contains(k) && light_keys.contains(k) {
            lines.push(format!("{k}: {};", cv.to_tdesk_hex()));
        }
    }

    if spec.dark {
        for (k, v) in &light_base {
            if keys.contains(k) || ov.contains_key(k) {
                continue;
            }
            // 引用别的颜色项的照抄，写全了才不受客户端以后改默认值的影响
            if !v.starts_with('#') {
                lines.push(format!("{k}: {v};"));
                continue;
            }
            let (rgb, a) = parse_tdesk_hex(v);
            if is_protected(k) {
                lines.push(format!("{k}: {};", v.to_lowercase()));
                continue;
            }
            let argb = darkify(
                ((a as u32) << 24)
                    | ((rgb[0] as u32) << 16)
                    | ((rgb[1] as u32) << 8)
                    | (rgb[2] as u32),
                spec,
                k,
            );
            let nr = [
                ((argb >> 16) & 0xff) as u8,
                ((argb >> 8) & 0xff) as u8,
                (argb & 0xff) as u8,
            ];
            lines.push(format!("{k}: {};", format_rgb_alpha(nr, a)));
        }
    }

    for line in &mut lines {
        if let Some(caps) = snap_re.captures(line) {
            let k = &caps[1];
            if !is_protected(k) {
                let rgb = parse_hex_rgb(&caps[2]);
                let snapped = snapper.snap(rgb);
                let alpha_str = caps.get(3).map_or("", |m| m.as_str());
                *line = format!(
                    "{k}: #{:02x}{:02x}{:02x}{alpha_str};",
                    snapped[0], snapped[1], snapped[2]
                );
            }
        }
    }

    let mut final_map: HashMap<String, String> = HashMap::new();
    for line in &lines {
        if let Some(caps) = kv_re.captures(line) {
            final_map.insert(caps[1].to_string(), caps[2].to_string());
        }
    }
    let fallback: HashMap<String, String> = light_base.into_iter().collect();

    let resolve = |start_k: &str| -> Option<Rgba> {
        let mut cur = start_k;
        for _ in 0..=30 {
            let v = final_map.get(cur).or_else(|| fallback.get(cur))?;
            if v.starts_with('#') {
                let (rgb, a) = parse_tdesk_hex(v);
                return Some([rgb[0], rgb[1], rgb[2], a]);
            }
            cur = v.as_str();
        }
        None
    };

    let mut all_names: HashSet<String> = final_map.keys().cloned().collect();
    all_names.extend(light_keys.iter().cloned());

    let repaired = fix_desktop(resolve, &all_names, Some(snapper));
    let mut rep_sorted: Vec<String> = repaired.keys().cloned().collect();
    rep_sorted.sort();
    println!(
        "   desktop {}: {} contrast repairs {:?}",
        spec.title,
        repaired.len(),
        rep_sorted
    );

    let mut idx: HashMap<String, usize> = HashMap::new();
    for (i, line) in lines.iter().enumerate() {
        if let Some(caps) = key_prefix_re.captures(line) {
            idx.insert(caps[1].to_string(), i);
        }
    }

    let chain_hits_repaired = |start_k: &str| -> bool {
        let mut cur = start_k;
        for _ in 0..=30 {
            let Some(v) = final_map.get(cur).or_else(|| fallback.get(cur)) else {
                return false;
            };
            if v.starts_with('#') {
                return false;
            }
            if repaired.contains_key(v) {
                return true;
            }
            cur = v.as_str();
        }
        false
    };

    let mut sorted_all: Vec<String> = all_names.into_iter().collect();
    sorted_all.sort();
    for k in sorted_all {
        if repaired.contains_key(&k) {
            continue;
        }
        if chain_hits_repaired(&k) {
            if let Some(old) = resolve(&k) {
                let val = format_rgb_alpha([old[0], old[1], old[2]], old[3]);
                if let Some(&pos) = idx.get(&k) {
                    lines[pos] = format!("{k}: {val};");
                } else {
                    lines.push(format!("{k}: {val};"));
                    idx.insert(k, lines.len() - 1);
                }
            }
        }
    }

    for (k, rgb) in &repaired {
        let val = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
        if let Some(&pos) = idx.get(k) {
            lines[pos] = format!("{k}: {val};");
        } else {
            lines.push(format!("{k}: {val};"));
        }
    }

    let colors_bytes = format!("{}\n", lines.join("\n")).into_bytes();
    let jpg_bytes = render_freeform_jpeg(wall4, 2560, 1600)?;

    let path = out_dir.join(format!("Discord {}.tdesktop-theme", spec.title));
    let file =
        fs::File::create(&path).map_err(|e| format!("failed to create {}: {e}", path.display()))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(DateTime::from_date_and_time(2024, 1, 1, 0, 0, 0).unwrap());

    zip.start_file("colors.tdesktop-theme", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(&colors_bytes).map_err(|e| e.to_string())?;

    zip.start_file("background.jpg", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(&jpg_bytes).map_err(|e| e.to_string())?;

    zip.finish().map_err(|e| e.to_string())?;

    let key_count = lines.iter().filter(|l| key_prefix_re.is_match(l)).count();
    Ok((path, key_count))
}
