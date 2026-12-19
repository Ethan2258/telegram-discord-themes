/// 三端自动对比度修复器（Android、Desktop、iOS，精确对应 `fixers.py`）。
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use indexmap::IndexMap;
use regex::Regex;

use crate::autopair::{android_pairs, desktop_pairs};
use crate::color::{
    contrast_f, hls_to_rgb, lum_u8, over_rgba_f, py_round_u8, rgb_to_f, rgb_to_hls, Rgb, RgbF, Rgba,
};
use crate::ramps::Snapper;

pub const TARGET: f64 = 3.0;
pub const TARGET_MAIN: f64 = 4.5;

fn is_scrim(bg: Rgba) -> bool {
    bg[3] < 0xc0 && lum_u8([bg[0], bg[1], bg[2]]) < 0.05
}

pub fn fix_color(fg: RgbF, bgs: &[RgbF], ratio: f64, snapper: Option<&Snapper>) -> Option<Rgb> {
    if bgs.iter().all(|&b| contrast_f(fg, b) >= ratio) {
        return None;
    }
    if let Some(sn) = snapper {
        for c in sn.candidates_f(fg).into_iter().take(12) {
            if bgs.iter().all(|&b| contrast_f(rgb_to_f(c), b) >= ratio) {
                return Some(c);
            }
        }
    }
    let (h, l, s) = rgb_to_hls(fg[0] / 255.0, fg[1] / 255.0, fg[2] / 255.0);
    let mut best: Option<(Rgb, f64)> = None;
    let mut best_score = -1.0f64;
    let mut fallback: Rgb = [py_round_u8(fg[0]), py_round_u8(fg[1]), py_round_u8(fg[2])];

    for step in [-0.01f64, 0.01f64] {
        let mut ll = l;
        for _ in 0..101 {
            ll = (ll + step).clamp(0.0, 1.0);
            let (r, g, b) = hls_to_rgb(h, ll, s);
            let c = [
                py_round_u8(r * 255.0),
                py_round_u8(g * 255.0),
                py_round_u8(b * 255.0),
            ];
            let score = bgs
                .iter()
                .map(|&bg| contrast_f(rgb_to_f(c), bg))
                .fold(f64::INFINITY, f64::min);
            if score >= ratio {
                let d = (ll - l).abs();
                if best.is_none() || d < best.unwrap().1 {
                    best = Some((c, d));
                }
                break;
            }
            if score > best_score {
                best_score = score;
                fallback = c;
            }
            if ll == 0.0 || ll == 1.0 {
                break;
            }
        }
    }

    Some(best.map_or(fallback, |(c, _)| c))
}

