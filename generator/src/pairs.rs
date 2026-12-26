//! 对比度要求表：哪个颜色画在哪个底色上，至少要多清楚。
//!
//! 每一条都是在客户端源码里核实过的真实组合（Telegram Android 13.4.6、Telegram Desktop、
//! Telegram-iOS），不是按键名猜的。改配色时只要 `tg-theme check` 通过，这些地方就不会看不清。
//!
//! 写法：
//! - 背景可以有好几层，上层写在前面：`"a/b"` 表示半透明的 a 叠在 b 上。
//! - `@out` 是自己气泡的整条渐变，`@wall` 是壁纸的几个颜色，都按最差的那一点算。
//! - `#ffffff` 这样的字面值，是客户端写死、主题改不了的颜色。

use crate::color::{contrast_f, over_rgba_f, parse_hex_rgb, RgbF, Rgba};

/// (前景, 背景, 最低对比度)
pub type Pair = (&'static str, &'static str, f64);

/// 正文、标题、按钮文字。
const TEXT: f64 = 4.5;
/// 图标、大号字、示意图。
const ICON: f64 = 3.0;
/// 彩色底上的粗体短文字（红、绿按钮和角标），底色再深就认不出是红还是绿了。
const LABEL: f64 = 3.9;
/// 客户端里同一个颜色既当文字、又当压白字的按钮底色，只能取两头都看得清的中间值。
const SHARED: f64 = 3.6;
/// 不是文字，只要能和背景分开：进度条轨道、分割线、底块。
const VISIBLE: f64 = 1.15;

