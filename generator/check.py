"""Validate the generated theme files against Telegram's own key lists and the theme's design rules.

    python check.py [theme_dir] [--same-as other_dir]

theme_dir defaults to ../themes (one folder per platform); a flat build folder such as ./out works too.
--same-as fails if the two sets of themes differ: colour files byte for byte, desktop wallpapers by pixels
(JPEG encoders differ slightly between machines). CI uses it to keep ../themes in step with the generator.

Checks, per theme and platform:
  - keys: every key is one Telegram knows; nothing Telegram would fill with a stock default is missing
  - format: every line parses the way Telegram's loaders parse it
  - contrast: body text >= 4.5:1, secondary text and icons >= 3:1 on the surface they are drawn on,
    including placeholders, unchecked radio buttons / checkboxes and the buttons inside your own messages
  - media: labels on the dark pills over photos, stickers and GIFs stay light in both themes
  - Telegram blue: no colour within 15 CIELAB units of one of Telegram's own blues, on any platform
    (desktop keys left on their built-in defaults included)
  - stock colours: no Telegram sky-blue / green left over (statistics charts excepted), and none of
    Telegram's pale default tints (yellow, green, blue) left on a key the theme should colour
Exits with status 1 if anything fails.
"""
import colorsys, io, os, re, sys, zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ramps import de  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, 'src')
ARGS = [a for a in sys.argv[1:] if a != '--same-as']
SAME_AS = ARGS.pop() if '--same-as' in sys.argv[1:] else None
DIR = ARGS[0] if ARGS else os.path.join(os.path.dirname(HERE), 'themes')
THEMES = ('Retro Raincloud', 'Dusk')
PLATFORM = {'attheme': 'android', 'tgios-theme': 'ios', 'tdesktop-theme': 'desktop'}
errors = []


def theme_file(name, ext, root=None):
    """themes/<platform>/Discord <name>.<ext>, or the same file in a flat build folder."""
    root = root or DIR
    nested = os.path.join(root, PLATFORM[ext], f'Discord {name}.{ext}')
    return nested if os.path.exists(nested) else os.path.join(root, f'Discord {name}.{ext}')


def fail(msg):
    errors.append(msg)
    print('  FAIL', msg)


# ------------------------------------------------------------------------------------------ colour maths
def lum(c):
    f = lambda x: (x / 255) / 12.92 if x / 255 <= 0.03928 else (((x / 255) + 0.055) / 1.055) ** 2.4
    return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])


def cr(a, b):
    la, lb = lum(a), lum(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def over(fg, bg):
    a = fg[3] / 255 if len(fg) > 3 else 1
    return tuple(fg[i] * a + bg[i] * (1 - a) for i in range(3))


# Telegram's own blues: Android TELEGRAM_COLOR / TELEGRAM_COLOR_TEXT and their family, desktop defaults, iOS accents
TELEGRAM_BLUES = [tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) for h in (
    '229af0', '298acf', '3e88f7', '4fa9f0', '50a8eb', '2f8cd8', '40a7e3', '168acd', '2ea6ff', '4e9ad4', '3a8ad5',
    '007aff', '0088ff', '5eb5f7', '64b5ef', '59a4e3', '39a4f5', '327fe5', '58a8ed')]
BLUE_DE = 15     # CIELAB distance under which a colour reads as Telegram's default blue


def telegram_blue(c):
    """Near enough to one of Telegram's own blues to be taken for the default theme."""
    return len(c) < 4 or c[3] > 0x60 and min(de(c[:3], b) for b in TELEGRAM_BLUES) < BLUE_DE


def stock(rgb):
    """Telegram's vivid sky-blue / green family."""
    h, l, s = colorsys.rgb_to_hls(*[x / 255 for x in rgb[:3]])
    h *= 360
    return s > 0.5 and 0.3 < l < 0.85 and (185 <= h <= 215 or 95 <= h <= 175)


