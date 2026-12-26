//! Android `.attheme` 主题构建器。
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use indexmap::IndexMap;
use regex::Regex;

use crate::color::{mix, parse_hex_rgb, rgb_to_f, RgbF, Rgba, BLACK, WHITE};
use crate::fixers::fix_android;
use crate::ramps::{is_protected, Snapper};
use crate::spec::{
    avatar_pair, avatar_tone_hex, dark_ui, darkify, ensure_contrast, fill_for_white,
    identity_colors, recolor, round_rgb_f, tone_on, tone_on_out, ColorVal, Palette, ThemeSpec,
    CHART_LINES,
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

pub fn android_base(upstream_dir: &Path, dark: bool) -> Result<IndexMap<String, u32>, String> {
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

fn android_details(spec: &ThemeSpec, p: &Palette, a: RgbF, on: RgbF) -> IndexMap<String, ColorVal> {
    let d = spec.dark;
    let ter = p.get("tertiary");
    let dg = p.get("danger");
    let gn = p.get("online");
    let brand_dark = spec.brand_dark();
    let (fill, fill_over) = (p.get("fill"), p.get("fill_over"));
    // 设置里的强调色文字（添加账号、更换号码……）：列表和弹窗上都要达到正文对比度
    let text_on_accent = if d {
        rgb_to_f(parse_hex_rgb(spec.saved_avatar[0]))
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
        // 空状态插图、弹窗的关闭叉（StarsReactionsSheet 等）和投票附件图标
        "dialogEmptyImage",
        "sessions_devicesImage",
        "pollCreateIcons",
        "actionBarDefaultSearchArchivedPlaceholder",
        "chat_muteIcon",
        "chat_topPanelClose",
        "chat_secretChatStatusText",
        "groupcreate_hintText",
        "share_icon",
    ] {
        put(k, ColorVal::rgb(ter));
    }
    put("groupcreate_sectionText", ColorVal::rgb(p.get("muted")));
    // 搜索框的底色比弹窗深一档，提示字和放大镜也要跟着深一档
    for k in ["dialogSearchHint", "chat_emojiSearchIcon"] {
        put(k, ColorVal::rgb(p.get("muted")));
    }
    // 已选成员胶囊上的小叉，画在默认头像偏亮的那个颜色上，两款主题都用深色
    if !d {
        put("groupcreate_spanDelete", ColorVal::rgb(p.get("normal")));
    }

    // 当文字用的红和绿（删除、退出登录、"用户名可用"、加密聊天）：浅色主题要比图标用的深一档
    for k in ["text_RedRegular", "chats_draft"] {
        put(k, ColorVal::rgb(p.get("danger_text")));
    }
    put("text_RedBold", ColorVal::rgb(p.get("danger_bold")));
    for k in [
        "windowBackgroundWhiteGreenText",
        "windowBackgroundWhiteGreenText2",
        "chats_secretName",
        "chats_secretIcon",
        "profile_status",
        "location_sendLiveLocationText",
        "chat_inPsaNameText",
        "wallet_inputCurrency",
    ] {
        put(k, ColorVal::rgb(p.get("online_text")));
    }

    // 只当底色用、上面压白字的强调色：未读角标、按钮、通话条、开关整行
    for k in [
        "telegram_color",
        "chats_unreadCounter",
        "topics_unreadCounter",
        "chat_goDownButtonCounterBackground",
        "windowBackgroundChecked",
        "returnToCallBackground",
        "contacts_inviteBackground",
        "chat_msgIvButtonPrimaryIn",
        "chat_attachCheckBoxBackground",
        "dialogFloatingButton",
        "location_sendLocationBackground",
        "passport_authorizeBackground",
        "picker_badge",
        // 机器人菜单按钮、日历里选中的日期、录音时的圆
        "chat_messagePanelVoiceBackground",
    ] {
        put(k, ColorVal::rgb(fill));
    }
    put("chat_msgIvButtonPrimaryInPressed", ColorVal::rgb(fill_over));
    put(
        "passport_authorizeBackgroundSelected",
        ColorVal::rgb(fill_over),
    );
    put("picker_badgeText", ColorVal::rgb(on));
    put("picker_enabledButton", ColorVal::rgb(p.get("brand")));
    for k in [
        "files_folderIconBackground",
        "sharedMedia_startStopLoadIcon",
        "location_placeLocationBackground",
        "location_liveLocationProgress",
        "dialog_liveLocationProgress",
    ] {
        put(k, ColorVal::rgb(a));
    }

    // 归档聊天的标题栏和主列表是同一块界面，不再单独用白色
    put("actionBarDefaultArchived", ColorVal::rgb(p.get("list")));
    put(
        "actionBarDefaultArchivedTitle",
        ColorVal::rgb(p.get("header")),
    );
    put(
        "actionBarDefaultArchivedIcon",
        ColorVal::rgb(p.get("interactive")),
    );
    put(
        "actionBarDefaultArchivedSearch",
        ColorVal::rgb(p.get("normal")),
    );
    put(
        "actionBarDefaultArchivedSelector",
        ColorVal::from_rgba_u8(p.sel_overlay),
    );

    // 收到的消息里的轨道、分割线和底块：普通模式画在白气泡上，紧凑模式直接画在列表底色上，两边都要看得见
    put(
        "chat_inVoiceSeekbar",
        ColorVal::rgb(mix(a, p.get("bubble_in"), if d { 0.45 } else { 0.35 })),
    );
    put(
        "chat_inAudioSeekbar",
        ColorVal::from_hex(if d { "#4a4860" } else { "#c5ccda" }),
    );
    put(
        "chat_inAudioCacheSeekbar",
        ColorVal::rgba(a, if d { 0x59 } else { 0x40 }),
    );
    let tint = if d { p.get("brand") } else { a };
    put("chat_inDivider", ColorVal::rgba(p.get("normal"), 0x24));
    put(
        "chat_inArticleCodeBackground",
        ColorVal::rgba(tint, if d { 0x1f } else { 0x1a }),
    );
    put(
        "chat_inTableBackground",
        ColorVal::rgba(tint, if d { 0x17 } else { 0x14 }),
    );
    put(
        "chat_inTableBorder",
        ColorVal::rgba(tint, if d { 0x33 } else { 0x40 }),
    );
    if !d {
        put("chat_inLocationBackground", ColorVal::rgb(p.get("sunken")));
        put("chat_inFileBackground", ColorVal::rgb(p.get("divider")));
    }
    put(
        "player_progressBackground",
        ColorVal::from_hex(if d { "#353347" } else { "#d5dbe7" }),
    );
    put(
        "buttonNeutral",
        ColorVal::from_hex(if d { "#353347" } else { "#dde2ec" }),
    );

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
        ColorVal::rgb(tone_on_out(spec, dg, 4.5)),
    );
    put("chat_msgIvButtonSuccessOut", ColorVal::rgba(gn, 0x26));
    put(
        "chat_msgIvButtonSuccessOutPressed",
        ColorVal::rgba(gn, 0x40),
    );
    put(
        "chat_msgIvButtonSuccessOutText",
        ColorVal::rgb(tone_on_out(spec, gn, 4.5)),
    );

    put(
        "chat_outPollCorrectAnswer",
        ColorVal::rgb(tone_on_out(spec, gn, 3.0)),
    );
    put(
        "chat_outPollWrongAnswer",
        ColorVal::rgb(tone_on_out(spec, dg, 3.0)),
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

    put(
        "windowBackgroundUnchecked",
        ColorVal::rgb(if d { p.get("raised") } else { ter }),
    );
    if !d {
        put("returnToCallMutedBackground", ColorVal::rgb(ter));
        // 下拉归档时露出的整条底色，上面是写死的白字（PullForegroundDrawable）
        put(
            "chats_archivePullDownBackground",
            ColorVal::rgb(p.get("muted_badge")),
        );
    }

    ov
}

/// 紧凑模式：没有壁纸和收到消息的气泡，消息直接排在纯色背景上，最像 Discord。
/// 和 AI 机器人聊天时固定用它，其他聊天要在调试菜单里打开（设置页底部连点两次版本号 → Compact Mode）。
///
/// 规则照搬 `Theme.java` 给带强调色主题用的那套：自己的消息沿用普通气泡的底色和强调色，
/// 收到的消息、日期条、按钮画在 `chat_compact_background` 上。Telegram 的默认值是纯黑白，不跟主题。
fn android_compact(spec: &ThemeSpec, p: &Palette) -> IndexMap<String, ColorVal> {
    let d = spec.dark;
    let a = spec.brand();
    let hex = |h: &str| rgb_to_f(parse_hex_rgb(h));
    let (oa, o2) = (hex(spec.out_accent), hex(spec.out_text2));
    let (oc, ocn) = (hex(spec.out_ctl), hex(spec.out_ctl_on));
    let bg = p.get("list");
    let brand = p.get("brand");
    let quiet = p.get("interactive");
    let tertiary = p.get("tertiary");

    let entries: Vec<(&str, ColorVal)> = vec![
        ("background", ColorVal::rgb(bg)),
        // 顶部和底部的渐隐必须和背景同色，否则会露出一条边
        ("fadeEdge", ColorVal::rgb(bg)),
        ("fadeMiddle", ColorVal::rgba(bg, 0xa3)),
        // 自己发出的消息
        ("outBackground", ColorVal::rgb(p.get("bubble_out"))),
        ("outTimeText", ColorVal::rgb(o2)),
        ("outSecondaryText", ColorVal::rgb(o2)),
        ("outCheck", ColorVal::rgb(oa)),
        ("outAccent", ColorVal::rgb(oa)),
        ("outReplyLine", ColorVal::rgb(oa)),
        ("outReplyText", ColorVal::rgb(oa)),
        ("outReplyBackground", ColorVal::rgba(oa, 0x1a)),
        ("outAccentFill", ColorVal::rgb(oc)),
        ("outAccentIcon", ColorVal::rgb(ocn)),
        ("outAccentLight", ColorVal::rgba(oc, 0x59)),
        ("outAccentBorder", ColorVal::rgba(oc, 0x4d)),
        ("outTranscribeButton", ColorVal::rgb(oc)),
        // 收到的消息
        ("inTimeText", ColorVal::rgb(tertiary)),
        ("inAudioDuration", ColorVal::rgb(tertiary)),
        ("inWaveform", ColorVal::rgb(a)),
        (
            "inWaveformBackground",
            ColorVal::rgba(a, if d { 0x66 } else { 0x4d }),
        ),
        ("inTranscribeButton", ColorVal::rgb(a)),
        ("replyText", ColorVal::rgb(p.get("muted"))),
        ("spokenWord", ColorVal::rgb(brand)),
        // 日期条、系统消息、按钮和表情回应
        (
            "actionBackground",
            ColorVal::rgba(brand, if d { 0x1f } else { 0x17 }),
        ),
        ("actionText", ColorVal::rgb(quiet)),
        ("actionIcon", ColorVal::rgb(quiet)),
        ("sideButtonIcon", ColorVal::rgb(quiet)),
        ("botButtonText", ColorVal::rgb(p.get("normal"))),
        ("pullingDownText", ColorVal::rgb(quiet)),
        ("topicEmptyText", ColorVal::rgb(quiet)),
        ("topicSeparatorText", ColorVal::rgb(quiet)),
        ("progress", ColorVal::rgb(a)),
        (
            "reactionBackground",
            ColorVal::rgba(brand, if d { 0x26 } else { 0x1a }),
        ),
        ("reactionText", ColorVal::rgb(quiet)),
        ("reactionBackgroundSelected", ColorVal::rgb(p.get("fill"))),
        ("reactionTextSelected", ColorVal::rgb(hex(spec.on_accent))),
    ];
    entries
        .into_iter()
        .map(|(k, v)| (format!("chat_compact_{k}"), v))
        .collect()
}

fn android_dark_ui(spec: &ThemeSpec) -> IndexMap<String, ColorVal> {
    let r = dark_ui(spec.dark);
    let rc = |k: &str| round_rgb_f(r[k]);
    let rca = |k: &str, a: u8| ColorVal::rgba(round_rgb_f(r[k]), a);
    let m = |a: RgbF, b: &str, t: f64| round_rgb_f(mix(a, r[b], t));

    let entries: Vec<(&str, ColorVal)> = vec![
        ("voipgroup_dialogBackground", ColorVal::rgb(rc("dialog"))),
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
        (
            "voipgroup_topPanelGray",
            ColorVal::from_hex(spec.surface_hex("muted_badge")),
        ),
    ];
    entries
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect()
}

fn android_identity(spec: &ThemeSpec, p: &Palette) -> IndexMap<String, ColorVal> {
    let identity = identity_colors(spec.dark);
    let mut ov = IndexMap::new();
    for (&k, &v) in &identity {
        if k.starts_with("color_") || k.starts_with("stories_circle") {
            ov.insert(k.to_string(), ColorVal::rgb(v));
        }
    }
    for (line, color) in CHART_LINES {
        ov.insert(
            format!("statisticChartLine_{line}"),
            ColorVal::rgb(identity[color]),
        );
    }
    ov.insert(
        "statisticChartLineEmpty".into(),
        ColorVal::rgb(p.get("divider")),
    );
    ov.insert(
        "statisticChartActiveLine".into(),
        ColorVal::rgba(if spec.dark { WHITE } else { BLACK }, 0x33),
    );
    // 坐标轴文字
    for k in ["statisticChartSignature", "statisticChartSignatureAlpha"] {
        ov.insert(k.into(), ColorVal::rgb(p.get("tertiary")));
    }
    // 礼物角标，上面是白字
    ov.insert("gift_ribbon".into(), ColorVal::rgb(p.get("fill")));
    ov.insert(
        "gift_ribbon_soldout".into(),
        ColorVal::rgb(fill_for_white(p.get("danger"), 4.4)),
    );
    ov.insert(
        "calls_callReceivedGreenIcon".into(),
        ColorVal::rgb(round_rgb_f(p.get("online"))),
    );
    ov.insert(
        "calls_callReceivedRedIcon".into(),
        ColorVal::rgb(round_rgb_f(p.get("danger"))),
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
    // 新版资料页不再显示这个按钮，只剩抽奖结果的提示条用它当底，上面是正文色（BoostDialogs）
    put(
        "profile_actionPressedBackground",
        if d {
            ColorVal::rgb(p.get("fill_over"))
        } else {
            ColorVal::from_hex(spec.saved_avatar[0])
        },
    );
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
    // 文件夹未读数的数字用背景色画（FilterTabsView、MainTabsActivity），深色主题里底色要亮，不能和压白字的角标共用
    put(
        "chats_tabUnreadUnactiveBackground",
        ColorVal::rgb(p.get("tertiary")),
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
    put("chat_recordVoiceCancel", ColorVal::rgb(p.get("brand")));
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
    // 渐变上的星星、标题和粒子一律用白色，和按钮文字一致
    put("premiumStarGradient1", ColorVal::rgb(WHITE));
    put("premiumStarGradient2", ColorVal::from_hex("#e6e7ee"));
    put("premiumStartSmallStarsColor", ColorVal::rgba(WHITE, 0x5a));
    put("premiumStartSmallStarsColor2", ColorVal::rgba(WHITE, 0x5a));
    put("premiumGradientBackgroundOverlay", ColorVal::rgb(WHITE));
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
    // 红底按钮和底栏的出错角标压白字，未接来电的箭头又直接画在列表和气泡上
    put(
        "fill_RedNormal",
        ColorVal::rgb(fill_for_white(p.get("danger"), 4.4)),
    );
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
    // 只出现在永远深色的图片查看器和编辑器里，两款主题都用在深底上看得清的雾紫
    put("chat_editMediaButton", ColorVal::from_hex("#7c82b8"));
    // 录音条裁掉的两端和中间的时长标签，压白字，要比录音条本身深
    put(
        "chat_recordedVoiceDarkerBackground",
        ColorVal::rgb(spec.brand_dark()),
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
    // 代码块左边的竖线，底色是它的 10%
    put("chat_inCodeBackground", ColorVal::rgb(p.get("brand")));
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

    // 名字是附件菜单，实际用途是状态色底：Audio =「终止会话」「删除链接」按钮和失效链接，
    // Location = 有效链接，Poll = 快到期的链接，都压白字或白图标（SessionBottomSheet、ManageLinksActivity）
    let identity = identity_colors(d);
    let tile = |t: &str, ratio: f64| {
        ColorVal::rgb(fill_for_white(
            rgb_to_f(parse_hex_rgb(spec.tone_hex(t))),
            ratio,
        ))
    };
    put("chat_attachGalleryBackground", ColorVal::rgb(p.get("fill")));
    put(
        "chat_attachAudioBackground",
        ColorVal::rgb(fill_for_white(p.get("danger"), 4.4)),
    );
    put("chat_attachLocationBackground", tile("location", 3.7));
    put("chat_attachContactBackground", tile("contact", 3.7));
    put(
        "chat_attachPollBackground",
        ColorVal::rgb(identity["color_yellow"]),
    );
    put("chat_attachIcon", ColorVal::rgb(WHITE));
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

    for (k, v) in android_details(spec, p, a, on) {
        ov.insert(k, v);
    }
    for (k, v) in android_compact(spec, p) {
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