pub const ANDROID: &[Pair] = &[
    // 聊天列表
    ("chats_name", "windowBackgroundWhite", TEXT),
    ("chats_message", "windowBackgroundWhite", TEXT),
    ("chats_nameMessage", "windowBackgroundWhite", TEXT),
    ("chats_date", "windowBackgroundWhite", TEXT),
    ("chats_draft", "windowBackgroundWhite", TEXT),
    ("chats_secretName", "windowBackgroundWhite", TEXT),
    ("telegram_color_text", "windowBackgroundWhite", TEXT),
    ("telegram_color_dialogsLogo", "windowBackgroundWhite", ICON),
    ("chats_muteIcon", "windowBackgroundWhite", ICON),
    ("chats_actionIcon", "chats_actionBackground", ICON),
    // 右下角的「新建」按钮（FragmentFloatingButton）和底栏图标上的未读数（GlassTabView）
    ("chats_actionIcon", "featuredStickers_addButton", ICON),
    ("#ffffff", "telegram_color", TEXT),
    // 文件夹和标签页的未读数，数字用背景色画，像是镂空的（FilterTabsView、ViewPagerFixed、MainTabsActivity）
    ("actionBarDefault", "chats_tabUnreadActiveBackground", LABEL),
    (
        "actionBarDefault",
        "chats_tabUnreadUnactiveBackground",
        TEXT,
    ),
    ("actionBarDefault", "featuredStickers_addButton", LABEL),
    (
        "windowBackgroundWhite",
        "chats_tabUnreadActiveBackground",
        LABEL,
    ),
    (
        "windowBackgroundWhite",
        "chats_tabUnreadUnactiveBackground",
        TEXT,
    ),
    ("windowBackgroundWhite", "featuredStickers_unread", LABEL),
    ("glass_tabSelectedText", "glass_targetMainTabs", TEXT),
    ("glass_tabUnselected", "glass_targetMainTabs", TEXT),
    // 下拉归档时露出的整条底色，字写死为白色（PullForegroundDrawable）
    ("#ffffff", "chats_archivePullDownBackground", ICON),
    ("#ffffff", "chats_archivePullDownBackgroundActive", ICON),
    // 只当底色用的强调色，上面是白字
    ("chats_unreadCounterText", "chats_unreadCounter", TEXT),
    ("chats_unreadCounterText", "chats_unreadCounterMuted", LABEL),
    ("topics_unreadCounter", "windowBackgroundWhite", ICON),
    (
        "chat_goDownButtonCounter",
        "chat_goDownButtonCounterBackground",
        TEXT,
    ),
    ("windowBackgroundCheckText", "windowBackgroundChecked", TEXT),
    (
        "windowBackgroundCheckText",
        "windowBackgroundUnchecked",
        TEXT,
    ),
    ("returnToCallText", "returnToCallBackground", TEXT),
    ("returnToCallText", "returnToCallMutedBackground", TEXT),
    ("contacts_inviteText", "contacts_inviteBackground", TEXT),
    ("dialogFloatingIcon", "dialogFloatingButton", TEXT),
    (
        "passport_authorizeText",
        "passport_authorizeBackground",
        TEXT,
    ),
    ("picker_badgeText", "picker_badge", TEXT),
    (
        "chat_attachCheckBoxCheck",
        "chat_attachCheckBoxBackground",
        TEXT,
    ),
    // 主按钮：featuredStickers_addButton 在 39 处当按钮底色，又在 20 多处当文字
    (
        "featuredStickers_buttonText",
        "featuredStickers_addButton",
        SHARED,
    ),
    (
        "featuredStickers_addButton",
        "windowBackgroundWhite",
        SHARED,
    ),
    ("featuredStickers_addButton", "windowBackgroundGray", SHARED),
    ("featuredStickers_addButton", "dialogBackground", SHARED),
    ("dialogRoundCheckBoxCheck", "dialogRoundCheckBox", SHARED),
    // chat_attach*Background 名字是附件菜单，实际是状态色底：Audio =「终止会话」「删除链接」按钮
    // （SessionBottomSheet、LinkActionView），其余是邀请链接的有效 / 快到期状态（ManageLinksActivity）
    (
        "featuredStickers_buttonText",
        "chat_attachAudioBackground",
        4.4,
    ),
    ("#ffffff", "chat_attachLocationBackground", SHARED),
    ("#ffffff", "chat_attachPollBackground", SHARED),
    ("chat_attachIcon", "chat_attachGalleryBackground", ICON),
    ("chat_attachIcon", "chat_attachContactBackground", ICON),
    // 红底按钮（转让所有权、撤销直播链接）、底栏的出错角标，以及列表和气泡里未接来电的箭头
    ("featuredStickers_buttonText", "fill_RedNormal", LABEL),
    ("fill_RedNormal", "windowBackgroundWhite", ICON),
    ("fill_RedNormal", "chat_inBubble", ICON),
    // 网页授权里的「拒绝」按钮：同一个红还要当弹窗上的文字，压白字只能到这里
    ("featuredStickers_buttonText", "text_RedRegular", ICON),
    // 登录页的白字按钮，同一个颜色又当「编辑」「确认」的文字
    ("#ffffff", "changephoneinfo_image2", SHARED),
    ("changephoneinfo_image2", "windowBackgroundWhite", SHARED),
    // 标题栏和设置
    ("actionBarDefaultTitle", "actionBarDefault", TEXT),
    ("actionBarDefaultIcon", "actionBarDefault", ICON),
    (
        "actionBarDefaultArchivedTitle",
        "actionBarDefaultArchived",
        TEXT,
    ),
    (
        "actionBarDefaultArchivedIcon",
        "actionBarDefaultArchived",
        ICON,
    ),
    (
        "actionBarActionModeDefaultIcon",
        "actionBarActionModeDefault",
        ICON,
    ),
    (
        "actionBarDefaultSubmenuItem",
        "actionBarDefaultSubmenuBackground",
        TEXT,
    ),
    (
        "windowBackgroundWhiteBlackText",
        "windowBackgroundWhite",
        TEXT,
    ),
    (
        "windowBackgroundWhiteBlackText",
        "windowBackgroundGray",
        TEXT,
    ),
    (
        "windowBackgroundWhiteGrayText",
        "windowBackgroundWhite",
        TEXT,
    ),
    (
        "windowBackgroundWhiteGrayText2",
        "windowBackgroundWhite",
        TEXT,
    ),
    (
        "windowBackgroundWhiteGrayText4",
        "windowBackgroundGray",
        TEXT,
    ),
    (
        "windowBackgroundWhiteHintText",
        "windowBackgroundWhite",
        TEXT,
    ),
    (
        "windowBackgroundWhiteLinkText",
        "windowBackgroundWhite",
        TEXT,
    ),
    (
        "windowBackgroundWhiteLinkText",
        "windowBackgroundGray",
        TEXT,
    ),
    (
        "windowBackgroundWhiteBlueHeader",
        "windowBackgroundWhite",
        TEXT,
    ),
    (
        "windowBackgroundWhiteBlueText4",
        "windowBackgroundWhite",
        TEXT,
    ),
    ("windowBackgroundWhiteBlueText4", "dialogBackground", TEXT),
    ("key_graySectionText", "graySection", TEXT),
    ("radioBackground", "windowBackgroundWhite", ICON),
    ("checkboxSquareUnchecked", "windowBackgroundWhite", ICON),
    ("switchTrack", "windowBackgroundWhite", 2.6),
    ("switchTrackChecked", "windowBackgroundWhite", ICON),
    // 红字和绿字：删除、退出登录、"用户名可用"
    ("text_RedRegular", "windowBackgroundWhite", TEXT),
    ("text_RedRegular", "windowBackgroundGray", TEXT),
    ("text_RedRegular", "dialogBackground", TEXT),
    ("text_RedBold", "windowBackgroundWhite", TEXT),
    ("text_RedBold", "dialogBackground", TEXT),
    ("text_RedBold", "voipgroup_dialogBackground", ICON),
    (
        "windowBackgroundWhiteGreenText",
        "windowBackgroundWhite",
        TEXT,
    ),
    (
        "windowBackgroundWhiteGreenText2",
        "windowBackgroundWhite",
        TEXT,
    ),
    // color_* 既是金额和状态文字，又是标签底色
    ("color_green", "windowBackgroundWhite", SHARED),
    ("color_red", "windowBackgroundWhite", SHARED),
    ("color_yellow", "windowBackgroundWhite", SHARED),
    ("#ffffff", "color_green", SHARED),
    ("#ffffff", "color_red", SHARED),
    ("#ffffff", "color_yellow", SHARED),
    ("#ffffff", "color_orange", SHARED),
    ("#ffffff", "color_blue", SHARED),
    ("#ffffff", "color_lightblue", SHARED),
    ("#ffffff", "color_purple", SHARED),
    ("#ffffff", "color_cyan", SHARED),
    // 「存储空间」「流量统计」的环形图压着白字，统计折线画在列表上
    ("#ffffff", "statisticChartLine_blue", SHARED),
    ("#ffffff", "statisticChartLine_green", SHARED),
    ("#ffffff", "statisticChartLine_red", SHARED),
    ("#ffffff", "statisticChartLine_lightblue", SHARED),
    ("#ffffff", "statisticChartLine_lightgreen", SHARED),
    ("#ffffff", "statisticChartLine_golden", SHARED),
    ("#ffffff", "statisticChartLine_orange", SHARED),
    ("#ffffff", "statisticChartLine_purple", SHARED),
    ("#ffffff", "statisticChartLine_cyan", SHARED),
    (
        "statisticChartLine_lightblue",
        "windowBackgroundWhite",
        ICON,
    ),
    ("statisticChartLine_indigo", "windowBackgroundWhite", ICON),
    ("statisticChartLineEmpty", "windowBackgroundWhite", 1.1),
    ("statisticChartSignature", "windowBackgroundWhite", TEXT),
    // Premium 页和订阅按钮：白字压在渐变上
    (
        "premiumGradientBackgroundOverlay",
        "premiumGradientBackground1",
        TEXT,
    ),
    (
        "premiumGradientBackgroundOverlay",
        "premiumGradientBackground2",
        TEXT,
    ),
    (
        "premiumGradientBackgroundOverlay",
        "premiumGradientBackground3",
        TEXT,
    ),
    (
        "premiumGradientBackgroundOverlay",
        "premiumGradientBackground4",
        TEXT,
    ),
    ("premiumStarGradient2", "premiumGradientBackground1", ICON),
    ("#ffffff", "premiumGradient0", TEXT),
    ("#ffffff", "premiumGradient1", TEXT),
    ("#ffffff", "premiumGradient2", TEXT),
    ("#ffffff", "premiumGradient3", TEXT),
    ("#ffffff", "premiumGradient4", TEXT),
    ("#ffffff", "gift_ribbon", TEXT),
    ("#ffffff", "gift_ribbon_soldout", 4.4),
    // 弹窗
    ("dialogTextBlack", "dialogBackground", TEXT),
    ("dialogTextGray", "dialogBackground", TEXT),
    ("dialogTextGray3", "dialogBackground", TEXT),
    ("dialogTextHint", "dialogBackground", TEXT),
    ("dialogTextBlue", "dialogBackground", TEXT),
    ("dialogTextBlue2", "dialogBackground", TEXT),
    ("dialogTextLink", "dialogBackground", TEXT),
    ("dialogRadioBackground", "dialogBackground", ICON),
    ("dialogCheckboxSquareUnchecked", "dialogBackground", ICON),
    ("dialogEmptyImage", "dialogBackground", ICON),
    ("buttonNeutral", "dialogBackground", VISIBLE),
    ("dialogTextBlack", "buttonNeutral", TEXT),
    // 抽奖结果的提示条（BoostDialogs）
    ("dialogTextBlack", "profile_actionPressedBackground", TEXT),
    ("dialogSearchText", "dialogSearchBackground", TEXT),
    ("dialogSearchHint", "dialogSearchBackground", TEXT),
    ("dialogSearchIcon", "dialogSearchBackground", ICON),
    // 弹窗里的明细表格（TableView），深色主题的表头是半透明的
    (
        "windowBackgroundWhiteBlackText",
        "table_background/dialogBackground",
        TEXT,
    ),
    (
        "windowBackgroundWhiteGrayText",
        "table_background/dialogBackground",
        TEXT,
    ),
    (
        "windowBackgroundWhiteLinkText",
        "table_background/dialogBackground",
        TEXT,
    ),
    // 已选成员的胶囊，小叉画在默认头像的颜色上（GroupCreateSpan）
    ("groupcreate_spanText", "groupcreate_spanBackground", TEXT),
    ("groupcreate_spanDelete", "avatar_backgroundRed", ICON),
    ("groupcreate_spanDelete", "avatar_backgroundOrange", ICON),
    ("groupcreate_spanDelete", "avatar_backgroundViolet", ICON),
    ("groupcreate_spanDelete", "avatar_backgroundGreen", ICON),
    ("groupcreate_spanDelete", "avatar_backgroundCyan", ICON),
    ("groupcreate_spanDelete", "avatar_backgroundBlue", ICON),
    ("groupcreate_spanDelete", "avatar_backgroundPink", ICON),
    // 发送位置
    (
        "location_sendLocationIcon",
        "location_sendLocationBackground",
        ICON,
    ),
    (
        "location_sendLiveLocationIcon",
        "location_sendLiveLocationBackground",
        ICON,
    ),
    ("location_sendLocationText", "dialogBackground", TEXT),
    ("location_sendLiveLocationText", "dialogBackground", TEXT),
    ("location_actionIcon", "location_actionBackground", ICON),
    (
        "location_actionActiveIcon",
        "location_actionBackground",
        ICON,
    ),
    ("player_time", "player_background", TEXT),
    ("player_progressBackground", "player_background", VISIBLE),
    ("undo_infoColor", "undo_background", TEXT),
    ("undo_cancelColor", "undo_background", TEXT),
    // 收到的消息
    ("chat_messageTextIn", "chat_inBubble", TEXT),
    ("chat_messageLinkIn", "chat_inBubble", TEXT),
    ("chat_inTimeText", "chat_inBubble", TEXT),
    ("chat_inFileNameText", "chat_inBubble", TEXT),
    ("chat_inFileInfoText", "chat_inBubble", TEXT),
    ("chat_inReplyNameText", "chat_inBubble", TEXT),
    ("chat_inInstant", "chat_inBubble", TEXT),
    ("chat_inCodeBackground", "chat_inBubble", ICON),
    ("chat_inMediaIcon", "chat_inLoader", ICON),
    ("chat_inAudioSeekbar", "chat_inBubble", VISIBLE),
    ("chat_inVoiceSeekbar", "chat_inBubble", VISIBLE),
    ("chat_inPollCorrectAnswer", "chat_inBubble", ICON),
    ("chat_inPollWrongAnswer", "chat_inBubble", ICON),
    (
        "chat_inReactionButtonTextSelected",
        "chat_inReactionButtonBackground",
        SHARED,
    ),
    // 自己的消息
    ("chat_messageTextOut", "@out", TEXT),
    ("chat_messageLinkOut", "@out", TEXT),
    ("chat_outTimeText", "@out", TEXT),
    ("chat_outFileNameText", "@out", TEXT),
    ("chat_outFileInfoText", "@out", TEXT),
    ("chat_outReplyNameText", "@out", TEXT),
    ("chat_outSentCheck", "@out", ICON),
    ("chat_outMediaIcon", "chat_outLoader", ICON),
    ("chat_msgIvButtonDangerOutText", "@out", 4.0),
    ("chat_msgIvButtonSuccessOutText", "@out", 4.0),
    ("chat_outPollCorrectAnswer", "@out", ICON),
    ("chat_outPollWrongAnswer", "@out", ICON),
    // 日期条和系统消息
    ("chat_serviceText", "chat_serviceBackground/@wall", ICON),
    // 输入栏和表情面板
    ("chat_messagePanelText", "chat_messagePanelBackground", TEXT),
    ("chat_messagePanelHint", "chat_messagePanelBackground", TEXT),
    (
        "chat_messagePanelIcons",
        "chat_messagePanelBackground",
        ICON,
    ),
    (
        "chat_emojiPanelBackspace",
        "chat_emojiPanelBackground",
        ICON,
    ),
    (
        "chat_emojiBottomPanelIcon",
        "chat_emojiPanelBackground",
        ICON,
    ),
    (
        "chat_emojiPanelEmptyText",
        "chat_emojiPanelBackground",
        TEXT,
    ),
    ("chat_emojiSearchIcon", "chat_emojiSearchBackground", TEXT),
    ("chat_gifSaveHintText", "chat_gifSaveHintBackground", TEXT),
    // 发送按钮、机器人菜单按钮和日历里选中的日期
    (
        "chat_messagePanelVoicePressed",
        "chat_messagePanelSend",
        ICON,
    ),
    (
        "chat_messagePanelVoicePressed",
        "chat_messagePanelVoiceBackground",
        ICON,
    ),
    (
        "chat_messagePanelVoiceDuration",
        "chat_messagePanelVoiceBackground",
        TEXT,
    ),
    ("#ffffff", "chat_messagePanelVoiceBackground", TEXT),
    // 录音：计时、「取消」、锁，以及录完后的试听条（RecordedAudioPlayerView）
    ("chat_recordTime", "chat_messagePanelBackground", TEXT),
    (
        "chat_recordVoiceCancel",
        "chat_messagePanelBackground",
        TEXT,
    ),
    (
        "glass_defaultIcon",
        "key_chat_messagePanelVoiceLockBackground",
        ICON,
    ),
    (
        "chat_recordedVoiceProgressInner",
        "chat_recordedVoiceBackground",
        ICON,
    ),
    (
        "chat_recordedVoiceProgressInner",
        "chat_recordedVoiceDarkerBackground",
        TEXT,
    ),
    (
        "chat_recordedVoicePlayPause",
        "chat_recordedVoiceDarkerBackground",
        ICON,
    ),
    (
        "chat_recordedVoiceProgress",
        "chat_recordedVoiceBackground",
        VISIBLE,
    ),
    (
        "chat_recordedVoiceDarkerBackground",
        "chat_recordedVoiceBackground",
        VISIBLE,
    ),
    ("#ffffff", "inappPlayerPlayPause", ICON),
    // 永远深色的语音聊天和图片查看器
    ("dialogFloatingIcon", "chat_editMediaButton", ICON),
    ("voipgroup_nameText", "voipgroup_listViewBackground", TEXT),
    (
        "voipgroup_actionBarItems",
        "voipgroup_dialogBackground",
        TEXT,
    ),
    ("#ffffff", "voipgroup_topPanelGreen1", 3.3),
    ("#ffffff", "voipgroup_topPanelGreen2", 3.3),
    ("#ffffff", "voipgroup_topPanelBlue1", 3.3),
    ("#ffffff", "voipgroup_topPanelBlue2", 3.3),
    ("#ffffff", "voipgroup_topPanelGray", 3.3),
    ("#ffffff", "stories_circle_live1", SHARED),
    ("#ffffff", "stories_circle_live2", SHARED),
    ("chat_editMediaButton", "voipgroup_dialogBackground", ICON),
    // 紧凑模式：没有气泡，收到的消息直接画在纯色背景上
    ("chat_messageTextIn", "chat_compact_background", TEXT),
    ("chat_messageLinkIn", "chat_compact_background", TEXT),
    ("chat_compact_inTimeText", "chat_compact_background", TEXT),
    (
        "chat_compact_inAudioDuration",
        "chat_compact_background",
        TEXT,
    ),
    ("chat_compact_replyText", "chat_compact_background", TEXT),
    ("chat_compact_spokenWord", "chat_compact_background", TEXT),
    (
        "chat_compact_pullingDownText",
        "chat_compact_background",
        TEXT,
    ),
    ("chat_compact_inWaveform", "chat_compact_background", ICON),
    (
        "chat_compact_inTranscribeButton",
        "chat_compact_background",
        ICON,
    ),
    ("chat_compact_progress", "chat_compact_background", ICON),
    (
        "chat_compact_inWaveformBackground",
        "chat_compact_background",
        VISIBLE,
    ),
    ("chat_inAudioSeekbar", "chat_compact_background", VISIBLE),
    ("chat_inVoiceSeekbar", "chat_compact_background", VISIBLE),
    ("chat_inDivider", "chat_compact_background", VISIBLE),
    (
        "chat_inArticleCodeBackground",
        "chat_compact_background",
        1.1,
    ),
    (
        "chat_compact_actionText",
        "chat_compact_actionBackground/chat_compact_background",
        TEXT,
    ),
    (
        "chat_compact_actionIcon",
        "chat_compact_actionBackground/chat_compact_background",
        ICON,
    ),
    (
        "chat_compact_sideButtonIcon",
        "chat_compact_actionBackground/chat_compact_background",
        ICON,
    ),
    (
        "chat_compact_botButtonText",
        "chat_compact_actionBackground/chat_compact_background",
        TEXT,
    ),
    (
        "chat_compact_topicSeparatorText",
        "chat_compact_actionBackground/chat_compact_background",
        TEXT,
    ),
    (
        "chat_compact_topicEmptyText",
        "chat_compact_actionBackground/chat_compact_background",
        TEXT,
    ),
    (
        "chat_compact_reactionText",
        "chat_compact_reactionBackground/chat_compact_background",
        TEXT,
    ),
    (
        "chat_compact_reactionTextSelected",
        "chat_compact_reactionBackgroundSelected",
        TEXT,
    ),
    ("chat_messageTextOut", "chat_compact_outBackground", TEXT),
    ("chat_messageLinkOut", "chat_compact_outBackground", TEXT),
    (
        "chat_compact_outTimeText",
        "chat_compact_outBackground",
        TEXT,
    ),
    (
        "chat_compact_outSecondaryText",
        "chat_compact_outBackground",
        TEXT,
    ),
    ("chat_compact_outAccent", "chat_compact_outBackground", TEXT),
    (
        "chat_compact_outReplyText",
        "chat_compact_outBackground",
        TEXT,
    ),
    ("chat_compact_outCheck", "chat_compact_outBackground", ICON),
    (
        "chat_compact_outAccentFill",
        "chat_compact_outBackground",
        ICON,
    ),
    (
        "chat_compact_outTranscribeButton",
        "chat_compact_outBackground",
        ICON,
    ),
    (
        "chat_compact_outAccentIcon",
        "chat_compact_outAccentFill",
        ICON,
    ),
    (
        "chat_compact_outAccentLight",
        "chat_compact_outBackground",
        VISIBLE,
    ),
];