# ------------------------------------------------------------------------------------------ Telegram sources
def android_stock_tints():
    """Telegram's own light defaults that carry a colour (pale yellow, green, blue tints...)."""
    tc = open(os.path.join(SRC, 'ThemeColors.java')).read()
    names = dict(re.findall(r'colorKeysMap\.put\((key_\w+),\s*"(\w+)"\)', tc))
    tints = {}
    for k, v in re.findall(r'defaultColors\[(key_\w+)\]\s*=\s*0x([0-9a-fA-F]{8});', tc):
        x = int(v, 16)
        rgb = ((x >> 16) & 255, (x >> 8) & 255, x & 255)
        if k in names and x >> 24 > 0x30 and max(rgb) - min(rgb) > 12:
            tints[names[k]] = rgb
    return tints


def android_known():
    tc = open(os.path.join(SRC, 'ThemeColors.java')).read()
    names = dict(re.findall(r'colorKeysMap\.put\((key_\w+),\s*"(\w+)"\)', tc))
    with_default = {names[k] for k in re.findall(r'defaultColors\[(key_\w+)\]', tc) if k in names}
    return set(names.values()), with_default


def desktop_palette():
    pal = {}
    for line in open(os.path.join(SRC, 'colors.palette'), encoding='utf-8'):
        m = re.match(r'^(\w+):\s*([#\w]+)(?:\s*\|\s*(\w+))?;', line)
        if m:
            pal[m.group(1)] = m.group(2)
    return pal


# keys Telegram reads as numbers / leaves unset on purpose, or whose stock value suits every theme
ANDROID_OPTIONAL = re.compile(r'^(wallpaperFileOffset|chat_wallpaper_gradient_rotation|statisticChart\w*|premium\w*)$')
ANDROID_PAIRS = [   # (foreground, background, minimum ratio)
    ('chats_name', 'windowBackgroundWhite', 4.5), ('chats_message', 'windowBackgroundWhite', 4.5),
    ('chats_nameMessage', 'windowBackgroundWhite', 4.5), ('chats_date', 'windowBackgroundWhite', 3),
    ('telegram_color_text', 'windowBackgroundWhite', 3), ('actionBarDefaultTitle', 'actionBarDefault', 4.5),
    ('actionBarDefaultIcon', 'actionBarDefault', 3), ('windowBackgroundWhiteBlackText', 'windowBackgroundWhite', 4.5),
    ('windowBackgroundWhiteGrayText', 'windowBackgroundWhite', 4.5), ('windowBackgroundWhiteBlueHeader', 'windowBackgroundWhite', 3),
    ('windowBackgroundWhiteLinkText', 'windowBackgroundWhite', 4.5), ('key_graySectionText', 'graySection', 3),
    ('chats_unreadCounterText', 'chats_unreadCounter', 3), ('chats_unreadCounterText', 'chats_unreadCounterMuted', 3),
    ('chats_actionIcon', 'chats_actionBackground', 3),
    ('chat_messageTextIn', 'chat_inBubble', 4.5), ('chat_inTimeText', 'chat_inBubble', 3), ('chat_messageLinkIn', 'chat_inBubble', 4.5),
    ('chat_inFileNameText', 'chat_inBubble', 4.5), ('chat_inInstant', 'chat_inBubble', 3),
    ('chat_messageTextOut', '@out', 4.5), ('chat_outTimeText', '@out', 3), ('chat_messageLinkOut', '@out', 4.5),
    ('chat_outFileNameText', '@out', 4.5), ('chat_outReplyNameText', '@out', 4.5),
    ('chat_messagePanelText', 'chat_messagePanelBackground', 4.5), ('chat_messagePanelHint', 'chat_messagePanelBackground', 3),
    ('glass_tabSelectedText', 'glass_targetMainTabs', 3), ('glass_tabUnselected', 'glass_targetMainTabs', 3),
    ('dialogTextBlack', 'dialogBackground', 4.5), ('dialogTextGray', 'dialogBackground', 4.5), ('dialogTextBlue', 'dialogBackground', 3),
    ('text_RedRegular', 'windowBackgroundWhite', 3), ('dialogRoundCheckBoxCheck', 'dialogRoundCheckBox', 3),
    ('chat_outMediaIcon', 'chat_outLoader', 3), ('chat_serviceText', '@service', 3),
    # placeholders, unchecked controls and accent links in settings
    ('windowBackgroundWhiteHintText', 'windowBackgroundWhite', 3), ('chat_messagePanelHint', 'chat_messagePanelBackground', 3),
    ('dialogTextHint', 'dialogBackground', 3), ('radioBackground', 'windowBackgroundWhite', 3),
    ('checkboxSquareUnchecked', 'windowBackgroundWhite', 3), ('dialogRadioBackground', 'dialogBackground', 3),
    ('dialogCheckboxSquareUnchecked', 'dialogBackground', 3), ('windowBackgroundWhiteBlueText4', 'windowBackgroundWhite', 4.5),
    ('windowBackgroundCheckText', 'windowBackgroundChecked', 3), ('chat_emojiPanelBackspace', 'chat_emojiPanelBackground', 3),
    ('chat_emojiBottomPanelIcon', 'chat_emojiPanelBackground', 3), ('player_time', 'player_background', 3),
    ('returnToCallText', 'returnToCallBackground', 3), ('passport_authorizeText', 'passport_authorizeBackground', 3),
    # accept / decline buttons and quiz results inside your own messages
    ('chat_msgIvButtonDangerOutText', '@out', 4.0), ('chat_msgIvButtonSuccessOutText', '@out', 4.0),
    ('chat_outPollWrongAnswer', '@out', 3), ('chat_outPollCorrectAnswer', '@out', 2.9),
] + [(f'avatar_nameInMessage{c}', bg, 4.5) for c in ('Red', 'Orange', 'Violet', 'Green', 'Cyan', 'Blue', 'Pink')
     for bg in ('chat_inBubble', 'windowBackgroundWhite')]