const A_EXPLICIT: &[(&str, &[&str])] = &[
    ("chat_inMediaIcon", &["chat_inLoader"]),
    ("chat_inMediaIconSelected", &["chat_inLoaderSelected"]),
    ("chat_outMediaIcon", &["chat_outLoader"]),
    ("chat_outMediaIconSelected", &["chat_outLoaderSelected"]),
    ("chat_inContactIcon", &["chat_inContactBackground"]),
    ("chat_outContactIcon", &["chat_outContactBackground"]),
    ("dialogRoundCheckBoxCheck", &["dialogRoundCheckBox"]),
    ("dialogFloatingIcon", &["dialogFloatingButton"]),
    ("chats_mentionIcon", &["chats_unreadCounter"]),
    (
        "chats_unreadCounterText",
        &["chats_unreadCounter", "chats_unreadCounterMuted"],
    ),
    ("location_sendLiveLocationText", &["windowBackgroundWhite"]),
    ("location_sendLocationText", &["windowBackgroundWhite"]),
    (
        "actionBarDefaultSubmenuItemIcon",
        &["actionBarDefaultSubmenuBackground"],
    ),
    (
        "actionBarDefaultSubmenuItem",
        &["actionBarDefaultSubmenuBackground"],
    ),
    ("chat_inContactNameText", &["chat_inBubble"]),
    ("chat_outContactNameText", &["chat_outBubble"]),
    ("chat_inContactPhoneText", &["chat_inBubble"]),
    (
        "chat_inContactPhoneSelectedText",
        &["chat_inBubbleSelected"],
    ),
    ("chat_outContactPhoneText", &["chat_outBubble"]),
    (
        "chat_outContactPhoneSelectedText",
        &["chat_outBubbleSelected"],
    ),
    ("chat_inReactionButtonText", &["chat_inBubble"]),
    ("chat_outReactionButtonText", &["chat_outBubble"]),
    (
        "chat_inReactionButtonTextSelected",
        &["chat_inReactionButtonBackground"],
    ),
    (
        "chat_outReactionButtonTextSelected",
        &["chat_outReactionButtonBackground"],
    ),
    ("glass_tabSelectedText", &["glass_targetMainTabs"]),
    ("glass_tabUnselected", &["glass_targetMainTabs"]),
    ("glass_defaultIcon", &["glass_targetMainTabs"]),
    ("glass_defaultText", &["glass_targetMainTabs"]),
    ("chat_inFileInfoText", &["chat_inBubble"]),
    ("chat_inFileInfoSelectedText", &["chat_inBubbleSelected"]),
    ("chat_outFileInfoText", &["chat_outBubble"]),
    ("chat_outFileInfoSelectedText", &["chat_outBubbleSelected"]),
    ("chat_inFileNameText", &["chat_inBubble"]),
    ("chat_outFileNameText", &["chat_outBubble"]),
    ("chats_actionIcon", &["chats_actionBackground"]),
    ("profile_actionIcon", &["profile_actionBackground"]),
    ("undo_cancelColor", &["undo_background"]),
    ("undo_infoColor", &["undo_background"]),
    ("chat_serviceText", &["chat_serviceBackground"]),
    ("chat_serviceLink", &["chat_serviceBackground"]),
    ("chat_botButtonText", &["chat_serviceBackground"]),
    ("returnToCallText", &["returnToCallBackground"]),
    ("chats_archiveText", &["chats_archiveBackground"]),
    ("chats_archiveIcon", &["chats_archiveBackground"]),
    ("contacts_inviteText", &["contacts_inviteBackground"]),
    (
        "featuredStickers_buttonText",
        &["featuredStickers_addButton"],
    ),
    (
        "chat_botKeyboardButtonText",
        &["chat_botKeyboardButtonBackground"],
    ),
    ("chat_status", &["actionBarDefault"]),
    ("code_keyword", &["chat_inBubble"]),
    ("code_string", &["chat_inBubble"]),
    ("code_number", &["chat_inBubble"]),
    ("code_function", &["chat_inBubble"]),
    ("code_constant", &["chat_inBubble"]),
    (
        "chat_attachIcon",
        &[
            "chat_attachGalleryBackground",
            "chat_attachFileBackground",
            "chat_attachLocationBackground",
            "chat_attachContactBackground",
            "chat_attachPollBackground",
            "chat_attachAudioBackground",
        ],
    ),
];

const A_SKIP: &[&str] = &["chat_attachContactText"];
const A_MAIN: &[&str] = &[
    "chat_messageTextIn",
    "chat_messageTextOut",
    "chats_name",
    "windowBackgroundWhiteBlackText",
    "dialogTextBlack",
    "chat_messagePanelText",
    "actionBarDefaultTitle",
    "chats_message",
    "chats_nameMessage",
    "windowBackgroundWhiteGrayText",
    "chats_message_threeLines",
    "chat_messageLinkIn",
    "chat_messageLinkOut",
    "chat_inFileNameText",
    "chat_outFileNameText",
    "chat_inReplyNameText",
    "chat_outReplyNameText",
    "chat_inReplyMessageText",
    "chat_outReplyMessageText",
    "chat_inForwardedNameText",
    "chat_outForwardedNameText",
];
const OUT_BUBBLE: &[&str] = &[
    "chat_outBubble",
    "chat_outBubbleGradient",
    "chat_outBubbleGradient2",
    "chat_outBubbleGradient3",
];