/// 群里按人分配的名字颜色，会出现在气泡、列表和紧凑模式背景上。
pub const ANDROID_NAME_COLORS: &[&str] =
    &["Red", "Orange", "Violet", "Green", "Cyan", "Blue", "Pink"];
pub const ANDROID_NAME_BGS: &[&str] = &[
    "chat_inBubble",
    "windowBackgroundWhite",
    "chat_compact_background",
];

/// 必须同色（只比 RGB，不管透明度）的键，否则会露出接缝。
pub const ANDROID_SAME: &[(&str, &str)] = &[
    // 紧凑模式顶部和底部的渐隐要融进背景
    ("chat_compact_fadeEdge", "chat_compact_background"),
    ("chat_compact_fadeMiddle", "chat_compact_background"),
];

pub const DESKTOP: &[Pair] = &[
    // 窗口、弹窗、设置
    ("windowFg", "windowBg", TEXT),
    ("windowSubTextFg", "windowBg", TEXT),
    ("windowBoldFg", "windowBg", TEXT),
    ("windowActiveTextFg", "windowBg", TEXT),
    ("boxTextFg", "boxBg", TEXT),
    ("boxTextFgGood", "boxBg", TEXT),
    ("boxTextFgError", "boxBg", TEXT),
    ("placeholderFg", "windowBg", TEXT),
    ("searchedTextMatchFg", "searchedTextMatchBg", TEXT),
    ("settingsIconFg", "settingsIconBg1", ICON),
    ("settingsIconFg", "settingsIconBg2", ICON),
    ("settingsIconFg", "settingsIconBg3", ICON),
    ("settingsIconFg", "settingsIconBg4", ICON),
    ("settingsIconFg", "settingsIconBg5", ICON),
    ("settingsIconFg", "settingsIconBg6", ICON),
    ("settingsIconFg", "settingsIconBg8", ICON),
    ("settingsIconFg", "settingsIconBgArchive", ICON),
    // 按钮
    ("activeButtonFg", "activeButtonBg", TEXT),
    ("activeButtonFgOver", "activeButtonBgOver", TEXT),
    ("activeButtonSecondaryFg", "activeButtonBg", SHARED),
    ("lightButtonFg", "boxBg", TEXT),
    ("attentionButtonFg", "boxBg", TEXT),
    ("attentionButtonFgOver", "attentionButtonBgOver/boxBg", 4.0),
    // 机器人的彩色按钮，字写死为白色（bot_keyboard.cpp、history_view_element.cpp）
    ("#ffffff", "botKbPrimaryBg", TEXT),
    ("#ffffff", "botKbDangerBg", 4.4),
    ("#ffffff", "botKbSuccessBg", LABEL),
    ("#ffffff", "botKbInlinePrimaryBg", TEXT),
    ("#ffffff", "botKbInlineDangerBg", 4.4),
    ("#ffffff", "botKbInlineSuccessBg", LABEL),
    ("premiumButtonFg", "premiumButtonBg1", TEXT),
    ("premiumButtonFg", "premiumButtonBg2", TEXT),
    ("premiumButtonFg", "premiumButtonBg3", TEXT),
    // 窗口顶部「系统版本太旧」的提示条
    ("outdatedFg", "outdateSoonBg", TEXT),
    ("outdatedFg", "outdatedBg", TEXT),
    // 统计折线
    ("statisticsChartLineBlue", "windowBg", ICON),
    ("statisticsChartLineGreen", "windowBg", ICON),
    ("statisticsChartLineRed", "windowBg", ICON),
    ("statisticsChartLineGolden", "windowBg", ICON),
    ("statisticsChartLineLightblue", "windowBg", ICON),
    ("statisticsChartLineLightgreen", "windowBg", ICON),
    ("statisticsChartLineOrange", "windowBg", ICON),
    ("statisticsChartLineIndigo", "windowBg", ICON),
    ("statisticsChartLinePurple", "windowBg", ICON),
    ("statisticsChartLineCyan", "windowBg", ICON),
    // 聊天列表和文件夹栏
    ("dialogsNameFg", "dialogsBg", TEXT),
    ("dialogsTextFg", "dialogsBg", TEXT),
    ("dialogsDateFg", "dialogsBg", TEXT),
    ("dialogsDraftFg", "dialogsBg", TEXT),
    ("dialogsNameFgActive", "dialogsBgActive", TEXT),
    ("dialogsTextFgActive", "dialogsBgActive", TEXT),
    ("dialogsUnreadFg", "dialogsUnreadBg", TEXT),
    ("dialogsUnreadFg", "dialogsUnreadBgMuted", LABEL),
    ("sideBarTextFg", "sideBarBg", TEXT),
    ("sideBarBadgeFg", "sideBarBadgeBg", TEXT),
    ("trayCounterFg", "trayCounterBg", 4.4),
    // 消息
    ("historyTextInFg", "msgInBg", TEXT),
    ("historyLinkInFg", "msgInBg", TEXT),
    ("msgInDateFg", "msgInBg", TEXT),
    ("historyTextOutFg", "msgOutBg", TEXT),
    ("historyLinkOutFg", "msgOutBg", TEXT),
    ("msgOutDateFg", "msgOutBg", TEXT),
    ("msgServiceFg", "msgServiceBg", ICON),
    ("historyComposeAreaFg", "historyComposeAreaBg", TEXT),
    ("historyComposeAreaFgService", "historyComposeAreaBg", TEXT),
    // 文件类型色块上的白色扩展名（overviewFileExtFg = windowFgActive）
    ("windowFgActive", "msgFile1Bg", SHARED),
    ("windowFgActive", "msgFile2Bg", SHARED),
    ("windowFgActive", "msgFile3Bg", SHARED),
    ("windowFgActive", "msgFile4Bg", SHARED),
    // 窗口标题栏按钮
    ("titleButtonFg", "titleButtonBg", ICON),
    ("titleButtonFgActive", "titleButtonBgActive", ICON),
    ("titleButtonFgOver", "titleButtonBgOver", ICON),
    ("titleButtonCloseFgOver", "titleButtonCloseBgOver", ICON),
    // 通话
    ("callIconFg", "callAnswerBg", ICON),
    ("callIconFg", "callHangupBg", ICON),
];