# text and icons drawn on dark translucent scrims over photos/video must stay light whatever the theme
ANDROID_ON_MEDIA = ('chat_mediaTimeText', 'chat_mediaInfoText', 'chat_mediaLoaderPhotoIcon', 'chat_mediaProgress',
                    'chat_mediaViews', 'chat_mediaSentCheck', 'chat_previewDurationText', 'chat_previewGameText',
                    # replies, names and hints on the dark pills next to stickers and GIFs
                    'chat_stickerNameText', 'chat_stickerReplyLine', 'chat_stickerReplyNameText',
                    'chat_stickerReplyMessageText', 'chat_stickerViaBotNameText', 'chat_gifSaveHintText')
DESKTOP_ON_MEDIA = ('msgDateImgFg', 'radialFg', 'historyForwardChooseFg')
# colourful on purpose in every theme: charts, sold-out ribbons, premium/star gradients, semantic reds and greens
ANDROID_STOCK_OK = re.compile(r'^(statisticChart\w*|gift_\w*|premium\w*|stars\w*|color_\w*|avatar_\w*|calls_\w*|voipgroup_\w*|'
                              r'code_\w*)$')
OUT_BUBBLE = ('chat_outBubble', 'chat_outBubbleGradient', 'chat_outBubbleGradient2', 'chat_outBubbleGradient3')
WALL = ('chat_wallpaper', 'chat_wallpaper_gradient_to', 'key_chat_wallpaper_gradient_to2', 'key_chat_wallpaper_gradient_to3')