pub fn fix_android(
    colors: &HashMap<String, Rgba>,
    snapper: Option<&Snapper>,
) -> HashMap<String, Rgba> {
    let names: HashSet<String> = colors.keys().cloned().collect();
    let mut pairs: IndexMap<String, Vec<String>> = IndexMap::new();
    for (f, b) in android_pairs(&names) {
        pairs.entry(f).or_insert_with(|| vec![b]);
    }
    for &(f, bs) in A_EXPLICIT {
        if !bs.is_empty() {
            pairs.insert(f.to_string(), bs.iter().map(|s| (*s).to_string()).collect());
        }
    }

    let base_rgba = colors["windowBackgroundWhite"];
    let base = rgb_to_f([base_rgba[0], base_rgba[1], base_rgba[2]]);
    let mut fixed = HashMap::new();

    for (f, bs) in pairs {
        if A_SKIP.contains(&f.as_str()) {
            continue;
        }
        let Some(&fg) = colors.get(&f) else {
            continue;
        };
        if bs
            .iter()
            .any(|b| colors.get(b).is_some_and(|&c| is_scrim(c)))
        {
            continue;
        }
        let mut bgs: Vec<RgbF> = Vec::new();
        for b in &bs {
            if b == "chat_outBubble" {
                for &bb in OUT_BUBBLE {
                    if let Some(&c) = colors.get(bb) {
                        bgs.push(over_rgba_f(c, base));
                    }
                }
            } else if let Some(&c) = colors.get(b) {
                bgs.push(over_rgba_f(c, base));
            }
        }
        if bgs.is_empty() {
            continue;
        }
        let comp: Vec<RgbF> = bgs.iter().map(|&b| over_rgba_f(fg, b)).collect();
        let ratio = if A_MAIN.contains(&f.as_str()) {
            TARGET_MAIN
        } else {
            TARGET
        };
        if comp
            .iter()
            .zip(bgs.iter())
            .all(|(&c, &b)| contrast_f(c, b) >= ratio)
        {
            continue;
        }
        if let Some(new_rgb) = fix_color(comp[0], &bgs, ratio, snapper) {
            fixed.insert(f, [new_rgb[0], new_rgb[1], new_rgb[2], 255]);
        }
    }
    fixed
}

const D_SKIP: &[&str] = &[
    "trayCounterFgMacInvert",
    "outlineButtonOutlineFg",
    "dialogsOnlineBadgeFgActive",
    "dialogsOnlineBadgeFg",
    "windowFgActive",
];
const D_EXPLICIT: &[(&str, &[&str])] = &[
    ("dialogsTextFgActive", &["dialogsBgActive"]),
    ("dialogsNameFgActive", &["dialogsBgActive"]),
    ("activeButtonSecondaryFg", &["activeButtonBg"]),
    ("activeButtonSecondaryFgOver", &["activeButtonBgOver"]),
    (
        "dialogsUnreadFg",
        &["dialogsUnreadBg", "dialogsUnreadBgMuted"],
    ),
];
const D_MAIN: &[&str] = &[
    "windowFg",
    "windowBoldFg",
    "dialogsNameFg",
    "historyTextInFg",
    "historyTextOutFg",
    "boxTextFg",
    "dialogsTextFg",
    "dialogsTextFgActive",
    "dialogsNameFgActive",
    "windowSubTextFg",
    "historyLinkInFg",
    "historyLinkOutFg",
    "msgInServiceFg",
    "msgOutServiceFg",
];