pub const IOS: &[Pair] = &[
    // 密码锁：标题、数字和按钮文字写死为白色（PasscodeEntryControllerNode），浅色主题也得用深底
    ("#ffffff", "passcode.bg.top", TEXT),
    ("#ffffff", "passcode.bg.bottom", TEXT),
    ("#ffffff", "passcode.button", ICON),
    // 导航栏、标签栏、搜索
    (
        "root.navBar.primaryText",
        "root.navBar.opaqueBackground",
        TEXT,
    ),
    (
        "root.navBar.accentText",
        "root.navBar.opaqueBackground",
        TEXT,
    ),
    ("root.navBar.badgeText", "root.navBar.badgeFill", TEXT),
    (
        "root.tabBar.text",
        "root.tabBar.background/chatList.bg",
        TEXT,
    ),
    (
        "root.tabBar.selectedText",
        "root.tabBar.background/chatList.bg",
        TEXT,
    ),
    ("root.tabBar.badgeText", "root.tabBar.badgeBackground", TEXT),
    ("root.searchBar.inputText", "root.searchBar.inputFill", TEXT),
    // 聊天列表
    ("chatList.title", "chatList.itemBg", TEXT),
    ("chatList.messageText", "chatList.itemBg", TEXT),
    ("chatList.dateText", "chatList.itemBg", TEXT),
    ("chatList.messageDraftText", "chatList.itemBg", TEXT),
    ("chatList.secretTitle", "chatList.itemBg", TEXT),
    ("chatList.muteIcon", "chatList.itemBg", ICON),
    ("chatList.title", "chatList.itemSelectedBg", TEXT),
    (
        "chatList.unreadBadgeActiveText",
        "chatList.unreadBadgeActiveBg",
        TEXT,
    ),
    (
        "chatList.unreadBadgeInactiveText",
        "chatList.unreadBadgeInactiveBg",
        LABEL,
    ),
    // 设置：卡片浮在底色上
    ("list.itemBlocksBg", "list.blocksBg", 1.1),
    ("list.primaryText", "list.itemBlocksBg", TEXT),
    ("list.secondaryText", "list.itemBlocksBg", TEXT),
    ("list.accent", "list.itemBlocksBg", TEXT),
    ("list.destructive", "list.itemBlocksBg", TEXT),
    ("list.destructive", "list.itemModalBlocksBg", TEXT),
    ("list.destructive", "list.plainBg", TEXT),
    ("list.freeText", "list.blocksBg", TEXT),
    ("list.freeTextSuccess", "list.blocksBg", TEXT),
    ("list.sectionHeaderText", "list.blocksBg", TEXT),
    ("list.check.stroke", "list.itemBlocksBg", ICON),
    // list.check.bg 同时是全局主按钮的底色
    ("list.check.fg", "list.check.bg", TEXT),
    (
        "list.paymentOption.activeForeground",
        "list.paymentOption.activeFill",
        TEXT,
    ),
    // 左右滑动列表露出的按钮
    (
        "list.disclosureActions.accent.fg",
        "list.disclosureActions.accent.bg",
        TEXT,
    ),
    (
        "list.disclosureActions.destructive.fg",
        "list.disclosureActions.destructive.bg",
        4.4,
    ),
    (
        "list.disclosureActions.constructive.fg",
        "list.disclosureActions.constructive.bg",
        SHARED,
    ),
    (
        "list.disclosureActions.warning.fg",
        "list.disclosureActions.warning.bg",
        SHARED,
    ),
    // 收到的消息
    (
        "chat.message.incoming.primaryText",
        "chat.message.incoming.bubble.withWp.bg",
        TEXT,
    ),
    (
        "chat.message.incoming.secondaryText",
        "chat.message.incoming.bubble.withWp.bg",
        TEXT,
    ),
    (
        "chat.message.incoming.linkText",
        "chat.message.incoming.bubble.withWp.bg",
        TEXT,
    ),
    (
        "chat.message.incoming.bubble.withWp.reactionActiveFg",
        "chat.message.incoming.bubble.withWp.reactionActiveBg",
        TEXT,
    ),
    // 自己的消息
    ("chat.message.outgoing.primaryText", "@out", TEXT),
    ("chat.message.outgoing.secondaryText", "@out", TEXT),
    ("chat.message.outgoing.linkText", "@out", TEXT),
    ("chat.message.outgoing.fileTitle", "@out", TEXT),
    ("chat.message.outgoing.polls.barPositive", "@out", ICON),
    ("chat.message.outgoing.polls.barNegative", "@out", ICON),
    (
        "chat.message.outgoing.bubble.withWp.reactionActiveFg",
        "chat.message.outgoing.bubble.withWp.reactionActiveBg",
        ICON,
    ),
    // 日期条和系统消息
    (
        "chat.serviceMessage.components.withCustomWp.primaryText",
        "chat.serviceMessage.components.withCustomWp.bg/@wall",
        ICON,
    ),
    // 输入栏、回到底部按钮
    (
        "chat.inputPanel.inputText_v2",
        "chat.inputPanel.inputBg",
        TEXT,
    ),
    (
        "chat.inputPanel.inputPlaceholder_v2",
        "chat.inputPanel.inputBg",
        TEXT,
    ),
    (
        "chat.inputPanel.actionControlFg",
        "chat.inputPanel.actionControlBg",
        SHARED,
    ),
    ("chat.historyNav.fg", "chat.historyNav.bg", ICON),
    ("chat.historyNav.badgeText", "chat.historyNav.badgeBg", TEXT),
    // 菜单和底部弹窗
    ("actionSheet.primaryText", "actionSheet.opaqueItemBg", TEXT),
    (
        "actionSheet.standardActionText",
        "actionSheet.opaqueItemBg",
        TEXT,
    ),
    (
        "actionSheet.destructiveActionText",
        "actionSheet.opaqueItemBg",
        TEXT,
    ),
    (
        "contextMenu.primary",
        "contextMenu.background/chatList.bg",
        TEXT,
    ),
    (
        "contextMenu.destructive",
        "contextMenu.background/chatList.bg",
        TEXT,
    ),
    ("contextMenu.badgeForeground", "contextMenu.badgeFill", TEXT),
];