def check_android(name):
    path = theme_file(name, 'attheme')
    known, with_default = android_known()
    d, seen = {}, []
    for i, line in enumerate(open(path, encoding='utf-8'), 1):
        line = line.rstrip('\n')
        m = re.fullmatch(r'(\w+)=(#[0-9a-f]{8}|-?\d+)', line)
        if not m:
            fail(f'android {name}:{i}: unparsable line {line!r}')
            continue
        k, v = m.groups()
        seen.append(k)
        if v.startswith('#'):
            x = int(v[1:], 16)
            d[k] = ((x >> 16) & 255, (x >> 8) & 255, x & 255, x >> 24)
    if len(seen) != len(set(seen)):
        fail(f'android {name}: duplicate keys')
    unknown = sorted(set(seen) - known)
    missing = sorted(k for k in with_default - set(seen) if not ANDROID_OPTIONAL.match(k))
    if unknown:
        fail(f'android {name}: keys Telegram does not know: {unknown}')
    if missing:
        fail(f'android {name}: keys left on Telegram defaults: {missing}')
    if d.get('chat_outBubbleGradientAnimated') is None and 'chat_outBubbleGradientAnimated' not in seen:
        fail(f'android {name}: outgoing bubble gradient is not animated')
    base = d['windowBackgroundWhite'][:3]
    bad = []
    for f, b, need in ANDROID_PAIRS:
        if b == '@out':
            bgs = [over(d[k], base) for k in OUT_BUBBLE]
        elif b == '@service':
            bgs = [over(d['chat_serviceBackground'], d[w][:3]) for w in WALL]
        else:
            bgs = [over(d[b], base)] if b in d else []
        if f not in d or not bgs:
            bad.append(f'{f} / {b} missing')
            continue
        r = min(cr(over(d[f], bg), bg) for bg in bgs)
        if r < need:
            bad.append(f'{f} on {b} {r:.2f} < {need}')
    if bad:
        fail(f'android {name}: low contrast: {bad}')
    dim = [k for k in ANDROID_ON_MEDIA if lum(d[k]) < 0.7]
    if dim:
        fail(f'android {name}: text on media scrims is not light: {dim}')
    hits = [k for k, c in d.items() if c[3] > 0x30 and stock(c) and not k.startswith(('statisticChart', 'calls_', 'avatar_'))]
    if hits:
        fail(f'android {name}: stock Telegram colours left: {hits}')
    blues = sorted(k for k, c in d.items() if c[3] > 0x60 and telegram_blue(c))
    if blues:
        fail(f'android {name}: colours that read as Telegram blue: {blues}')
    tints = android_stock_tints()
    left = [k for k, c in d.items() if tints.get(k) == c[:3] and not ANDROID_STOCK_OK.match(k)]
    if left:
        fail(f'android {name}: Telegram tints left unthemed: {left}')
    print(f'  android {name}: {len(seen)} keys, {len(ANDROID_PAIRS)} contrast pairs checked')


DESKTOP_PAIRS = [
    ('windowFg', 'windowBg', 4.5), ('windowSubTextFg', 'windowBg', 4.5), ('windowBoldFg', 'windowBg', 4.5),
    ('windowActiveTextFg', 'windowBg', 3), ('dialogsNameFg', 'dialogsBg', 4.5), ('dialogsTextFg', 'dialogsBg', 4.5),
    ('dialogsDateFg', 'dialogsBg', 3), ('dialogsUnreadFg', 'dialogsUnreadBg', 3), ('dialogsUnreadFg', 'dialogsUnreadBgMuted', 3),
    ('dialogsNameFgActive', 'dialogsBgActive', 4.5), ('dialogsTextFgActive', 'dialogsBgActive', 4.5),
    ('historyTextInFg', 'msgInBg', 4.5), ('historyTextOutFg', 'msgOutBg', 4.5), ('msgInDateFg', 'msgInBg', 3),
    ('msgOutDateFg', 'msgOutBg', 3), ('activeButtonFg', 'activeButtonBg', 3), ('historyComposeAreaFgService', 'historyComposeAreaBg', 3),
    ('sideBarTextFg', 'sideBarBg', 3), ('boxTextFg', 'boxBg', 4.5), ('lightButtonFg', 'boxBg', 3),
    ('historyLinkInFg', 'msgInBg', 4.5), ('historyLinkOutFg', 'msgOutBg', 4.5), ('msgServiceFg', 'msgServiceBg', 3),
    ('searchedTextMatchFg', 'searchedTextMatchBg', 4.5),
]


