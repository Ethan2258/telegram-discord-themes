/// Android `.attheme` 主题构建器（精确对应 `gen.py` Android 部分）。
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use indexmap::IndexMap;
use regex::Regex;

use crate::color::{
    contrast_f, lum_f, mix, parse_hex_rgb, py_round, rgb_to_f, RgbF, Rgba, BLACK, WHITE,
};
use crate::fixers::fix_android;
use crate::ramps::{is_protected, Snapper};
use crate::spec::{
    avatar_pair, avatar_tone_hex, dark_ui, darkify, ensure_contrast, fill_for_white,
    identity_colors, recolor, round_rgb_f, ColorVal, Palette, ThemeSpec,
};

fn java_color(val: &str, consts: &HashMap<String, i64>) -> Option<i64> {
    static INT_RE: OnceLock<Regex> = OnceLock::new();
    static ALPHA_RE: OnceLock<Regex> = OnceLock::new();
    let int_re = INT_RE.get_or_init(|| Regex::new(r"^-?\d+$").unwrap());
    let alpha_re = ALPHA_RE
        .get_or_init(|| Regex::new(r"^ColorUtils\.setAlphaComponent\((.+),\s*(\d+)\)$").unwrap());

    let val = val.trim();
    if val.len() > 2 && (val.starts_with("0x") || val.starts_with("0X")) {
        return i64::from_str_radix(&val[2..], 16).ok();
    }
    if let Some(&v) = consts.get(val) {
        return Some(v);
    }
    if int_re.is_match(val) {
        return val.parse::<i64>().ok();
    }
    if let Some(caps) = alpha_re.captures(val) {
        let c = java_color(&caps[1], consts)?;
        let a: i64 = caps[2].parse().ok()?;
        return Some((c & 0x00ff_ffff) | (a << 24));
    }
    None
}