/// 自己的气泡不描边：渐变气泡外面套一圈单色描边会显脏。
pub const IOS_CLEAR: &[&str] = &[
    "chat.message.outgoing.bubble.withWp.stroke",
    "chat.message.outgoing.bubble.withoutWp.stroke",
];

/// 前景在背景上的最低对比度；有键查不到时返回 `None`。
///
/// `lookup` 把一个名字变成颜色，`@out`、`@wall` 这样的一组会返回好几个。
pub fn worst_contrast(
    fg: &str,
    bg: &str,
    base: RgbF,
    lookup: &impl Fn(&str) -> Vec<Rgba>,
) -> Option<f64> {
    let resolve = |name: &str| match name.strip_prefix('#') {
        Some(hex) => {
            let [r, g, b] = parse_hex_rgb(hex);
            vec![[r, g, b, 255]]
        }
        None => lookup(name),
    };
    let mut under = vec![base];
    for layer in bg.rsplit('/') {
        let colors = resolve(layer);
        under = under
            .iter()
            .flat_map(|&u| colors.iter().map(move |&c| over_rgba_f(c, u)))
            .collect();
    }
    let fgs = resolve(fg);
    under
        .iter()
        .flat_map(|&u| fgs.iter().map(move |&c| contrast_f(over_rgba_f(c, u), u)))
        .min_by(f64::total_cmp)
}