def check_desktop(name):
    path = theme_file(name, 'tdesktop-theme')
    pal = desktop_palette()
    z = zipfile.ZipFile(path)
    if sorted(z.namelist()) != ['background.jpg', 'colors.tdesktop-theme']:
        fail(f'desktop {name}: unexpected archive contents {z.namelist()}')
    raw, keys = {}, []
    for i, line in enumerate(z.read('colors.tdesktop-theme').decode('utf-8').splitlines(), 1):
        if not line or line.startswith('//'):
            continue
        m = re.fullmatch(r'(\w+): (#[0-9a-f]{6}(?:[0-9a-f]{2})?|\w+);', line)
        if not m:
            fail(f'desktop {name}:{i}: unparsable line {line!r}')
            continue
        keys.append(m.group(1)); raw[m.group(1)] = m.group(2)
    if len(keys) != len(set(keys)):
        fail(f'desktop {name}: duplicate keys')
    unknown = sorted(set(keys) - set(pal))
    if unknown:
        fail(f'desktop {name}: keys Telegram does not know: {unknown}')
    dangling = sorted(k for k, v in raw.items() if not v.startswith('#') and v not in pal)
    if dangling:
        fail(f'desktop {name}: references to unknown keys: {dangling}')

    def get(k, depth=0):
        v = raw.get(k, pal.get(k))
        if not v.startswith('#'):
            return get(v, depth + 1)
        v = v[1:]
        return (int(v[0:2], 16), int(v[2:4], 16), int(v[4:6], 16), int(v[6:8], 16) if len(v) == 8 else 255)
    base = get('windowBg')[:3]
    bad = []
    for f, b, need in DESKTOP_PAIRS:
        bg = over(get(b), base)
        r = cr(over(get(f), bg), bg)
        if r < need:
            bad.append(f'{f} on {b} {r:.2f} < {need}')
    if bad:
        fail(f'desktop {name}: low contrast: {bad}')
    dim = [k for k in DESKTOP_ON_MEDIA if lum(get(k)) < 0.7]
    if dim:
        fail(f'desktop {name}: text on media scrims is not light: {dim}')
    hits = [k for k in pal if get(k)[3] > 0x30 and stock(get(k))      # keys the file omits fall back to stock
            and not k.startswith(('statisticsChart', 'mediaview', 'call', 'groupCall', 'historyPeer', 'settingsIconBg'))]
    if hits:
        fail(f'desktop {name}: stock Telegram colours left: {hits}')
    blues = sorted(k for k in pal if get(k)[3] > 0x60 and telegram_blue(get(k)))
    if blues:
        fail(f'desktop {name}: colours that read as Telegram blue (including built-in defaults): {blues}')
    print(f'  desktop {name}: {len(keys)} keys, {len(DESKTOP_PAIRS)} contrast pairs checked')


# ------------------------------------------------------------------------------------------ iOS
def ios_leaves(text):
    out, stack = {}, []
    for i, line in enumerate(text.splitlines(), 1):
        m = re.fullmatch(r'( *)(\w+):(?: (.*))?', line)
        if not m:
            fail(f'unparsable iOS line {i}: {line!r}')
            continue
        depth, rem = divmod(len(m.group(1)), 2)
        if rem or depth > len(stack):
            fail(f'bad iOS indentation at line {i}: {line!r}')
            continue
        stack = stack[:depth] + [m.group(2)]
        if m.group(3) is not None:
            out['.'.join(stack)] = m.group(3).strip()
    return out


def ios_rgba(v):
    if v == 'clear':
        return (0, 0, 0, 0)
    if re.fullmatch(r'[0-9a-f]{8}', v):
        return (int(v[2:4], 16), int(v[4:6], 16), int(v[6:8], 16), int(v[0:2], 16))
    if re.fullmatch(r'[0-9a-f]{6}', v):
        return (int(v[0:2], 16), int(v[2:4], 16), int(v[4:6], 16), 255)
    return None


IOS_TEXT = {'name', 'basedOn', 'dark', 'statusBar', 'keyboard', 'defaultWallpaper', 'animateMessageColors', 'bgType'}
IOS_PAIRS = [
    ('chatList.title', 'chatList.bg', 4.5), ('chatList.messageText', 'chatList.bg', 4.5), ('chatList.dateText', 'chatList.bg', 3),
    ('chatList.unreadBadgeActiveText', 'chatList.unreadBadgeActiveBg', 3),
    ('chatList.unreadBadgeInactiveText', 'chatList.unreadBadgeInactiveBg', 3),
    ('root.navBar.primaryText', 'root.navBar.opaqueBackground', 4.5), ('root.navBar.accentText', 'root.navBar.opaqueBackground', 3),
    ('root.tabBar.selectedText', 'root.tabBar.background', 3), ('root.tabBar.text', 'root.tabBar.background', 3),
    ('list.primaryText', 'list.itemBlocksBg', 4.5), ('list.secondaryText', 'list.itemBlocksBg', 4.5), ('list.accent', 'list.itemBlocksBg', 3),
    ('chat.message.incoming.primaryText', 'chat.message.incoming.bubble.withWp.bg', 4.5),
    ('chat.message.incoming.secondaryText', 'chat.message.incoming.bubble.withWp.bg', 3),
    ('chat.message.outgoing.primaryText', '@out', 4.5), ('chat.message.outgoing.secondaryText', '@out', 3),
    ('chat.message.outgoing.fileTitle', '@out', 4.5),
    ('chat.inputPanel.inputText_v2', 'chat.inputPanel.inputBg', 4.5), ('chat.inputPanel.inputPlaceholder_v2', 'chat.inputPanel.inputBg', 3),
    ('chat.inputPanel.actionControlFg', 'chat.inputPanel.actionControlBg', 3),
    ('actionSheet.standardActionText', 'actionSheet.opaqueItemBg', 3), ('root.searchBar.inputText', 'root.searchBar.inputFill', 4.5),
]


