/// 自动前景/背景键配对规则（精确对应 `autopair.py`）。
use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;

/// 精确等价于 Python `re.findall(r'[A-Z]?[a-z0-9]+|[A-Z]+(?![a-z])|_', name)`。
pub fn tokens(name: &str) -> Vec<&str> {
    let bytes = name.as_bytes();
    let len = bytes.len();
    let mut out = Vec::new();
    let mut i = 0;

    while i < len {
        let b = bytes[i];
        if b == b'_' {
            out.push(&name[i..i + 1]);
            i += 1;
        } else if b.is_ascii_lowercase() || b.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_lowercase() || bytes[i].is_ascii_digit()) {
                i += 1;
            }
            out.push(&name[start..i]);
        } else if b.is_ascii_uppercase() {
            let start = i;
            while i < len && bytes[i].is_ascii_uppercase() {
                i += 1;
            }
            let cap_len = i - start;
            if cap_len == 1 {
                if i < len && (bytes[i].is_ascii_lowercase() || bytes[i].is_ascii_digit()) {
                    while i < len && (bytes[i].is_ascii_lowercase() || bytes[i].is_ascii_digit()) {
                        i += 1;
                    }
                }
                out.push(&name[start..i]);
            } else if i < len && bytes[i].is_ascii_lowercase() {
                // 前 cap_len - 1 个大写字母由 `[A-Z]+(?![a-z])` 匹配，最后一个大写字母留给下一轮 `[A-Z]?[a-z0-9]+`
                i -= 1;
                out.push(&name[start..i]);
            } else {
                // 后面是数字、下划线或结尾：整段大写由 `[A-Z]+(?![a-z])` 匹配
                out.push(&name[start..i]);
            }
        } else {
            i += 1;
        }
    }
    out
}

/// 精确等价于 `autopair.py` 中的 `SKIP`（单独处理 `Line(?!ar)` 负向前瞻）。
pub fn is_skip(name: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(concat!(
            r"(Shadow|Ripple|Border|Separator|Divider|scrollBar|Scroll|Glow|Selector|Overlay|",
            r"Gradient|Placeholder|Hint|Disabled|Inactive|Cursor|Selection|Highlight|Waveform|",
            r"Seekbar|Progress|Shimmer|Stroke|Dot|Mask|Fade|voipgroup_|groupCall|call[A-Z]|",
            r"calls_|mediaview|premium|Premium|statistic|wallet|code_|color_|chart|Chart|",
            r"stories_|gift|Gift|avatar_|intro|passport|Image|Empty)"
        ))
        .unwrap()
    });
    if re.is_match(name) {
        return true;
    }
    let mut search = name;
    while let Some(pos) = search.find("Line") {
        let after = &search[pos + 4..];
        if !after.starts_with("ar") {
            return true;
        }
        search = &search[pos + 1..];
    }
    false
}

pub fn desktop_pairs(names: &HashSet<String>) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for k in names {
        if !k.contains("Fg") || is_skip(k) {
            continue;
        }
        let Some((pre, post)) = k.split_once("Fg") else {
            continue;
        };
        let t = tokens(pre);
        let mut found = None;
        for n in (1..=t.len()).rev() {
            let base: String = t[..n].concat();
            let c1 = format!("{base}Bg{post}");
            let c2 = format!("{base}Bg");
            for cand in [c1, c2] {
                if names.contains(&cand) && cand != *k {
                    found = Some(cand);
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        if let Some(bg) = found {
            pairs.push((k.clone(), bg));
        }
    }
    pairs
}

fn is_android_fg(name: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(Text|Icon|Check|Title|Name|Fg|Counter.*Text|Phone|Subtitle|Search)$").unwrap()
    });
    re.is_match(name)
}

pub fn android_pairs(names: &HashSet<String>) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for k in names {
        if is_skip(k) || !is_android_fg(k) {
            continue;
        }
        let t = tokens(k);
        let mut found = None;
        if t.len() >= 2 {
            for n in (1..t.len()).rev() {
                let raw_base: String = t[..n].concat();
                let base = raw_base.trim_end_matches('_');
                for cand in [
                    format!("{base}Background"),
                    format!("{base}Bg"),
                    base.to_string(),
                ] {
                    if names.contains(&cand)
                        && cand != *k
                        && !is_android_fg(&cand)
                        && !is_skip(&cand)
                    {
                        found = Some(cand);
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
            }
        }
        if found.is_none() {
            let fallback = if k.starts_with("chat_in") {
                Some("chat_inBubble")
            } else if k.starts_with("chat_out") {
                Some("chat_outBubble")
            } else if k.starts_with("dialog") {
                Some("dialogBackground")
            } else if k.starts_with("actionBarDefault") {
                Some("actionBarDefault")
            } else if k.starts_with("windowBackgroundWhite")
                || k.starts_with("chats_")
                || k.starts_with("profile_")
                || k.starts_with("contacts_")
                || k.starts_with("groupcreate_")
            {
                Some("windowBackgroundWhite")
            } else {
                None
            };
            if let Some(fb) = fallback {
                found = Some(fb.to_string());
            }
        }
        if let Some(bg) = found {
            if names.contains(&bg) {
                pairs.push((k.clone(), bg));
            }
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_matches_python_regex_exactly() {
        assert_eq!(tokens("SDK21"), vec!["SDK", "21"]);
        assert_eq!(tokens("URLText"), vec!["URL", "Text"]);
        assert_eq!(tokens("ABc"), vec!["A", "Bc"]);
        assert_eq!(tokens("A2"), vec!["A2"]);
        assert_eq!(
            tokens("chats_unreadCounterText"),
            vec!["chats", "_", "unread", "Counter", "Text"]
        );
        assert_eq!(
            tokens("windowSubTextFg"),
            vec!["window", "Sub", "Text", "Fg"]
        );
        assert_eq!(
            tokens("listSelectorSDK21"),
            vec!["list", "Selector", "SDK", "21"]
        );
    }

    #[test]
    fn skip_handles_line_negative_lookahead() {
        assert!(is_skip("chat_topPanelLine"));
        assert!(!is_skip("chat_LinearBar"));
        assert!(is_skip("LinearLine"));
    }
}