/// 逐条检查，返回不达标的说明。
pub fn failures<'a>(
    pairs: impl IntoIterator<Item = (&'a str, &'a str, f64)>,
    base: RgbF,
    lookup: impl Fn(&str) -> Vec<Rgba>,
) -> Vec<String> {
    pairs
        .into_iter()
        .filter_map(
            |(fg, bg, need)| match worst_contrast(fg, bg, base, &lookup) {
                Some(r) if r >= need => None,
                Some(r) => Some(format!("{fg} on {bg} {r:.2} < {need}")),
                None => Some(format!("{fg} / {bg} missing")),
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: RgbF = [255.0; 3];

    fn lookup(name: &str) -> Vec<Rgba> {
        match name {
            "ink" => vec![[0, 0, 0, 255]],
            "veil" => vec![[0, 0, 0, 128]],
            "paper" => vec![[255, 255, 255, 255]],
            "@out" => vec![[255, 255, 255, 255], [118, 118, 118, 255]],
            _ => vec![],
        }
    }

    #[test]
    fn layers_are_composited_bottom_up() {
        let flat = worst_contrast("ink", "paper", WHITE, &lookup).unwrap();
        assert!((flat - 21.0).abs() < 1e-9);
        // 白底上盖一层半透明黑，黑字就没那么清楚了
        let veiled = worst_contrast("ink", "veil/paper", WHITE, &lookup).unwrap();
        assert!(veiled < 6.0 && veiled > 4.0, "{veiled}");
        // 顺序反过来，不透明的白盖在最上面，遮罩就不起作用
        let covered = worst_contrast("ink", "paper/veil", WHITE, &lookup).unwrap();
        assert!((covered - 21.0).abs() < 1e-9);
    }

    #[test]
    fn groups_use_their_worst_colour_and_literals_work() {
        let r = worst_contrast("#ffffff", "@out", WHITE, &lookup).unwrap();
        assert!((r - 1.0).abs() < 1e-9);
        let r = worst_contrast("ink", "@out", WHITE, &lookup).unwrap();
        assert!(r < 5.0, "{r}");
    }

    #[test]
    fn missing_keys_are_reported() {
        assert_eq!(worst_contrast("ink", "nope", WHITE, &lookup), None);
        assert_eq!(worst_contrast("nope", "paper", WHITE, &lookup), None);
        let bad = failures([("ink", "nope", 1.0), ("ink", "paper", 4.5)], WHITE, lookup);
        assert_eq!(bad, ["ink / nope missing"]);
    }

    #[test]
    fn tables_have_no_duplicates() {
        for table in [ANDROID, DESKTOP, IOS] {
            let mut seen = std::collections::HashSet::new();
            for &(fg, bg, need) in table {
                assert!(seen.insert((fg, bg)), "{fg} on {bg} is listed twice");
                assert!((1.0..=7.0).contains(&need), "{fg} on {bg}: {need}");
            }
        }
    }
}