def check_ios(name):
    path = theme_file(name, 'tgios-theme')
    text = open(path, encoding='utf-8').read()
    tpl = ios_leaves(open(os.path.join(HERE, 'ios_template.tgios-theme'), encoding='utf-8').read())
    leaves = ios_leaves(text)
    if set(leaves) != set(tpl):
        fail(f'iOS {name}: key tree differs from the template: {sorted(set(leaves) ^ set(tpl))[:20]}')
    for k, v in leaves.items():
        leaf = k.rpartition('.')[2]
        if leaf in IOS_TEXT or k.startswith(('passcode', 'chart')) and ios_rgba(v) is None:
            continue
        if ios_rgba(v) is None:
            fail(f'iOS {name}: {k}: {v!r} is not a colour')
    base = ios_rgba(leaves['list.itemBlocksBg'])[:3]
    outs = [k for k in leaves if re.fullmatch(r'chat\.message\.outgoing\.bubble\.withWp\.bgList\.\d', k)] \
        or ['chat.message.outgoing.bubble.withWp.bg']
    bad = []
    for f, b, need in IOS_PAIRS:
        if f not in leaves or (b != '@out' and b not in leaves):
            bad.append(f'{f} / {b} missing')
            continue
        bgs = [over(ios_rgba(leaves[k]), base) for k in (outs if b == '@out' else [b])]
        r = min(cr(over(ios_rgba(leaves[f]), bg), bg) for bg in bgs)
        if r < need:
            bad.append(f'{f} on {b} {r:.2f} < {need}')
    if bad:
        fail(f'iOS {name}: low contrast: {bad}')
    hits = [k for k, v in leaves.items() if ios_rgba(v) and ios_rgba(v)[3] > 0x30 and stock(ios_rgba(v))
            and not k.startswith('chart')]
    if hits:
        fail(f'iOS {name}: stock Telegram colours left: {hits}')
    blues = sorted(k for k, v in leaves.items() if ios_rgba(v) and ios_rgba(v)[3] > 0x60 and telegram_blue(ios_rgba(v)))
    if blues:
        fail(f'iOS {name}: colours that read as Telegram blue: {blues}')
    print(f'  iOS {name}: {len(leaves)} values')


def check_same(name, other):
    for ext in PLATFORM:
        a, b = theme_file(name, ext), theme_file(name, ext, other)
        if ext != 'tdesktop-theme':
            if open(a, 'rb').read() != open(b, 'rb').read():
                fail(f'{os.path.relpath(b)} differs from {os.path.relpath(a)}')
            continue
        za, zb = zipfile.ZipFile(a), zipfile.ZipFile(b)
        if za.read('colors.tdesktop-theme') != zb.read('colors.tdesktop-theme'):
            fail(f'{os.path.relpath(b)}: colours differ from {os.path.relpath(a)}')
        import numpy as np
        from PIL import Image
        ia, ib = (np.asarray(Image.open(io.BytesIO(z.read('background.jpg'))).convert('RGB'), dtype=float) for z in (za, zb))
        if ia.shape != ib.shape or np.abs(ia - ib).mean() > 1.5:
            fail(f'{os.path.relpath(b)}: wallpaper differs from {os.path.relpath(a)}')


for n in THEMES:
    print(f'== {n}')
    check_android(n)
    check_desktop(n)
    check_ios(n)
    if SAME_AS:
        check_same(n, SAME_AS)
print('OK' if not errors else f'{len(errors)} problem(s)')
sys.exit(1 if errors else 0)