pub fn fix_desktop<F>(
    get: F,
    names: &HashSet<String>,
    snapper: Option<&Snapper>,
) -> IndexMap<String, Rgb>
where
    F: Fn(&str) -> Option<Rgba>,
{
    let mut pairs: IndexMap<String, Vec<String>> = IndexMap::new();
    for (f, b) in desktop_pairs(names) {
        pairs.insert(f, vec![b]);
    }
    for &(f, bs) in D_EXPLICIT {
        pairs.insert(f.to_string(), bs.iter().map(|s| (*s).to_string()).collect());
    }

    let base_rgba = get("windowBg").expect("windowBg exists");
    let base = rgb_to_f([base_rgba[0], base_rgba[1], base_rgba[2]]);
    let mut fixed = IndexMap::new();

    for (f, bs) in pairs {
        if D_SKIP.contains(&f.as_str()) {
            continue;
        }
        let Some(fv) = get(&f) else {
            continue;
        };
        if bs.iter().any(|b| get(b).is_some_and(is_scrim)) {
            continue;
        }
        let bgs: Vec<RgbF> = bs
            .iter()
            .filter_map(|b| get(b).map(|c| over_rgba_f(c, base)))
            .collect();
        if bgs.is_empty() {
            continue;
        }
        let comp = over_rgba_f(fv, bgs[0]);
        let ratio = if D_MAIN.contains(&f.as_str()) {
            TARGET_MAIN
        } else {
            TARGET
        };
        if bgs
            .iter()
            .all(|&b| contrast_f(over_rgba_f(fv, b), b) >= ratio)
        {
            continue;
        }
        if let Some(new_rgb) = fix_color(comp, &bgs, ratio, snapper) {
            fixed.insert(f, new_rgb);
        }
    }
    fixed
}

pub fn ios_rgba(v: &str) -> Option<Rgba> {
    if v == "clear" {
        return Some([0, 0, 0, 0]);
    }
    if v.len() == 8 && v.bytes().all(|b| b.is_ascii_hexdigit()) {
        let a = u8::from_str_radix(&v[0..2], 16).ok()?;
        let r = u8::from_str_radix(&v[2..4], 16).ok()?;
        let g = u8::from_str_radix(&v[4..6], 16).ok()?;
        let b = u8::from_str_radix(&v[6..8], 16).ok()?;
        return Some([r, g, b, a]);
    }
    if v.len() == 6 && v.bytes().all(|b| b.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&v[0..2], 16).ok()?;
        let g = u8::from_str_radix(&v[2..4], 16).ok()?;
        let b = u8::from_str_radix(&v[4..6], 16).ok()?;
        return Some([r, g, b, 255]);
    }
    None
}

fn ios_parse(text: &str) -> IndexMap<String, (usize, String)> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^(\s*)(\w+):\s*(.*)$").unwrap());
    let mut out = IndexMap::new();
    let mut stack: Vec<String> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let Some(caps) = re.captures(line) else {
            continue;
        };
        let depth = caps[1].len() / 2;
        stack.truncate(depth);
        stack.push(caps[2].to_string());
        let val = caps[3].trim();
        if !val.is_empty() {
            out.insert(stack.join("."), (i, val.to_string()));
        }
    }
    out
}

const IOS_SIBLING: &[(&str, &str)] = &[
    ("fg", "bg"),
    ("Fg", "Bg"),
    ("Text", "Bg"),
    ("Text", "Background"),
    ("Text", "Fill"),
    ("Foreground", "Fill"),
    ("Foreground", "Background"),
    ("Fg", "Fill"),
];