pub fn android_keys(upstream_dir: &Path) -> Result<HashMap<String, String>, String> {
    static KEY_RE: OnceLock<Regex> = OnceLock::new();
    let key_re =
        KEY_RE.get_or_init(|| Regex::new(r#"colorKeysMap\.put\((key_\w+),\s*"(\w+)"\)"#).unwrap());

    let tc = fs::read_to_string(upstream_dir.join("ThemeColors.java"))
        .map_err(|e| format!("failed to read ThemeColors.java: {e}"))?;
    let mut map = HashMap::new();
    for caps in key_re.captures_iter(&tc) {
        map.insert(caps[1].to_string(), caps[2].to_string());
    }
    Ok(map)
}

type AndroidDefaults = (IndexMap<String, u32>, IndexMap<String, String>);

pub fn android_defaults(upstream_dir: &Path) -> Result<AndroidDefaults, String> {
    static CONST_RE: OnceLock<Regex> = OnceLock::new();
    static DEF_RE: OnceLock<Regex> = OnceLock::new();
    let const_re = CONST_RE
        .get_or_init(|| Regex::new(r"static final int (\w+)\s*=\s*0x([0-9A-Fa-f]{8})").unwrap());
    let def_re =
        DEF_RE.get_or_init(|| Regex::new(r"defaultColors\[(key_\w+)\]\s*=\s*([^;]+);").unwrap());

    let tc = fs::read_to_string(upstream_dir.join("ThemeColors.java"))
        .map_err(|e| format!("failed to read ThemeColors.java: {e}"))?;
    let names = android_keys(upstream_dir)?;

    let mut consts: HashMap<String, i64> = HashMap::new();
    for caps in const_re.captures_iter(&tc) {
        if let Ok(v) = i64::from_str_radix(&caps[2], 16) {
            consts.insert(caps[1].to_string(), v);
        }
    }
    consts.insert("Color.WHITE".into(), 0xffff_ffff);
    consts.insert("Color.BLACK".into(), 0xff00_0000);
    consts.insert("Color.TRANSPARENT".into(), 0);

    let mut base: IndexMap<String, u32> = IndexMap::new();
    let mut brand: IndexMap<String, String> = IndexMap::new();
    for caps in def_re.captures_iter(&tc) {
        let key = &caps[1];
        let val = &caps[2];
        let Some(v) = java_color(val, &consts) else {
            continue;
        };
        let Some(name) = names.get(key) else {
            continue;
        };
        base.insert(name.clone(), (v & 0xffff_ffff) as u32);
        let trimmed = val.trim();
        if trimmed == "TELEGRAM_COLOR" || trimmed == "TELEGRAM_COLOR_TEXT" {
            brand.insert(name.clone(), trimmed.to_string());
        }
    }
    base.shift_remove("wallpaperFileOffset");
    Ok((base, brand))
}

fn android_base(upstream_dir: &Path, dark: bool) -> Result<IndexMap<String, u32>, String> {
    let (base, _) = android_defaults(upstream_dir)?;
    if !dark {
        return Ok(base);
    }
    let known: HashSet<String> = android_keys(upstream_dir)?.into_values().collect();
    let night_text = fs::read_to_string(upstream_dir.join("night.attheme"))
        .map_err(|e| format!("failed to read night.attheme: {e}"))?;
    let mut night: IndexMap<String, u32> = IndexMap::new();
    for line in night_text.lines() {
        if let Some((k, v)) = line.trim().split_once('=') {
            if let Ok(iv) = v.parse::<i64>() {
                if known.contains(k) && k != "wallpaperFileOffset" {
                    night.insert(k.to_string(), (iv & 0xffff_ffff) as u32);
                }
            }
        }
    }
    Ok(night)
}

fn tone_on(c: RgbF, bg: RgbF, ratio: f64) -> RgbF {
    if contrast_f(c, bg) >= ratio {
        return c;
    }
    if lum_f(bg) < 0.2 {
        [
            py_round(c[0] * 0.55 + 255.0 * 0.45) as f64,
            py_round(c[1] * 0.55 + 255.0 * 0.45) as f64,
            py_round(c[2] * 0.55 + 255.0 * 0.45) as f64,
        ]
    } else {
        [
            py_round(c[0] * 0.78) as f64,
            py_round(c[1] * 0.78) as f64,
            py_round(c[2] * 0.78) as f64,
        ]
    }
}

fn android_details(
    spec: &ThemeSpec,
    p: &Palette,
    a: RgbF,
    on: RgbF,
    bo: RgbF,
) -> IndexMap<String, ColorVal> {
    let d = spec.dark;
    let ter = p.get("tertiary");
    let dg = p.get("danger");
    let gn = p.get("online");
    let brand_dark = spec.brand_dark();
    let text_on_accent = if contrast_f(a, p.get("list")) >= 4.5 {
        a
    } else {
        brand_dark
    };

    let mut ov: IndexMap<String, ColorVal> = IndexMap::new();
    let mut put = |k: &str, v: ColorVal| {
        ov.insert(k.to_string(), v);
    };

    for k in [
        "windowBackgroundWhiteHintText",
        "dialogTextHint",
        "dialogSearchHint",
        "actionBarDefaultSearchPlaceholder",
        "chat_messagePanelHint",
        "dialogTextGray4",
        "dialogEmptyText",
        "emptyListPlaceholder",
        "chat_emojiPanelBackspace",
        "chat_emojiPanelEmptyText",
        "chat_emojiPanelTrendingDescription",
        "chat_emojiPanelStickerSetName",
        "chat_emojiPanelStickerSetNameIcon",
        "chat_emojiBottomPanelIcon",
        "chat_emojiSearchIcon",
        "chat_messagePanelCancelInlineBot",
        "key_chat_messagePanelVoiceLock",
        "chat_recordTime",
        "chat_inArticleDetailsArrow",
        "chat_adminText",
        "chat_adminSelectedText",
        "chat_inSentClock",
        "chat_inSentClockSelected",
        "chat_inLocationIcon",
        "player_time",
        "chats_date_bold",
        "actionBarActionModeReactionText",
        "chats_messageArchived",
        "chats_nameMessageArchived",
        "chats_nameMessageArchived_threeLines",
        "radioBackground",
        "dialogRadioBackground",
        "checkboxSquareUnchecked",
        "dialogCheckboxSquareUnchecked",
    ] {
        put(k, ColorVal::rgb(ter));
    }

    put("player_actionBarTitle", ColorVal::rgb(p.get("normal")));
    put("player_actionBarSubtitle", ColorVal::rgb(p.get("muted")));
    put("player_actionBarItems", ColorVal::rgb(p.get("interactive")));

    for k in [
        "windowBackgroundWhiteBlueText",
        "windowBackgroundWhiteBlueText2",
        "windowBackgroundWhiteBlueText3",
        "windowBackgroundWhiteBlueText4",
        "windowBackgroundWhiteBlueText5",
        "windowBackgroundWhiteBlueText6",
        "windowBackgroundWhiteBlueText7",
    ] {
        put(k, ColorVal::rgb(text_on_accent));
    }

    put("chat_inFileNameText", ColorVal::rgb(p.get("link")));
    put("chat_inAudioTitleText", ColorVal::rgb(p.get("brand")));
    put("chat_inAudioPerfomerText", ColorVal::rgb(p.get("muted")));
    put(
        "chat_inAudioPerfomerSelectedText",
        ColorVal::rgb(p.get("muted")),
    );
    put("chat_inContactPhoneText", ColorVal::rgb(p.get("muted")));
    put(
        "chat_inContactPhoneSelectedText",
        ColorVal::rgb(p.get("muted")),
    );
    put("chat_inQuote", ColorVal::rgb(a));
    put("chat_botSwitchToInlineText", ColorVal::rgb(p.get("brand")));

    put("chat_msgIvButtonDangerIn", ColorVal::rgba(dg, 0x1f));
    put("chat_msgIvButtonDangerInPressed", ColorVal::rgba(dg, 0x33));
    put(
        "chat_msgIvButtonDangerInText",
        ColorVal::rgb(tone_on(dg, p.get("bubble_in"), 4.5)),
    );
    put("chat_msgIvButtonSuccessIn", ColorVal::rgba(gn, 0x1f));
    put("chat_msgIvButtonSuccessInPressed", ColorVal::rgba(gn, 0x33));
    put(
        "chat_msgIvButtonSuccessInText",
        ColorVal::rgb(tone_on(gn, p.get("bubble_in"), 4.5)),
    );
    put("chat_msgIvButtonDangerOut", ColorVal::rgba(dg, 0x26));
    put("chat_msgIvButtonDangerOutPressed", ColorVal::rgba(dg, 0x40));
    put(
        "chat_msgIvButtonDangerOutText",
        ColorVal::rgb(tone_on(dg, bo, 4.5)),
    );
    put("chat_msgIvButtonSuccessOut", ColorVal::rgba(gn, 0x26));
    put(
        "chat_msgIvButtonSuccessOutPressed",
        ColorVal::rgba(gn, 0x40),
    );
    put(
        "chat_msgIvButtonSuccessOutText",
        ColorVal::rgb(tone_on(gn, bo, 4.5)),
    );

    put(
        "chat_outPollCorrectAnswer",
        ColorVal::rgb(tone_on(gn, bo, 3.0)),
    );
    put(
        "chat_outPollWrongAnswer",
        ColorVal::rgb(tone_on(dg, bo, 3.0)),
    );

    for k in [
        "chat_stickerNameText",
        "chat_stickerReplyLine",
        "chat_stickerReplyMessageText",
        "chat_stickerReplyNameText",
        "chat_stickerViaBotNameText",
        "chat_previewDurationText",
        "chat_previewGameText",
        "chat_gifSaveHintText",
        "avatar_text",
        "passport_authorizeText",
        "returnToCallText",
    ] {
        put(k, ColorVal::rgb(WHITE));
    }

    put("chat_recordedVoicePlayPause", ColorVal::rgb(on));
    put("chat_recordedVoiceProgressInner", ColorVal::rgb(on));
    put("fastScrollText", ColorVal::rgb(on));
    put(
        "chat_reactionServiceButtonBackgroundSelected",
        ColorVal::rgb(a),
    );
    put("chat_reactionServiceButtonTextSelected", ColorVal::rgb(on));
    put("groupcreate_sectionShadow", ColorVal::rgb(BLACK));
    put(
        "chat_attachPhotoBackground",
        if !d {
            ColorVal::from_rgba_u8([0, 0, 0, 0x0c])
        } else {
            ColorVal::from_rgba_u8([255, 255, 255, 0x0c])
        },
    );
    put("actionBarBrowser", ColorVal::rgb(p.get("list")));

    if !d {
        put(
            "windowBackgroundUnchecked",
            ColorVal::rgb(fill_for_white(ter, 4.5)),
        );
        put(
            "returnToCallMutedBackground",
            ColorVal::rgb(fill_for_white(ter, 4.5)),
        );
    }

    ov
}

fn android_dark_ui(spec: &ThemeSpec) -> IndexMap<String, ColorVal> {
    let r = dark_ui(spec.dark);
    let rc = |k: &str| round_rgb_f(r[k]);
    let rca = |k: &str, a: u8| ColorVal::rgba(round_rgb_f(r[k]), a);
    let m = |a: RgbF, b: &str, t: f64| round_rgb_f(mix(a, r[b], t));

    let entries: Vec<(&str, ColorVal)> = vec![
        ("voipgroup_dialogBackground", ColorVal::rgb(rc("raised"))),
        ("voipgroup_listeningText", ColorVal::rgb(rc("accent"))),
        ("voipgroup_actionBarItems", ColorVal::rgb(rc("text"))),
        ("voipgroup_nameText", ColorVal::rgb(rc("text"))),
        ("voipgroup_actionBarItemsSelector", rca("accent", 0x1e)),
        (
            "voipgroup_listSelector",
            ColorVal::from_rgba_u8([255, 255, 255, 0x0e]),
        ),
        ("voipgroup_actionBar", ColorVal::rgb(m(BLACK, "bar", 0.25))),
        ("voipgroup_actionBarUnscrolled", ColorVal::rgb(rc("bar"))),
        ("voipgroup_listViewBackground", ColorVal::rgb(rc("bg"))),
        (
            "voipgroup_listViewBackgroundUnscrolled",
            ColorVal::rgb(rc("raised")),
        ),
        (
            "voipgroup_inviteMembersBackground",
            ColorVal::rgb(rc("raised")),
        ),
        ("voipgroup_scrollUp", ColorVal::rgb(rc("field"))),
        ("voipgroup_lastSeenText", ColorVal::rgb(rc("sub"))),
        ("voipgroup_lastSeenTextUnscrolled", ColorVal::rgb(rc("sub"))),
        ("voipgroup_mutedIcon", ColorVal::rgb(rc("icon"))),
        ("voipgroup_mutedIconUnscrolled", ColorVal::rgb(rc("icon"))),
        ("voipgroup_speakingText", ColorVal::rgb(rc("green"))),
        ("voipgroup_mutedByAdminIcon", ColorVal::rgb(rc("red"))),
        ("voipgroup_checkMenu", ColorVal::rgb(rc("accent"))),
        ("voipgroup_leaveCallMenu", ColorVal::rgb(rc("red"))),
        ("voipgroup_connectingProgress", ColorVal::rgb(rc("accent"))),
        ("voipgroup_searchText", ColorVal::rgb(rc("text"))),
        ("voipgroup_searchPlaceholder", ColorVal::rgb(rc("icon"))),
        ("voipgroup_searchBackground", ColorVal::rgb(rc("field"))),
        (
            "voipgroup_windowBackgroundWhiteInputField",
            ColorVal::rgb(rc("line")),
        ),
        (
            "voipgroup_windowBackgroundWhiteInputFieldActivated",
            ColorVal::rgb(rc("accent")),
        ),
        ("voipgroup_muteButton", ColorVal::rgb(rc("green_mid"))),
        ("voipgroup_muteButton2", ColorVal::rgb(rc("teal"))),
        ("voipgroup_muteButton3", ColorVal::rgb(rc("sky"))),
        ("voipgroup_unmuteButton", ColorVal::rgb(rc("accent_mid"))),
        ("voipgroup_unmuteButton2", ColorVal::rgb(rc("sky"))),
        ("voipgroup_disabledButton", ColorVal::rgb(rc("bg"))),
        ("voipgroup_disabledButtonActive", ColorVal::rgb(rc("field"))),
        (
            "voipgroup_disabledButtonActiveScrolled",
            rca("accent_mid", 0x82),
        ),
        (
            "voipgroup_rtmpButton",
            ColorVal::rgb(m(r["accent_mid"], "raised", 0.25)),
        ),
        (
            "voipgroup_soundButton",
            ColorVal::rgba(m(r["accent_mid"], "raised", 0.22), 0x7d),
        ),
        ("voipgroup_soundButtonActive", rca("accent_mid", 0x7d)),
        (
            "voipgroup_soundButtonActiveScrolled",
            rca("accent_mid", 0x82),
        ),
        (
            "voipgroup_soundButton2",
            ColorVal::rgba(m(r["green_mid"], "raised", 0.25), 0x7d),
        ),
        ("voipgroup_soundButtonActive2", rca("green_mid", 0x7d)),
        (
            "voipgroup_soundButtonActive2Scrolled",
            rca("green_mid", 0x82),
        ),
        ("voipgroup_leaveButton", rca("red_mid", 0x7d)),
        ("voipgroup_leaveButtonScrolled", rca("red_mid", 0x82)),
        ("voipgroup_mutedByAdminGradient", ColorVal::rgb(rc("sky"))),
        ("voipgroup_mutedByAdminGradient2", ColorVal::rgb(rc("rose"))),
        (
            "voipgroup_mutedByAdminGradient3",
            ColorVal::rgb(rc("violet")),
        ),
        ("voipgroup_mutedByAdminMuteButton", rca("accent", 0x7f)),
        (
            "voipgroup_mutedByAdminMuteButtonDisabled",
            rca("accent", 0x33),
        ),
        ("voipgroup_overlayBlue1", ColorVal::rgb(rc("sky"))),
        ("voipgroup_overlayBlue2", ColorVal::rgb(rc("accent_mid"))),
        ("voipgroup_overlayGreen1", ColorVal::rgb(rc("green_mid"))),
        ("voipgroup_overlayGreen2", ColorVal::rgb(rc("teal"))),
        (
            "voipgroup_overlayAlertGradientMuted",
            ColorVal::rgb(m(r["sky"], "bar", 0.45)),
        ),
        (
            "voipgroup_overlayAlertGradientMuted2",
            ColorVal::rgb(m(r["accent_mid"], "bar", 0.35)),
        ),
        (
            "voipgroup_overlayAlertGradientUnmuted",
            ColorVal::rgb(m(r["teal"], "bar", 0.5)),
        ),
        (
            "voipgroup_overlayAlertGradientUnmuted2",
            ColorVal::rgb(m(r["accent_mid"], "bar", 0.35)),
        ),
        (
            "voipgroup_overlayAlertMutedByAdmin",
            ColorVal::rgb(m(r["violet"], "bar", 0.55)),
        ),
        (
            "voipgroup_overlayAlertMutedByAdmin2",
            ColorVal::rgb(m(r["accent_mid"], "bar", 0.35)),
        ),
        (
            "voipgroup_topPanelBlue1",
            ColorVal::rgb(m(r["sky"], "accent_mid", 0.25)),
        ),
        ("voipgroup_topPanelBlue2", ColorVal::rgb(rc("accent_mid"))),
        ("voipgroup_topPanelGreen1", ColorVal::rgb(rc("green_mid"))),
        ("voipgroup_topPanelGreen2", ColorVal::rgb(rc("teal"))),
        ("voipgroup_topPanelGray", ColorVal::rgb(rc("icon"))),
    ];
    entries
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect()
}

fn android_identity(spec: &ThemeSpec, p: &Palette) -> IndexMap<String, ColorVal> {
    let id = identity_colors(spec.dark);
    let mut ov = IndexMap::new();
    for (k, v) in id {
        if k.starts_with("color_") || k.starts_with("stories_circle") {
            ov.insert(k.to_string(), ColorVal::rgb(v));
        }
    }
    ov.insert(
        "calls_callReceivedGreenIcon".into(),
        ColorVal::rgb(round_rgb_f(p.get("online"))),
    );
    ov.insert(
        "calls_callReceivedRedIcon".into(),
        ColorVal::rgb(round_rgb_f(p.get("danger"))),
    );
    ov.insert(
        "wallet_inputCurrency".into(),
        ColorVal::rgb(round_rgb_f(p.get("online"))),
    );
    ov
}

fn android_overrides(
    spec: &ThemeSpec,
    p: &Palette,
    wall4: &[String; 4],
) -> IndexMap<String, ColorVal> {
    let d = spec.dark;
    let brand = spec.brand();
    let brand_dark = spec.brand_dark();
    let a = brand;
    let on = rgb_to_f(parse_hex_rgb(spec.on_accent));
    let oa = rgb_to_f(parse_hex_rgb(spec.out_accent));
    let o2 = rgb_to_f(parse_hex_rgb(spec.out_text2));
    let ot = rgb_to_f(parse_hex_rgb(spec.out_text));
    let sel_overlay = ColorVal::from_rgba_u8(p.sel_overlay);
    let service = ColorVal::from_rgba_u8(p.service);

    let mut ov: IndexMap<String, ColorVal> = IndexMap::new();
    let mut put = |k: &str, v: ColorVal| {
        ov.insert(k.to_string(), v);
    };

    // window / lists
    put("windowBackgroundWhite", ColorVal::rgb(p.get("list")));
    put("windowBackgroundGray", ColorVal::rgb(p.get("sunken")));
    put(
        "windowBackgroundGrayShadow",
        ColorVal::rgb(mix(BLACK, p.get("sunken"), 0.2)),
    );
    put(
        "windowBackgroundWhiteBlackText",
        ColorVal::rgb(p.get("normal")),
    );
    put(
        "windowBackgroundWhiteHintText",
        ColorVal::rgb(p.get("muted")),
    );
    for k in [
        "windowBackgroundWhiteGrayText",
        "windowBackgroundWhiteGrayText2",
        "windowBackgroundWhiteGrayText3",
        "windowBackgroundWhiteGrayText4",
        "windowBackgroundWhiteGrayText5",
        "windowBackgroundWhiteGrayText6",
        "windowBackgroundWhiteGrayText7",
        "windowBackgroundWhiteGrayText8",
    ] {
        put(k, ColorVal::rgb(p.get("muted")));
    }
    put(
        "windowBackgroundWhiteGrayIcon",
        ColorVal::rgb(p.get("interactive")),
    );
    for k in [
        "windowBackgroundWhiteBlueText",
        "windowBackgroundWhiteBlueText2",
        "windowBackgroundWhiteBlueText3",
        "windowBackgroundWhiteBlueText4",
        "windowBackgroundWhiteBlueText5",
        "windowBackgroundWhiteBlueText6",
        "windowBackgroundWhiteBlueText7",
        "windowBackgroundWhiteBlueButton",
        "windowBackgroundWhiteBlueIcon",
    ] {
        put(k, ColorVal::rgb(brand));
    }
    put(
        "windowBackgroundWhiteBlueHeader",
        ColorVal::rgb(p.get("brand")),
    );
    put(
        "windowBackgroundWhiteLinkText",
        ColorVal::rgb(p.get("link")),
    );
    put(
        "windowBackgroundWhiteValueText",
        ColorVal::rgb(p.get("brand")),
    );
    put(
        "windowBackgroundWhiteInputField",
        ColorVal::rgb(p.get("divider")),
    );
    put(
        "windowBackgroundWhiteInputFieldActivated",
        ColorVal::rgb(brand),
    );
    put("windowBackgroundChecked", ColorVal::rgb(brand));
    put("windowBackgroundCheckText", ColorVal::rgb(WHITE));
    put("divider", ColorVal::rgb(p.get("divider")));
    put("listSelectorSDK21", sel_overlay);
    put(
        "switchTrack",
        ColorVal::rgb(mix(p.get("muted"), p.get("list"), 0.6)),
    );
    put("switchTrackChecked", ColorVal::rgb(brand));
    put("checkboxSquareBackground", ColorVal::rgb(brand));
    put("checkbox", ColorVal::rgb(brand));
    put("checkboxCheck", ColorVal::rgb(WHITE));
    put("radioBackgroundChecked", ColorVal::rgb(brand));
    put("featuredStickers_addButton", ColorVal::rgb(brand));
    put(
        "featuredStickers_addButtonPressed",
        ColorVal::rgb(brand_dark),
    );
    put("featuredStickers_buttonText", ColorVal::rgb(WHITE));

    // action bar
    put("actionBarDefault", ColorVal::rgb(p.get("list")));
    put("actionBarDefaultTitle", ColorVal::rgb(p.get("header")));
    put("actionBarDefaultIcon", ColorVal::rgb(p.get("interactive")));
    put("actionBarDefaultSubtitle", ColorVal::rgb(p.get("muted")));
    put("actionBarDefaultSelector", sel_overlay);
    put("actionBarDefaultSearch", ColorVal::rgb(p.get("normal")));
    put(
        "actionBarDefaultSearchPlaceholder",
        ColorVal::rgb(p.get("muted")),
    );
    put("actionBarWhiteSelector", sel_overlay);
    put(
        "actionBarDefaultSubmenuBackground",
        ColorVal::rgb(p.get("menu")),
    );
    put(
        "actionBarDefaultSubmenuItem",
        ColorVal::rgb(p.get("normal")),
    );
    put(
        "actionBarDefaultSubmenuItemIcon",
        ColorVal::rgb(p.get("interactive")),
    );
    put("actionBarActionModeDefault", ColorVal::rgb(p.get("list")));
    put(
        "actionBarActionModeDefaultIcon",
        ColorVal::rgb(p.get("interactive")),
    );
    put(
        "actionBarActionModeDefaultTop",
        ColorVal::rgb(p.get("list")),
    );
    put("actionBarTabActiveText", ColorVal::rgb(p.get("brand")));
    put("actionBarTabUnactiveText", ColorVal::rgb(p.get("muted")));
    put("actionBarTabLine", ColorVal::rgb(brand));
    put("actionBarTabSelector", sel_overlay);
    put(
        "avatar_backgroundActionBarBlue",
        ColorVal::rgb(p.get("list")),
    );
    put(
        "avatar_actionBarIconBlue",
        ColorVal::rgb(p.get("interactive")),
    );
    put("avatar_actionBarSelectorBlue", sel_overlay);
    put(
        "avatar_subtitleInProfileBlue",
        ColorVal::rgb(p.get("muted")),
    );
    put("profile_title", ColorVal::rgb(p.get("header")));
    put("profile_actionBackground", ColorVal::rgb(brand));
    put("profile_actionIcon", ColorVal::rgb(WHITE));
    put("profile_actionPressedBackground", ColorVal::rgb(brand_dark));
    put("profile_status", ColorVal::rgb(p.get("online")));

    // chat list
    put("chats_name", ColorVal::rgb(p.get("header")));
    put("chats_message", ColorVal::rgb(p.get("muted")));
    put("chats_message_threeLines", ColorVal::rgb(p.get("muted")));
    put("chats_nameMessage", ColorVal::rgb(p.get("normal")));
    put(
        "chats_nameMessage_threeLines",
        ColorVal::rgb(p.get("normal")),
    );
    put("chats_actionMessage", ColorVal::rgb(p.get("brand")));
    put("chats_attachMessage", ColorVal::rgb(p.get("brand")));
    put("chats_date", ColorVal::rgb(p.get("tertiary")));
    put("chats_draft", ColorVal::rgb(p.get("danger")));
    put("chats_unreadCounter", ColorVal::rgb(brand));
    put(
        "chats_unreadCounterMuted",
        ColorVal::rgb(p.get("muted_badge")),
    );
    put("chats_onlineCircle", ColorVal::rgb(p.get("online")));
    put("chats_sentCheck", ColorVal::rgb(p.get("brand")));
    put("chats_sentReadCheck", ColorVal::rgb(p.get("brand")));
    put("chats_sentClock", ColorVal::rgb(p.get("muted")));
    put("chats_muteIcon", ColorVal::rgb(p.get("muted")));
    put("chats_pinnedIcon", ColorVal::rgb(p.get("muted")));
    put(
        "chats_pinnedOverlay",
        if !d {
            ColorVal::from_rgba_u8([0, 0, 0, 0x08])
        } else {
            ColorVal::from_rgba_u8([255, 255, 255, 0x08])
        },
    );
    put("chats_tabletSelectedOverlay", sel_overlay);
    put("chats_secretName", ColorVal::rgb(p.get("online")));
    put("chats_secretIcon", ColorVal::rgb(p.get("online")));
    put("chats_actionBackground", ColorVal::rgb(brand));
    put("chats_actionPressedBackground", ColorVal::rgb(brand_dark));
    put("chats_menuBackground", ColorVal::rgb(p.get("list")));
    put("chats_menuTopBackground", ColorVal::rgb(p.get("sunken")));
    put("chats_menuTopBackgroundCats", ColorVal::rgb(brand));
    put("chats_menuName", ColorVal::rgb(p.get("header")));
    put("chats_menuPhone", ColorVal::rgb(p.get("muted")));
    put("chats_menuPhoneCats", ColorVal::rgb(p.get("muted")));
    put("chats_menuItemText", ColorVal::rgb(p.get("normal")));
    put("chats_menuItemIcon", ColorVal::rgb(p.get("interactive")));
    put("chats_menuTopShadow", ColorVal::rgb(p.get("divider")));
    put("chats_menuTopShadowCats", ColorVal::rgb(p.get("divider")));
    put("chats_tabUnreadActiveBackground", ColorVal::rgb(brand));
    put(
        "chats_tabUnreadUnactiveBackground",
        ColorVal::rgb(p.get("muted_badge")),
    );
    put(
        "chats_archiveBackground",
        ColorVal::rgb(mix(p.get("muted"), p.get("list"), 0.7)),
    );
    put(
        "chats_archivePinBackground",
        ColorVal::rgb(p.get("muted_badge")),
    );
    put("chats_archiveIcon", ColorVal::rgb(WHITE));
    put("chats_archiveText", ColorVal::rgb(WHITE));
    put("chats_mentionIcon", ColorVal::rgb(WHITE));

    // chat
    put("chat_wallpaper", ColorVal::from_hex(&wall4[0]));
    put("chat_wallpaper_gradient_to", ColorVal::from_hex(&wall4[1]));
    put(
        "key_chat_wallpaper_gradient_to2",
        ColorVal::from_hex(&wall4[2]),
    );
    put(
        "key_chat_wallpaper_gradient_to3",
        ColorVal::from_hex(&wall4[3]),
    );
    put(
        "chat_outBubbleGradientSelectedOverlay",
        ColorVal::from_rgba_u8([0, 0, 0, 0x14]),
    );
    put("chat_inBubble", ColorVal::rgb(p.get("bubble_in")));
    put(
        "chat_inBubbleSelected",
        ColorVal::rgb(p.get("bubble_in_sel")),
    );
    put("chat_messageTextIn", ColorVal::rgb(p.get("normal")));
    put("chat_messageLinkIn", ColorVal::rgb(p.get("link")));
    put("chat_inTimeText", ColorVal::rgb(p.get("tertiary")));
    put("chat_inTimeSelectedText", ColorVal::rgb(p.get("tertiary")));
    put("chat_inSentClock", ColorVal::rgb(p.get("muted")));
    put("chat_inReplyLine", ColorVal::rgb(brand));
    put("chat_inReplyNameText", ColorVal::rgb(p.get("brand")));
    put("chat_inReplyMessageText", ColorVal::rgb(p.get("normal")));
    put("chat_inForwardedNameText", ColorVal::rgb(p.get("brand")));
    put("chat_inViaBotNameText", ColorVal::rgb(p.get("brand")));
    put("chat_messagePanelBackground", ColorVal::rgb(p.get("panel")));
    put("chat_messagePanelText", ColorVal::rgb(p.get("normal")));
    put("chat_messagePanelHint", ColorVal::rgb(p.get("muted")));
    put(
        "chat_messagePanelIcons",
        ColorVal::rgb(p.get("interactive")),
    );
    put("chat_messagePanelCursor", ColorVal::rgb(brand));
    put("chat_recordedVoiceBackground", ColorVal::rgb(brand));
    put("chat_emojiPanelBackground", ColorVal::rgb(p.get("panel")));
    put("chat_emojiPanelIcon", ColorVal::rgb(p.get("interactive")));
    put("chat_emojiPanelIconSelected", ColorVal::rgb(brand));
    put("chat_emojiPanelNewTrending", ColorVal::rgb(brand));
    put("chat_goDownButton", ColorVal::rgb(p.get("panel")));
    put("chat_goDownButtonCounterBackground", ColorVal::rgb(brand));
    put("chat_serviceBackground", service);
    put("chat_serviceText", ColorVal::rgb(WHITE));
    put("chat_serviceLink", ColorVal::rgb(WHITE));
    put("chat_serviceIcon", ColorVal::rgb(WHITE));
    put(
        "chat_unreadMessagesStartBackground",
        ColorVal::rgba(p.get("raised"), 0xcc),
    );
    put(
        "chat_unreadMessagesStartText",
        ColorVal::rgb(p.get("brand")),
    );
    put(
        "chat_unreadMessagesStartArrowIcon",
        ColorVal::rgb(p.get("brand")),
    );
    put("chat_topPanelBackground", ColorVal::rgb(p.get("panel")));
    put("chat_topPanelLine", ColorVal::rgb(brand));
    put("chat_topPanelTitle", ColorVal::rgb(p.get("brand")));
    put("chat_topPanelMessage", ColorVal::rgb(p.get("muted")));
    put("chat_inLoader", ColorVal::rgb(brand));
    put(
        "chat_inFileBackground",
        ColorVal::rgb(mix(brand, p.get("bubble_in"), 0.15)),
    );
    put("chat_inAudioSeekbarFill", ColorVal::rgb(brand));
    put("chat_inVoiceSeekbarFill", ColorVal::rgb(brand));
    put("chat_inMenu", ColorVal::rgb(p.get("muted")));
    put("chat_inPreviewLine", ColorVal::rgb(brand));
    put("chat_inSiteNameText", ColorVal::rgb(p.get("brand")));
    put("chat_inContactNameText", ColorVal::rgb(p.get("brand")));
    let bubble_shadow = if !d {
        ColorVal::from_rgba_u8([0, 0, 0, 0x14])
    } else {
        ColorVal::from_rgba_u8([0, 0, 0, 0x33])
    };
    put("chat_inBubbleShadow", bubble_shadow);
    put("chat_outBubbleShadow", bubble_shadow);
    put("chat_inBubbleSelectedOverlay", ColorVal::rgba(brand, 0x1a));
    put("chat_outBubbleSelectedOverlay", ColorVal::rgba(brand, 0x1a));
    put("chat_selectedBackground", ColorVal::rgba(brand, 0x24));
    put("chat_attachActiveTab", ColorVal::rgb(brand));
    put("chat_attachUnactiveTab", ColorVal::rgb(p.get("muted")));
    put("dialogBackground", ColorVal::rgb(p.get("menu")));
    put("dialogBackgroundGray", ColorVal::rgb(p.get("sunken")));
    put("dialogTextBlack", ColorVal::rgb(p.get("normal")));
    put("dialogTextGray", ColorVal::rgb(p.get("muted")));
    put("dialogTextGray2", ColorVal::rgb(p.get("muted")));
    put("dialogTextGray3", ColorVal::rgb(p.get("muted")));
    put("dialogTextBlue", ColorVal::rgb(p.get("brand")));
    put("dialogTextBlue2", ColorVal::rgb(p.get("brand")));
    put("dialogTextLink", ColorVal::rgb(p.get("link")));
    put("dialogButton", ColorVal::rgb(p.get("brand")));
    put("dialogIcon", ColorVal::rgb(p.get("interactive")));
    put("dialogRadioBackgroundChecked", ColorVal::rgb(brand));
    put("dialogCheckboxSquareBackground", ColorVal::rgb(brand));
    put("dialogLineProgress", ColorVal::rgb(brand));
    put("dialogTextHint", ColorVal::rgb(p.get("muted")));
    put("dialogInputField", ColorVal::rgb(p.get("divider")));
    put("dialogInputFieldActivated", ColorVal::rgb(brand));
    put("dialogFloatingButton", ColorVal::rgb(brand));
    put("dialogFloatingIcon", ColorVal::rgb(WHITE));
    put("dialogSearchBackground", ColorVal::rgb(p.get("search")));
    put("dialogSearchText", ColorVal::rgb(p.get("normal")));
    put("chat_emojiSearchBackground", ColorVal::rgb(p.get("search")));
    put("groupcreate_cursor", ColorVal::rgb(brand));
    put("dialogSearchHint", ColorVal::rgb(p.get("muted")));
    put("dialogSearchIcon", ColorVal::rgb(p.get("muted")));
    put("dialogScrollGlow", ColorVal::rgb(p.get("list")));
    put("dialogTopBackground", ColorVal::rgb(brand));
    put("key_graySectionText", ColorVal::rgb(p.get("muted")));
    put("graySection", ColorVal::rgb(p.get("sunken")));
    put(
        "windowBackgroundWhiteGreenText",
        ColorVal::rgb(p.get("online")),
    );
    put("fastScrollActive", ColorVal::rgb(brand));
    put("progressCircle", ColorVal::rgb(brand));
    put("login_progressInner", ColorVal::rgb(p.get("divider")));
    put("login_progressOuter", ColorVal::rgb(brand));
    put("changephoneinfo_image2", ColorVal::rgb(brand));
    put(
        "contextProgressInner1",
        ColorVal::rgb(mix(brand, p.get("list"), 0.3)),
    );
    put("contextProgressOuter1", ColorVal::rgb(brand));
    put("player_progress", ColorVal::rgb(brand));
    put("player_button", ColorVal::rgb(p.get("interactive")));
    put("player_buttonActive", ColorVal::rgb(brand));
    put("inappPlayerPlayPause", ColorVal::rgb(brand));
    put("inappPlayerBackground", ColorVal::rgb(p.get("panel")));
    put("inappPlayerTitle", ColorVal::rgb(p.get("normal")));
    put("inappPlayerPerformer", ColorVal::rgb(p.get("muted")));
    put("inappPlayerClose", ColorVal::rgb(p.get("interactive")));
    put("returnToCallBackground", ColorVal::rgb(brand));
    put(
        "undo_background",
        ColorVal::from_hex(if !d { "#2a2e37" } else { "#353347" }),
    );
    put(
        "undo_cancelColor",
        ColorVal::from_hex(if !d { "#c3c8ea" } else { "#aab3ff" }),
    );
    put("undo_infoColor", ColorVal::rgb(WHITE));
    put("location_sendLocationBackground", ColorVal::rgb(brand));
    put(
        "location_sendLiveLocationBackground",
        ColorVal::rgb(p.get("danger")),
    );
    put(
        "sharedMedia_linkPlaceholder",
        ColorVal::rgb(p.get("sunken")),
    );
    put(
        "sharedMedia_linkPlaceholderText",
        ColorVal::rgb(p.get("muted")),
    );
    put("stickers_menu", ColorVal::rgb(p.get("muted")));
    put("stickers_menuSelector", sel_overlay);
    put("chat_searchPanelIcons", ColorVal::rgb(p.get("interactive")));
    put("chat_searchPanelText", ColorVal::rgb(p.get("normal")));
    put("chat_fieldOverlayText", ColorVal::rgb(p.get("brand")));
    put("chat_stickersHintPanel", ColorVal::rgb(p.get("panel")));
    put("chat_inlineResultIcon", ColorVal::rgb(brand));
    put("chat_replyPanelIcons", ColorVal::rgb(brand));
    put("chat_replyPanelLine", ColorVal::rgb(p.get("divider")));
    put("chat_replyPanelName", ColorVal::rgb(p.get("brand")));
    put("chat_replyPanelClose", ColorVal::rgb(p.get("muted")));
    put("chat_addContact", ColorVal::rgb(p.get("brand")));
    put(
        "avatar_backgroundArchived",
        ColorVal::rgb(p.get("muted_badge")),
    );
    put(
        "avatar_backgroundArchivedHidden",
        ColorVal::rgb(p.get("muted_badge")),
    );

    // glass UI & outgoing bubble contents
    put("telegram_color", ColorVal::rgb(a));
    put("telegram_color_text", ColorVal::from_hex(spec.title_color));
    put("telegram_color_dialogsLogo", ColorVal::rgb(a));
    put("glass_tabSelected", ColorVal::rgb(a));
    put("glass_tabSelectedText", ColorVal::rgb(p.get("brand")));
    put("glass_tabUnselected", ColorVal::rgb(p.get("interactive")));
    put("glass_defaultIcon", ColorVal::rgb(p.get("interactive")));
    put("glass_defaultText", ColorVal::rgb(p.get("normal")));
    let glass_bg = if !d { p.get("raised") } else { p.get("panel") };
    put("glass_targetMainTabs", ColorVal::rgb(glass_bg));
    put("glass_targetMainTopPanel", ColorVal::rgb(glass_bg));
    put("chats_actionIcon", ColorVal::rgb(on));
    put("chat_messagePanelVoiceBackground", ColorVal::rgb(a));
    put("chat_messagePanelSend", ColorVal::rgb(a));
    put(
        "chats_unreadCounterText",
        ColorVal::rgb(if d { on } else { WHITE }),
    );
    put(
        "avatar_backgroundSaved",
        ColorVal::from_hex(spec.saved_avatar[0]),
    );
    put(
        "avatar_background2Saved",
        ColorVal::from_hex(spec.saved_avatar[1]),
    );

    for k in [
        "chat_outFileNameText",
        "chat_outAudioTitleText",
        "chat_outContactNameText",
        "chat_outReplyLine",
        "chat_outReplyLine2",
        "chat_outQuote",
        "chat_outReplyNameText",
        "chat_outForwardedNameText",
        "chat_outViaBotNameText",
        "chat_outSiteNameText",
        "chat_outPreviewLine",
        "chat_outInstant",
        "chat_outInstantSelected",
        "chat_outPreviewInstantText",
        "chat_outSentCheck",
        "chat_outSentCheckRead",
        "chat_outSentCheckSelected",
        "chat_outSentCheckReadSelected",
        "chat_outLocationIcon",
        "chat_messageLinkOut",
        "chat_outPsaNameText",
    ] {
        put(k, ColorVal::rgb(oa));
    }
    for k in [
        "chat_outFileInfoText",
        "chat_outFileInfoSelectedText",
        "chat_outAudioDurationText",
        "chat_outAudioDurationSelectedText",
        "chat_outReplyMediaMessageText",
        "chat_outReplyMediaMessageSelectedText",
        "chat_outTimeText",
        "chat_outTimeSelectedText",
        "chat_outAdminText",
        "chat_outAdminSelectedText",
        "chat_outSentClock",
        "chat_outSentClockSelected",
    ] {
        put(k, ColorVal::rgb(o2));
    }

    let mut nm: HashMap<&'static str, RgbF> = HashMap::new();
    for &(k, v) in &spec.names {
        nm.insert(
            k,
            ensure_contrast(
                rgb_to_f(parse_hex_rgb(v)),
                &[p.get("list"), p.get("bubble_in")],
                4.5,
            ),
        );
    }
    let og: [RgbF; 4] = [
        rgb_to_f(parse_hex_rgb(spec.out_grad[0])),
        rgb_to_f(parse_hex_rgb(spec.out_grad[1])),
        rgb_to_f(parse_hex_rgb(spec.out_grad[2])),
        rgb_to_f(parse_hex_rgb(spec.out_grad[3])),
    ];
    for col in ["Red", "Orange", "Violet", "Green", "Cyan", "Blue", "Pink"] {
        let (top, bot) = avatar_pair(col);
        put(
            &format!("avatar_nameInMessage{col}"),
            ColorVal::rgb(nm[col]),
        );
        put(&format!("avatar_background{col}"), ColorVal::rgb(top));
        put(&format!("avatar_background2{col}"), ColorVal::rgb(bot));
    }
    let pg: [RgbF; 5] = [
        rgb_to_f(parse_hex_rgb(spec.premium[0])),
        rgb_to_f(parse_hex_rgb(spec.premium[1])),
        rgb_to_f(parse_hex_rgb(spec.premium[2])),
        rgb_to_f(parse_hex_rgb(spec.premium[3])),
        rgb_to_f(parse_hex_rgb(spec.premium[4])),
    ];
    for (i, &c) in pg.iter().enumerate() {
        put(&format!("premiumGradient{i}"), ColorVal::rgb(c));
    }
    for (i, &c) in pg.iter().enumerate().skip(1) {
        put(&format!("premiumGradientBackground{i}"), ColorVal::rgb(c));
    }
    put("premiumGradientBottomSheet1", ColorVal::rgb(pg[1]));
    put("premiumGradientBottomSheet2", ColorVal::rgb(pg[2]));
    put("premiumGradientBottomSheet3", ColorVal::rgb(pg[4]));
    put("premiumCoinGradient1", ColorVal::rgb(pg[1]));
    put("premiumCoinGradient2", ColorVal::rgb(pg[4]));

    put("profile_verifiedBackground", ColorVal::rgb(a));
    put("profile_verifiedCheck", ColorVal::rgb(on));
    put("profile_tabSelectedText", ColorVal::rgb(p.get("brand")));
    put("profile_tabSelectedLine", ColorVal::rgb(a));
    put("profile_tabText", ColorVal::rgb(p.get("muted")));
    put("chats_menuItemCheck", ColorVal::rgb(a));
    put("checkboxSquareCheck", ColorVal::rgb(on));
    put("dialogCheckboxSquareCheck", ColorVal::rgb(on));
    put("dialogRoundCheckBox", ColorVal::rgb(a));
    put("chat_inLoaderSelected", ColorVal::rgb(brand_dark));
    put("chat_inMediaIconSelected", ColorVal::rgb(on));
    put("dialogRoundCheckBoxCheck", ColorVal::rgb(on));
    put("featuredStickers_addButton2", ColorVal::rgb(a));
    put("featuredStickers_buttonProgress", ColorVal::rgb(on));
    put("featuredStickers_unread", ColorVal::rgb(a));
    put(
        "featuredStickers_removeButtonText",
        ColorVal::rgb(p.get("brand")),
    );
    put("location_actionBackground", ColorVal::rgb(p.get("raised")));
    put(
        "location_actionPressedBackground",
        ColorVal::rgb(p.get("hover")),
    );
    put("location_actionIcon", ColorVal::rgb(p.get("interactive")));
    put("location_actionActiveIcon", ColorVal::rgb(a));
    put("location_sendLocationIcon", ColorVal::rgb(WHITE));
    put("location_sendLocationText", ColorVal::rgb(p.get("brand")));
    put("chat_compact_background", ColorVal::rgb(p.get("list")));

    for k in [
        "chat_inViews",
        "chat_inViewsSelected",
        "chat_inReplyMediaMessageText",
        "chat_inReplyMediaMessageSelectedText",
        "chat_inAudioDurationText",
        "chat_inAudioDurationSelectedText",
        "chat_inVenueInfoText",
        "chat_inVenueInfoSelectedText",
        "chat_inFileInfoText",
        "chat_inFileInfoSelectedText",
    ] {
        put(k, ColorVal::rgb(p.get("tertiary")));
    }

    put("chat_inReactionButtonBackground", ColorVal::rgb(a));
    put("chat_inReactionButtonText", ColorVal::rgb(p.get("brand")));
    put("chat_inReactionButtonTextSelected", ColorVal::rgb(on));
    put("chat_botButtonText", ColorVal::rgb(WHITE));
    put("chat_status", ColorVal::rgb(p.get("brand")));
    put("text_RedRegular", ColorVal::rgb(p.get("danger")));
    put("text_RedBold", ColorVal::rgb(p.get("danger")));
    put("fill_RedNormal", ColorVal::rgb(p.get("danger")));
    put(
        "fill_RedDark",
        ColorVal::rgb(mix(BLACK, p.get("danger"), 0.15)),
    );
    put("code_keyword", ColorVal::rgb(nm["Violet"]));
    put("code_constant", ColorVal::rgb(nm["Pink"]));
    put("code_string", ColorVal::rgb(nm["Green"]));
    put("code_number", ColorVal::rgb(nm["Orange"]));
    put("code_function", ColorVal::rgb(nm["Cyan"]));
    put("code_operator", ColorVal::rgb(p.get("muted")));
    put("code_comment", ColorVal::rgba(p.get("normal"), 0x8c));
    put(
        "chat_inDivider",
        ColorVal::rgb(mix(if d { WHITE } else { BLACK }, p.get("bubble_in"), 0.1)),
    );
    put("chat_inBubbleLocationPlaceholder", ColorVal::rgba(a, 0x1e));
    put("chat_editMediaButton", ColorVal::rgb(a));
    put(
        "chat_recordedVoiceDarkerBackground",
        ColorVal::rgb(mix(a, p.get("bubble_out"), 0.5)),
    );
    put("chat_inTextSelectionHighlight", ColorVal::rgba(a, 0x40));
    put("chat_textSelectBackground", ColorVal::rgba(a, 0x40));
    put("chat_TextSelectionCursor", ColorVal::rgb(a));
    put("chat_inContactBackground", ColorVal::rgb(a));
    put(
        "switchTrackBlue",
        ColorVal::rgb(mix(p.get("muted"), p.get("list"), 0.6)),
    );
    put("switchTrackBlueChecked", ColorVal::rgb(a));
    put("switchTrackBlueThumb", ColorVal::rgb(WHITE));
    put("switchTrackBlueThumbChecked", ColorVal::rgb(WHITE));
    put(
        "chat_inCodeBackground",
        ColorVal::rgb(if d {
            WHITE
        } else {
            mix(a, p.get("muted"), 0.5)
        }),
    );
    put("chat_compact_reactionBackgroundSelected", ColorVal::rgb(a));
    put("chat_compact_reactionTextSelected", ColorVal::rgb(on));
    put(
        "sharedMedia_photoPlaceholder",
        ColorVal::rgb(if d { p.get("raised") } else { p.get("sunken") }),
    );
    put("dialogGiftsBackground", ColorVal::rgb(p.get("sunken")));
    put(
        "chat_inTableBackground",
        ColorVal::rgb(mix(a, p.get("bubble_in"), 0.08)),
    );
    put(
        "chat_inTableBorder",
        ColorVal::rgb(mix(a, p.get("bubble_in"), 0.2)),
    );
    put(
        "chat_inArticleCodeBackground",
        ColorVal::rgb(mix(a, p.get("bubble_in"), 0.1)),
    );
    put(
        "chat_mediaTimeBackground",
        ColorVal::from_rgba_u8([0, 0, 0, 0x66]),
    );
    put("chat_mediaInfoText", ColorVal::rgb(WHITE));
    put("chat_mediaTimeText", ColorVal::rgb(WHITE));
    put(
        "chat_mediaLoaderPhoto",
        ColorVal::from_rgba_u8([0, 0, 0, 0x66]),
    );
    put(
        "chat_mediaLoaderPhotoSelected",
        ColorVal::from_rgba_u8([0, 0, 0, 0x80]),
    );
    put("chat_mediaLoaderPhotoIcon", ColorVal::rgb(WHITE));
    put("chat_mediaLoaderPhotoIconSelected", ColorVal::rgb(WHITE));
    put("chat_mediaProgress", ColorVal::rgb(WHITE));
    put("chat_mediaSentCheck", ColorVal::rgb(WHITE));
    put("chat_mediaViews", ColorVal::rgb(WHITE));
    put("chats_verifiedBackground", ColorVal::rgb(a));
    put("chats_verifiedCheck", ColorVal::rgb(on));
    put(
        "avatar_backgroundInProfileBlue",
        ColorVal::from_hex(avatar_tone_hex("Blue")),
    );
    put("chat_outBubble", ColorVal::rgb(og[0]));
    put("chat_outBubbleGradient", ColorVal::rgb(og[1]));
    put("chat_outBubbleGradient2", ColorVal::rgb(og[2]));
    put("chat_outBubbleGradient3", ColorVal::rgb(og[3]));

    put(
        "chat_attachGalleryBackground",
        ColorVal::from_hex(spec.tone_hex("gallery")),
    );
    put(
        "chat_attachPhotoBackground",
        ColorVal::from_hex(spec.tone_hex("gallery")),
    );
    put(
        "chat_attachAudioBackground",
        ColorVal::from_hex(spec.tone_hex("audio")),
    );
    put(
        "chat_attachLocationBackground",
        ColorVal::from_hex(spec.tone_hex("location")),
    );
    put(
        "chat_attachContactBackground",
        ColorVal::from_hex(spec.tone_hex("contact")),
    );
    put(
        "chat_attachPollBackground",
        ColorVal::from_hex(spec.tone_hex("poll")),
    );
    put(
        "chat_attachIcon",
        if !d {
            ColorVal::rgb(WHITE)
        } else {
            ColorVal::from_hex("#14131c")
        },
    );
    put(
        "chat_attachContactText",
        ColorVal::from_hex(spec.tone_hex("contact")),
    );
    put("chat_attachCheckBoxBackground", ColorVal::rgb(a));
    put("chat_attachCheckBoxCheck", ColorVal::rgb(on));
    put("chat_attachPermissionMark", ColorVal::rgb(p.get("danger")));
    put("chat_attachPermissionImage", ColorVal::rgb(p.get("muted")));
    put("chat_attachPermissionText", ColorVal::rgb(p.get("muted")));
    put("chat_attachEmptyImage", ColorVal::rgb(p.get("muted")));

    put("stories_circle1", ColorVal::from_hex(spec.story_ring[0]));
    put("stories_circle2", ColorVal::from_hex(spec.story_ring[1]));
    put(
        "stories_circle_dialog1",
        ColorVal::from_hex(spec.story_ring[0]),
    );
    put(
        "stories_circle_dialog2",
        ColorVal::from_hex(spec.story_ring[1]),
    );

    put("chat_tagAdmin", ColorVal::rgb(p.get("brand")));
    put(
        "chat_tagCreator",
        ColorVal::rgb(if !d { brand_dark } else { a }),
    );
    put("topics_unreadCounter", ColorVal::rgb(a));
    put(
        "topics_unreadCounterMuted",
        ColorVal::rgb(p.get("muted_badge")),
    );
    put("contacts_inviteBackground", ColorVal::rgb(a));
    put("contacts_inviteText", ColorVal::rgb(on));

    put("chat_msgIvButtonDefaultIn", ColorVal::rgba(a, 0x1f));
    put("chat_msgIvButtonDefaultInPressed", ColorVal::rgba(a, 0x33));
    put(
        "chat_msgIvButtonDefaultInText",
        ColorVal::rgb(p.get("brand")),
    );
    put("chat_msgIvButtonDefaultInlineIn", ColorVal::rgba(a, 0x1f));
    put(
        "chat_msgIvButtonDefaultInlineInPressed",
        ColorVal::rgba(a, 0x33),
    );
    put(
        "chat_msgIvButtonDefaultInlineInText",
        ColorVal::rgb(p.get("brand")),
    );
    put("chat_msgIvButtonPrimaryIn", ColorVal::rgb(a));
    put(
        "chat_msgIvButtonPrimaryInPressed",
        ColorVal::rgb(brand_dark),
    );
    put("chat_msgIvButtonPrimaryInText", ColorVal::rgb(on));
    put(
        "chat_botKeyboardButtonBackground",
        ColorVal::rgb(p.get("raised")),
    );
    let pressed_bg = p.rgb.get("step").copied().unwrap_or_else(|| p.get("hover"));
    put(
        "chat_botKeyboardButtonBackgroundPressed",
        ColorVal::rgb(pressed_bg),
    );
    put("chat_botKeyboardButtonText", ColorVal::rgb(p.get("normal")));

    // controls inside outgoing bubbles
    let oc = rgb_to_f(parse_hex_rgb(spec.out_ctl));
    let ocn = rgb_to_f(parse_hex_rgb(spec.out_ctl_on));
    let bo = p.get("bubble_out");

    put("chat_messageTextOut", ColorVal::rgb(ot));
    put("chat_outReplyMessageText", ColorVal::rgb(ot));
    put("chat_outAudioPerfomerText", ColorVal::rgb(ot));
    put("chat_outAudioPerfomerSelectedText", ColorVal::rgb(ot));
    put("chat_outContactPhoneText", ColorVal::rgb(o2));
    put("chat_outContactPhoneSelectedText", ColorVal::rgb(o2));
    put("chat_outLoader", ColorVal::rgb(oc));
    put(
        "chat_outLoaderSelected",
        ColorVal::rgb(mix(BLACK, oc, 0.08)),
    );
    put("chat_outMediaIcon", ColorVal::rgb(ocn));
    put("chat_outMediaIconSelected", ColorVal::rgb(ocn));
    put("chat_outFileBackground", ColorVal::rgb(oc));
    put(
        "chat_outFileBackgroundSelected",
        ColorVal::rgb(mix(BLACK, oc, 0.08)),
    );
    put("chat_outFileProgress", ColorVal::rgb(ocn));
    put("chat_outFileProgressSelected", ColorVal::rgb(ocn));
    put("chat_outAudioSeekbar", ColorVal::rgb(mix(oc, bo, 0.35)));
    put(
        "chat_outAudioSeekbarSelected",
        ColorVal::rgb(mix(oc, bo, 0.45)),
    );
    put("chat_outAudioCacheSeekbar", ColorVal::rgba(oc, 0x40));
    put("chat_outAudioSeekbarFill", ColorVal::rgb(oc));
    put("chat_outVoiceSeekbar", ColorVal::rgb(mix(oc, bo, 0.35)));
    put(
        "chat_outVoiceSeekbarSelected",
        ColorVal::rgb(mix(oc, bo, 0.45)),
    );
    put("chat_outVoiceSeekbarFill", ColorVal::rgb(oc));
    put("chat_outAudioProgress", ColorVal::rgb(ocn));
    put("chat_outAudioSelectedProgress", ColorVal::rgb(ocn));
    put("chat_outReactionButtonBackground", ColorVal::rgb(oc));
    put("chat_outReactionButtonText", ColorVal::rgb(ot));
    put("chat_outReactionButtonTextSelected", ColorVal::rgb(ocn));
    put("chat_outContactBackground", ColorVal::rgb(oc));
    put("chat_outContactIcon", ColorVal::rgb(ocn));
    put("chat_outTextSelectionHighlight", ColorVal::rgba(oc, 0x40));
    put("chat_outTextSelectionCursor", ColorVal::rgb(oc));
    put("chat_outLinkSelectBackground", ColorVal::rgba(oc, 0x33));
    put("chat_outCodeBackground", ColorVal::rgba(oc, 0x26));
    put("chat_outTableBackground", ColorVal::rgb(mix(oc, bo, 0.12)));
    put("chat_outTableBorder", ColorVal::rgb(mix(oc, bo, 0.3)));
    put("chat_outDivider", ColorVal::rgba(oc, 0x40));
    put(
        "chat_outBubbleSelected",
        ColorVal::rgb(mix(BLACK, bo, 0.12)),
    );
    put(
        "chat_outArticleDetailsLine",
        ColorVal::rgb(mix(oa, bo, 0.4)),
    );
    put("chat_outArticleDetailsArrow", ColorVal::rgb(oa));
    put(
        "chat_outArticleCodeScrollbar",
        ColorVal::rgb(mix(oa, bo, 0.4)),
    );
    put(
        "chat_outArticleCodeScrollbarBackground",
        ColorVal::rgb(mix(oa, bo, 0.15)),
    );
    put(
        "chat_outBubbleLocationPlaceholder",
        ColorVal::rgba(oc, 0x1e),
    );
    put("chat_outViews", ColorVal::rgb(o2));
    put("chat_outViewsSelected", ColorVal::rgb(o2));
    put("chat_outVenueInfoText", ColorVal::rgb(o2));
    put("chat_outVenueInfoSelectedText", ColorVal::rgb(o2));
    put("chat_outMenu", ColorVal::rgb(o2));
    put("chat_outMenuSelected", ColorVal::rgb(o2));
    put("chat_outPollCorrectAnswer", ColorVal::rgb(oc));
    put(
        "chat_outPollWrongAnswer",
        ColorVal::rgb(mix(p.get("danger"), oc, 0.5)),
    );
    put("chat_msgIvButtonDefaultOut", ColorVal::rgba(oc, 0x26));
    put(
        "chat_msgIvButtonDefaultOutPressed",
        ColorVal::rgba(oc, 0x40),
    );
    put("chat_msgIvButtonDefaultOutText", ColorVal::rgb(oa));
    put("chat_msgIvButtonDefaultInlineOut", ColorVal::rgba(oc, 0x26));
    put(
        "chat_msgIvButtonDefaultInlineOutPressed",
        ColorVal::rgba(oc, 0x40),
    );
    put("chat_msgIvButtonDefaultInlineOutText", ColorVal::rgb(oa));
    put("chat_msgIvButtonPrimaryOut", ColorVal::rgb(oc));
    put(
        "chat_msgIvButtonPrimaryOutPressed",
        ColorVal::rgb(mix(BLACK, oc, 0.08)),
    );
    put("chat_msgIvButtonPrimaryOutText", ColorVal::rgb(ocn));
    put(
        "chat_outArticleCodeBackground",
        ColorVal::rgb(mix(oc, bo, 0.12)),
    );
    put("chat_outSpokenWord", ColorVal::rgb(oa));
    put("chat_compact_spokenWord", ColorVal::rgb(p.get("brand")));

    let svc_rgb: RgbF = [
        p.service[0] as f64,
        p.service[1] as f64,
        p.service[2] as f64,
    ];
    put(
        "chat_serviceBackgroundSelected",
        ColorVal::rgba(
            round_rgb_f(mix(
                if !d { BLACK } else { WHITE },
                svc_rgb,
                if !d { 0.15 } else { 0.08 },
            )),
            0xcc,
        ),
    );
    if !d {
        for k in [
            "actionIcon",
            "actionText",
            "botButtonText",
            "progress",
            "pullingDownText",
            "topicEmptyText",
            "topicSeparatorText",
            "outTranscribeButton",
        ] {
            put(&format!("chat_compact_{k}"), ColorVal::rgb(p.get("normal")));
        }
        put(
            "chat_reactionServiceButtonTextSelected",
            ColorVal::rgb(p.get("normal")),
        );
    }

    for (k, v) in android_details(spec, p, a, on, bo) {
        ov.insert(k, v);
    }
    for (k, v) in android_dark_ui(spec) {
        ov.insert(k, v);
    }
    for (k, v) in android_identity(spec, p) {
        ov.insert(k, v);
    }
    ov
}

fn u32_to_color_val(v: u32) -> ColorVal {
    ColorVal::from_rgba_u8([
        ((v >> 16) & 0xff) as u8,
        ((v >> 8) & 0xff) as u8,
        (v & 0xff) as u8,
        ((v >> 24) & 0xff) as u8,
    ])
}

pub fn build_android(
    spec: &ThemeSpec,
    p: &Palette,
    wall4: &[String; 4],
    upstream_dir: &Path,
    out_dir: &Path,
    snapper: &mut Snapper,
) -> Result<(PathBuf, usize), String> {
    static AVATAR_KEY: OnceLock<Regex> = OnceLock::new();
    let avatar_key = AVATAR_KEY.get_or_init(|| {
        Regex::new(r"^avatar_background\w*(Red|Orange|Violet|Green|Cyan|Pink|Blue)$").unwrap()
    });

    let known: HashSet<String> = android_keys(upstream_dir)?.into_values().collect();
    let (light, brand_keys) = android_defaults(upstream_dir)?;

    let (base, from_light) = if spec.dark {
        let base = android_base(upstream_dir, true)?;
        let skip = ["voipgroup_", "premium", "statisticChart", "color_"];
        let mut fl: IndexMap<String, u32> = IndexMap::new();
        for (k, &v) in &light {
            if !base.contains_key(k) && !skip.iter().any(|s| k.starts_with(s)) {
                fl.insert(k.clone(), darkify(v, spec, k));
            }
        }
        (base, fl)
    } else {
        (light, IndexMap::new())
    };

    let mut out: IndexMap<String, ColorVal> = IndexMap::new();
    for (k, &v) in &base {
        if avatar_key.is_match(k) {
            out.insert(k.clone(), u32_to_color_val(v));
            continue;
        }
        let a = ((v >> 24) & 0xff) as u8;
        let nr = recolor(
            [
                ((v >> 16) & 0xff) as u8,
                ((v >> 8) & 0xff) as u8,
                (v & 0xff) as u8,
            ],
            spec,
            k,
        );
        out.insert(k.clone(), ColorVal::from_rgba_u8([nr[0], nr[1], nr[2], a]));
    }
    for (k, &v) in &from_light {
        out.insert(k.clone(), u32_to_color_val(v));
    }
    for (k, which) in &brand_keys {
        if from_light.contains_key(k) || !spec.dark {
            let c = if which == "TELEGRAM_COLOR" {
                spec.brand()
            } else {
                p.get("brand")
            };
            out.insert(k.clone(), ColorVal::rgb(c));
        }
    }
    for (k, v) in android_overrides(spec, p, wall4) {
        out.insert(k, v);
    }

    let mut stale: Vec<String> = out
        .keys()
        .filter(|k| !known.contains(*k))
        .cloned()
        .collect();
    stale.sort();
    if !stale.is_empty() {
        println!(
            "   android {}: dropping keys Telegram no longer has: {:?}",
            spec.title, stale
        );
    }
    out.retain(|k, _| known.contains(k));

    let mut colors: HashMap<String, Rgba> = HashMap::with_capacity(out.len());
    for (k, cv) in &mut out {
        let rgba = cv.to_rgba_u8();
        let a = rgba[3];
        if !is_protected(k) && a > 0 {
            let snapped = snapper.snap([rgba[0], rgba[1], rgba[2]]);
            *cv = ColorVal::from_rgba_u8([snapped[0], snapped[1], snapped[2], a]);
            colors.insert(k.clone(), [snapped[0], snapped[1], snapped[2], a]);
        } else {
            colors.insert(k.clone(), rgba);
        }
    }

    let repaired = fix_android(&colors, Some(snapper));
    let mut rep_keys: Vec<String> = repaired.keys().cloned().collect();
    rep_keys.sort();
    println!(
        "   android {}: {} contrast repairs {:?}",
        spec.title,
        repaired.len(),
        &rep_keys[..rep_keys.len().min(60)]
    );
    for (k, rgba) in repaired {
        out.insert(k, ColorVal::from_rgba_u8(rgba));
    }

    let mut sorted_lines: BTreeMap<String, String> = BTreeMap::new();
    for (k, cv) in &out {
        sorted_lines.insert(k.clone(), cv.to_argb_hex());
    }
    sorted_lines.insert("chat_outBubbleGradientAnimated".into(), "1".into());

    let mut content = String::with_capacity(sorted_lines.len() * 40);
    for (k, v) in &sorted_lines {
        content.push_str(k);
        content.push('=');
        content.push_str(v);
        content.push('\n');
    }

    let path = out_dir.join(format!("Discord {}.attheme", spec.title));
    fs::write(&path, content.as_bytes())
        .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
    Ok((path, sorted_lines.len()))
}