fn ios_context_rules() -> &'static [(Regex, &'static [&'static str])] {
    static RULES: OnceLock<Vec<(Regex, &'static [&'static str])>> = OnceLock::new();
    RULES.get_or_init(|| {
        vec![
            (
                Regex::new(r"^chatList\.(title|dateText|authorName|messageText|messageHighlightedText|messageDraftText|checkmark|muteIcon|pinnedBadge|secretTitle)$").unwrap(),
                &["chatList.bg"][..],
            ),
            (
                Regex::new(r"^list\.(primaryText|secondaryText|accent|destructive|placeholderText)$").unwrap(),
                &["list.itemBlocksBg"][..],
            ),
            (
                Regex::new(r"^list\.(freeText|sectionHeaderText|freeTextError|freeTextSuccess)$").unwrap(),
                &["list.blocksBg"][..],
            ),
            (
                Regex::new(r"^root\.navBar\.(button|primaryText|secondaryText|accentText|control|clearButtonForeground)$").unwrap(),
                &["root.navBar.opaqueBackground"][..],
            ),
            (
                Regex::new(r"^root\.tabBar\.(icon|text|selectedIcon|selectedText)$").unwrap(),
                &["root.tabBar.background"][..],
            ),
            (
                Regex::new(r"^root\.searchBar\.(inputText|inputPlaceholderText|inputIcon|accent)$").unwrap(),
                &["root.searchBar.inputFill"][..],
            ),
            (
                Regex::new(r"^chat\.message\.incoming\.(primaryText|secondaryText|linkText|accentText|accentControl|fileTitle|fileDescription|fileDuration)$").unwrap(),
                &["chat.message.incoming.bubble.withWp.bg"][..],
            ),
            (
                Regex::new(r"^chat\.message\.outgoing\.(primaryText|secondaryText|linkText|accentText|accentControl|fileTitle|fileDescription|fileDuration)$").unwrap(),
                &[
                    "chat.message.outgoing.bubble.withWp.bgList.0",
                    "chat.message.outgoing.bubble.withWp.bgList.1",
                    "chat.message.outgoing.bubble.withWp.bgList.2",
                    "chat.message.outgoing.bubble.withWp.bgList.3",
                ][..],
            ),
            (
                Regex::new(r"^chat\.message\.outgoingCheck$").unwrap(),
                &[
                    "chat.message.outgoing.bubble.withWp.bgList.0",
                    "chat.message.outgoing.bubble.withWp.bgList.1",
                ][..],
            ),
            (
                Regex::new(r"^chat\.inputPanel\.(inputText_v2|inputPlaceholder_v2|inputControl_v2)$").unwrap(),
                &["chat.inputPanel.inputBg"][..],
            ),
            (
                Regex::new(r"^chat\.inputPanel\.(panelControl_v2|panelControlAccent)$").unwrap(),
                &["chat.inputPanel.panelBgNoWallpaper"][..],
            ),
            (
                Regex::new(r"^actionSheet\.(standardActionText|primaryText|secondaryText|destructiveActionText|controlAccent)$").unwrap(),
                &["actionSheet.opaqueItemBg"][..],
            ),
            (
                Regex::new(r"^contextMenu\.(primary|secondary|destructive)$").unwrap(),
                &["contextMenu.background"][..],
            ),
            (
                Regex::new(r"^notification\.primaryText$").unwrap(),
                &["notification.bg"][..],
            ),
            (
                Regex::new(r"^chat\.historyNav\.fg$").unwrap(),
                &["chat.historyNav.bg"][..],
            ),
            (
                Regex::new(r"^chat\.serviceMessage\.components\.with(Custom|Default)Wp\.primaryText$").unwrap(),
                &["__service__"][..],
            ),
        ]
    })
}

pub fn fix_ios(
    text: &str,
    base_hex: &str,
    wall: &[Rgb],
    snapper: Option<&Snapper>,
) -> (String, Vec<String>) {
    static IOS_MAIN: OnceLock<Regex> = OnceLock::new();
    static IOS_SKIP: OnceLock<Regex> = OnceLock::new();
    static REPLACE_RE: OnceLock<Regex> = OnceLock::new();
    let ios_main = IOS_MAIN.get_or_init(|| {
        Regex::new(r"(primaryText|inputText_v2|title|linkText|fileTitle|messageText)$").unwrap()
    });
    let ios_skip = IOS_SKIP.get_or_init(|| {
        Regex::new(r"(segmented|disabled|Disabled|placeholder|Placeholder|reactionInactive|Separator|separator|stroke|Stroke|Highlight|highlight|knob|Selection|scam|textHighlight)").unwrap()
    });
    let replace_re = REPLACE_RE.get_or_init(|| Regex::new(r":\s*\S+$").unwrap());

    let leaves = ios_parse(text);
    let base_rgba = ios_rgba(base_hex).expect("valid ios base hex");
    let base = rgb_to_f([base_rgba[0], base_rgba[1], base_rgba[2]]);
    let mut pairs: IndexMap<String, Vec<String>> = IndexMap::new();

    for path in leaves.keys() {
        let (parent, leaf) = match path.rsplit_once('.') {
            Some((p, l)) => (p, l),
            None => ("", path.as_str()),
        };
        for &(a, b) in IOS_SIBLING {
            if let Some(stem) = leaf.strip_suffix(a) {
                let cand = if parent.is_empty() {
                    format!("{stem}{b}")
                } else {
                    format!("{parent}.{stem}{b}")
                };
                if leaves.contains_key(&cand) && cand != *path {
                    pairs.insert(path.clone(), vec![cand]);
                    break;
                }
            }
        }
        for (rx, bgs) in ios_context_rules() {
            if rx.is_match(path) {
                pairs.insert(path.clone(), bgs.iter().map(|s| (*s).to_string()).collect());
            }
        }
    }

    let mut lines: Vec<String> = text.lines().map(ToOwned::to_owned).collect();
    let mut report = Vec::new();

    for (path, bgs) in pairs {
        let leaf = path.rsplit_once('.').map_or(path.as_str(), |(_, l)| l);
        if ios_skip.is_match(leaf) {
            continue;
        }
        let Some(&(line_idx, ref val_str)) = leaves.get(&path) else {
            continue;
        };
        let Some(fg) = ios_rgba(val_str) else {
            continue;
        };
        if fg[3] == 0 {
            continue;
        }

        let bcols: Vec<RgbF> = if bgs.len() == 1 && bgs[0] == "__service__" {
            let parent = path.rsplit_once('.').map_or("", |(p, _)| p);
            let svc_key = format!("{parent}.bg");
            let svc = leaves
                .get(&svc_key)
                .and_then(|(_, v)| ios_rgba(v))
                .expect("service bg exists");
            wall.iter()
                .map(|&w| over_rgba_f(svc, rgb_to_f(w)))
                .collect()
        } else {
            if bgs.iter().any(|b| {
                leaves
                    .get(b)
                    .and_then(|(_, v)| ios_rgba(v))
                    .is_some_and(is_scrim)
            }) {
                continue;
            }
            bgs.iter()
                .filter_map(|b| {
                    leaves
                        .get(b)
                        .and_then(|(_, v)| ios_rgba(v))
                        .map(|c| over_rgba_f(c, base))
                })
                .collect()
        };

        if bcols.is_empty() {
            continue;
        }
        let ratio = if ios_main.is_match(&path) {
            TARGET_MAIN
        } else {
            TARGET
        };
        if bcols
            .iter()
            .all(|&b| contrast_f(over_rgba_f(fg, b), b) >= ratio)
        {
            continue;
        }
        if let Some(new_rgb) = fix_color(over_rgba_f(fg, bcols[0]), &bcols, ratio, snapper) {
            let replacement = format!(": {:02x}{:02x}{:02x}", new_rgb[0], new_rgb[1], new_rgb[2]);
            lines[line_idx] = replace_re
                .replace(&lines[line_idx], replacement.as_str())
                .into_owned();
            report.push(path);
        }
    }

    (format!("{}\n", lines.join("\n")), report)
}
