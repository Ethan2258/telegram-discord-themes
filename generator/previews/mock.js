// 预览图：按成品主题文件里的颜色画出 Telegram 的界面，颜色变量名就是 Telegram 的键名。
// 布局尺寸和每处用哪个键，参照 Telegram Android 13.4.6、Telegram Desktop 和 Telegram-iOS 的源码。
// 里面的聊天、名字和消息都是虚构的。

// ---------------------------------------------------------------- 读主题
const css = hex => '#' + (hex.length === 8 ? hex.slice(2) + hex.slice(0, 2) : hex);   // aarrggbb → rrggbbaa

function parseAndroid(text) {
  const out = {};
  for (const line of text.split('\n')) {
    const [key, value = ''] = line.trim().split('=');
    if (value.startsWith('#')) out[key.replace(/^key_/, '')] = css(value.slice(1));
  }
  return out;
}

function parseDesktop(text) {
  const raw = Object.fromEntries([...text.matchAll(/^(\w+): (#?\w+);/gm)].map(m => [m[1], m[2]]));
  const resolve = v => (v.startsWith('#') ? v : resolve(raw[v]));
  return Object.fromEntries(Object.entries(raw).map(([k, v]) => [k, resolve(v)]));
}

function parseIos(text) {
  const out = {}, path = [];
  for (const line of text.split('\n')) {
    const m = line.match(/^( *)(\w+):\s*(.*)$/);
    if (!m) continue;
    path.length = m[1].length / 2;
    path.push(m[2]);
    if (m[3] === 'clear') out[path.join('-')] = 'transparent';
    else if (/^([0-9a-f]{6}|[0-9a-f]{8})$/.test(m[3])) out[path.join('-')] = css(m[3]);
  }
  return out;
}

const THEMES = Object.fromEntries(Object.entries(window.THEMES).map(([key, t]) => [key, {
  dark: t.dark, android: parseAndroid(t.android), desktop: parseDesktop(t.desktop), ios: parseIos(t.ios),
  size: Object.fromEntries(Object.entries(t.bytes).map(([k, n]) => [k, (n / 1024).toFixed(1) + ' KB'])),
}]));
const RAIN = THEMES.retro_raincloud, DUSK = THEMES.dusk;
const vars = colors => Object.entries(colors).map(([k, v]) => `--${k}:${v}`).join(';');

// Telegram 的四色自由渐变（image.cpp 的 generateGradient，相位 0）
function freeform(colors, w = 90, h = 180) {
  const points = [[.8, .9], [.35, .75], [.2, .1], [.65, .25]];
  const rgb = colors.map(c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16)));
  const canvas = Object.assign(document.createElement('canvas'), { width: w, height: h });
  const ctx = canvas.getContext('2d'), img = ctx.createImageData(w, h);
  for (let y = 0, o = 0; y < h; y++) for (let x = 0; x < w; x++, o += 4) {
    const cx = x / w - .5, cy = y / h - .5, a = (.35 * Math.hypot(cx, cy)) ** 2 * 6.4;
    const px = Math.min(1, Math.max(0, .5 + cx * Math.cos(a) - cy * Math.sin(a)));
    const py = Math.min(1, Math.max(0, .5 + cx * Math.sin(a) + cy * Math.cos(a)));
    const weight = points.map(([qx, qy]) => Math.max(0, .9 - Math.hypot(px - qx, py - qy)) ** 4);
    const sum = weight.reduce((s, v) => s + v);
    for (let i = 0; i < 3; i++) img.data[o + i] = weight.reduce((s, v, j) => s + v * rgb[j][i], 0) / sum;
    img.data[o + 3] = 255;
  }
  ctx.putImageData(img, 0, 0);
  return `url(${canvas.toDataURL()})`;
}
const wallpaper = c => [c.chat_wallpaper, c.chat_wallpaper_gradient_to, c.chat_wallpaper_gradient_to2, c.chat_wallpaper_gradient_to3];
const outGradient = c => [c.chat_outBubble, c.chat_outBubbleGradient, c.chat_outBubbleGradient2, c.chat_outBubbleGradient3];

// ---------------------------------------------------------------- 图标（24×24，自己画的线条图标）
const ICONS = {
  search: '<circle cx="10.5" cy="10.5" r="6.5"/><path d="m15.4 15.4 5.1 5.1"/>',
  dots: '<g class="f"><circle cx="12" cy="5" r="1.9"/><circle cx="12" cy="12" r="1.9"/><circle cx="12" cy="19" r="1.9"/></g>',
  back: '<path d="M20 12H4.5m7-7-7 7 7 7"/>',
  left: '<path d="m14.5 4.5-7.5 7.5 7.5 7.5"/>',
  right: '<path d="m9.5 5.5 6.5 6.5-6.5 6.5"/>',
  down: '<path d="m5.5 9 6.5 6.5L18.5 9"/>',
  edit: '<path d="m4 20 1-4.6L16.3 4.1a2 2 0 0 1 2.9 0l.7.7a2 2 0 0 1 0 2.9L8.6 19z"/>',
  chats: '<path class="f" d="M12 3.5c5 0 9 3.5 9 7.8s-4 7.7-9 7.7c-1 0-2-.1-2.9-.4-1.3.9-3 1.6-4.8 1.7-.4 0-.6-.4-.4-.7.6-.9 1-1.9 1.1-2.9C3.7 15.3 3 13.4 3 11.3 3 7 7 3.5 12 3.5z"/>',
  contact: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="9.7" r="2.9"/><path d="M6.6 18.9c.9-2.6 3-4 5.4-4s4.5 1.4 5.4 4"/>',
  phone: '<path d="M7.5 3.8 5.3 5c-1 .6-1.5 1.7-1.3 2.9 1 5.9 6 11 12 12.1 1.2.2 2.4-.3 3-1.4l1.2-2.1-4.3-2.9-2.2 1.6c-2-1-3.6-2.6-4.7-4.7l1.5-2.3z"/>',
  gear: '<circle cx="12" cy="12" r="3.1"/><path d="m10.3 3-.5 2.5-1.9 1.1-2.4-.8-1.7 3 1.9 1.6v2.3l-1.9 1.6 1.7 3 2.4-.8 1.9 1.1.5 2.5h3.4l.5-2.5 1.9-1.1 2.4.8 1.7-3-1.9-1.6v-2.3l1.9-1.6-1.7-3-2.4.8-1.9-1.1-.5-2.5z"/>',
  bookmark: '<path d="M6.5 5.5a2 2 0 0 1 2-2h7a2 2 0 0 1 2 2V20l-5.5-4-5.5 4z"/>',
  smile: '<circle cx="12" cy="12" r="9"/><path d="M8.2 14.5c1.9 2.7 5.7 2.7 7.6 0"/><g class="f"><circle cx="9" cy="9.8" r="1.3"/><circle cx="15" cy="9.8" r="1.3"/></g>',
  clip: '<path d="m19.5 11.5-7.7 7.7a4.7 4.7 0 0 1-6.7-6.7l8-8a3.2 3.2 0 0 1 4.5 4.5l-8 8a1.6 1.6 0 0 1-2.3-2.2l7.2-7.3"/>',
  mic: '<rect class="f" x="8.6" y="2.8" width="6.8" height="11.8" rx="3.4"/><path d="M5.3 11.5a6.7 6.7 0 0 0 13.4 0M12 18.2v3"/>',
  send: '<path class="f" d="M3.3 20.3c-.5.2-1-.2-.9-.8l1.5-6.2 8.6-1.3-8.6-1.3-1.5-6.2c-.1-.6.4-1 .9-.8l17.9 7.7c.6.2.6 1 0 1.2z"/>',
  micoff: '<path class="f" d="M15.4 12.6 8.7 5.9A3.4 3.4 0 0 1 15.4 6.2zM8.6 9.5v1.7a3.4 3.4 0 0 0 4.4 3.2z"/><path d="M5.3 11.5a6.7 6.7 0 0 0 10 5.8M18.7 11.5c0 .9-.2 1.8-.5 2.6M12 18.2v3M4 3.5l16 16"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  play: '<path class="f" d="M7.5 5.2v13.6c0 .8.9 1.3 1.5.8l10.2-6.8c.6-.4.6-1.2 0-1.6L9 4.4c-.6-.5-1.5 0-1.5.8z"/>',
  file: '<path class="f" d="M7 2.8h6.2v4.9c0 .9.7 1.6 1.6 1.6h4.7v9.4a2.5 2.5 0 0 1-2.5 2.5H7a2.5 2.5 0 0 1-2.5-2.5V5.3A2.5 2.5 0 0 1 7 2.8zm8.1.6 3.8 3.9h-3.8z"/>',
  arrow: '<path d="M12 4.5v14.5m-6-6 6 6 6-6"/>',
  tick: '<path d="m5 12.5 4.5 4.5L19 7.5"/>',
  ticks: '<path d="m2 12.8 4.3 4.3L15.5 8M11.5 15.9l1.2 1.2L22 8"/>',
  cross: '<path d="m6 6 12 12M18 6 6 18"/>',
  mute: '<path d="M9.5 6A4.5 4.5 0 0 1 16.5 9.5c0 2 .4 3.5 1 4.5M7.5 9.5c0 4-1.8 5-2.5 6.5h11M10 19.5c.9 1.2 3.1 1.2 4 0M4 4l16 16"/>',
  bell: '<path d="M12 3.5a5.5 5.5 0 0 1 5.5 5.5c0 5 2 6.2 2.5 8H4c.5-1.8 2.5-3 2.5-8A5.5 5.5 0 0 1 12 3.5zM9.8 20c1 1.2 3.4 1.2 4.4 0"/>',
  pin: '<path class="f" d="m14.7 3.3 6 6c.6.6.2 1.6-.6 1.6-.7 0-1.4.2-1.9.7l-2.7 2.7c.4 1.6 0 3.3-1.2 4.5-.3.3-.7.3-1 0l-3.6-3.6-5.2 5.2c-.3.3-.8.3-1 0-.3-.3-.3-.8 0-1l5.2-5.2L5 10.6c-.3-.3-.3-.7 0-1 1.2-1.2 2.9-1.6 4.5-1.2l2.7-2.7c.5-.5.7-1.2.7-1.9.2-.8 1.2-1.1 1.8-.5z"/>',
  lock: '<rect class="f" x="5" y="10.5" width="14" height="10" rx="2.5"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
  reply: '<path d="M10 6.5 4 12l6 5.5M4.5 12H14c3.5 0 6 2 6 6"/>',
  forward: '<path d="m14 6.5 6 5.5-6 5.5M19.5 12H10c-3.5 0-6 2-6 6"/>',
  copy: '<rect x="8.5" y="8.5" width="11.5" height="11.5" rx="2.5"/><path d="M15.5 5.5A2 2 0 0 0 13.5 4H6.5A2.5 2.5 0 0 0 4 6.5v7a2 2 0 0 0 1.5 2"/>',
  trash: '<path d="M4 6.5h16M9 6.5V5a1.5 1.5 0 0 1 1.5-1.5h3A1.5 1.5 0 0 1 15 5v1.5M6 6.5l.9 11.7a2.5 2.5 0 0 0 2.5 2.3h5.2a2.5 2.5 0 0 0 2.5-2.3L18 6.5M10 10.5v6M14 10.5v6"/>',
  eye: '<path d="M2.5 12C4.5 8 8 5.8 12 5.8s7.5 2.2 9.5 6.2c-2 4-5.5 6.2-9.5 6.2S4.5 16 2.5 12z"/><circle cx="12" cy="12" r="3"/>',
  user: '<circle class="f" cx="12" cy="8" r="4"/><path class="f" d="M4.5 19c.8-3.7 3.8-5.7 7.5-5.7s6.7 2 7.5 5.7c.1.9-.5 1.5-1.3 1.5H5.8c-.8 0-1.4-.6-1.3-1.5z"/>',
  bubble: '<path class="f" d="M12 4c4.7 0 8.5 3.2 8.5 7.2s-3.8 7.3-8.5 7.3c-.9 0-1.8-.1-2.6-.4-1.2.9-2.7 1.5-4.4 1.6.7-1 1.1-2 1.2-3-1.7-1.3-2.7-3.3-2.7-5.5C3.5 7.2 7.3 4 12 4z"/>',
  key: '<rect class="f" x="5" y="10.5" width="14" height="10" rx="2.8"/><path d="M8 11V7.8a4 4 0 0 1 8 0V11"/>',
  pie: '<path class="f" d="M11 3.5V13h9.5A9 9 0 1 1 11 3.5z"/><path class="f" d="M13.5 3a8.5 8.5 0 0 1 7.5 7.5h-7.5z"/>',
  folder: '<path class="f" d="M3.5 7A2.5 2.5 0 0 1 6 4.5h3.2c.7 0 1.4.3 1.8.9l1 1.3h6A2.5 2.5 0 0 1 20.5 9.2V17a2.5 2.5 0 0 1-2.5 2.5H6A2.5 2.5 0 0 1 3.5 17z"/>',
  devices: '<rect class="f" x="3" y="5" width="13" height="10" rx="2"/><rect class="f" x="13.5" y="9" width="7.5" height="11" rx="2" stroke="var(--cut)" stroke-width="1.5"/><path d="M5 18.5h6"/>',
  battery: '<rect x="3" y="7.5" width="16" height="9.5" rx="2.6"/><rect class="f" x="5.5" y="10" width="8" height="4.5" rx="1"/><path d="M21.5 11v2.5"/>',
  globe: '<circle cx="12" cy="12" r="8.7"/><path d="M3.5 12h17M12 3.3c5 5 5 12.4 0 17.4-5-5-5-12.4 0-17.4z"/>',
  star: '<path class="f" d="m12 3 2.7 5.7 6.2.8-4.6 4.3 1.2 6.2-5.5-3-5.5 3 1.2-6.2L3.1 9.5l6.2-.8z"/>',
  photo: '<rect x="3.5" y="4.5" width="17" height="15" rx="3"/><circle cx="9" cy="10" r="1.8"/><path d="m4 17.5 4.5-4 3.5 3 3.5-3.5 5 4.5"/>',
  place: '<path d="M12 21c4-4.3 6.5-7.6 6.5-11a6.5 6.5 0 0 0-13 0c0 3.4 2.5 6.7 6.5 11z"/><circle cx="12" cy="10" r="2.4"/>',
  poll: '<path d="M6 20V11M12 20V4M18 20v-6"/>',
  music: '<path d="M9 17.5V6l10-2v11.5"/><circle class="f" cx="6.7" cy="17.5" r="2.8"/><circle class="f" cx="16.7" cy="15.5" r="2.8"/>',
  speaker: '<path class="f" d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15 9c1.5 1.7 1.5 4.3 0 6M17.5 6.5c3 3 3 8 0 11"/>',
  minus: '<path d="M5 12h14"/>',
  square: '<rect x="6" y="6" width="12" height="12"/>',
  bot: '<path d="M4 6h16v11H4zM8 21h8"/>',
};
const icon = (name, size = 24, style = '') =>
  `<svg class="i" width="${size}" height="${size}" viewBox="0 0 24 24" style="${style}">${ICONS[name]}</svg>`;
const signal = '<svg width="46" height="12" viewBox="0 0 46 12" fill="currentColor"><path d="M0 11 11 0v11zM22 1.5c3 0 5.5 1.2 7.5 3L22 12.2 14.5 4.5c2-1.8 4.5-3 7.5-3z"/><rect x="33" y="1.2" width="12" height="9.8" rx="2.8"/></svg>';

// ---------------------------------------------------------------- 小部件
const avatar = (color, text, size = 54, extra = '') =>
  `<span class="ava" style="--s:${size}px;--a:var(--avatar_background${color});--b:var(--avatar_background2${color})">${text}${extra}</span>`;
const saved = size => avatar('Saved', icon('bookmark', size * .5), size);
const status = `<div class="status"><b>9:41</b>${signal}</div>`;
const phone = (theme, name, body) =>
  `<section class="phone ${theme.dark ? 'dark' : 'light'} ${name}" style="${vars(theme.android)};--wall:${freeform(wallpaper(theme.android))};--outg:${freeform(outGradient(theme.android))}">${body}<i class="home"></i></section>`;
const wave = (n, played, seed = 1) => `<span class="wave">${Array.from({ length: n }, (_, i) =>
  `<i style="height:${Math.round(3 + 15 * Math.abs(Math.sin(i * .9 + seed) * Math.cos(i * .37 + seed)))}px"${i < played ? ' class="on"' : ''}></i>`).join('')}</span>`;

// side: in / out；tail: 一组里的最后一条带小尾巴
const bubble = (side, content, { tail = true, cls = '' } = {}) =>
  `<div class="msg ${side} ${cls}"><div class="bubble" data-tail="${tail ? 1 : 0}">${content}</div></div>`;
const time = (t, side, read = true) => `<span class="time">${t}${side === 'out' ? icon(read ? 'ticks' : 'tick', 15) : ''}</span>`;
const pill = text => `<div class="service"><span>${text}</span></div>`;

// ---------------------------------------------------------------- 安卓：聊天列表
const row = ({ ava, name, text, t, badge = '', mark = '', cls = '' }) => `<div class="row ${cls}">${ava}<div class="mid">
  <div class="l1"><b>${name}</b>${mark}<time>${t}</time></div><div class="l2"><span>${text}</span>${badge}</div></div></div>`;
const badge = (n, cls = '') => `<i class="badge ${cls}">${n}</i>`;
const muted = icon('mute', 15);
const verified = '<svg class="verified" width="16" height="16" viewBox="0 0 24 24"><path class="v1" d="m12 1.5 2.9 2.4 3.7-.4 1 3.6 3.2 1.9-1.3 3.5 1.3 3.5-3.2 1.9-1 3.6-3.7-.4L12 23.5l-2.9-2.4-3.7.4-1-3.6L1.2 16l1.3-3.5L1.2 9l3.2-1.9 1-3.6 3.7.4z"/><path class="v2" d="m7.5 12.5 3.2 3.2 6-6.4"/></svg>';

const chatList = theme => phone(theme, 'list', `${status}
  <div class="bar"><b class="logo">Telegram</b>${icon('search')}${icon('dots')}</div>
  <div class="folders glass"><span class="on">全部<i>4</i></span><span>工作<i>11</i></span><span>朋友</span><span>频道</span><span>机器人</span></div>
  <div class="rows">
  ${row({ ava: saved(54), name: '收藏夹', text: 'Discord Dusk.attheme', t: '09:32', badge: icon('pin', 17, 'color:var(--chats_pinnedIcon)') })}
  ${row({ ava: avatar('Red', 'N', 54, '<u class="online"></u>'), name: 'Nelly', text: '明天见！', t: '09:30', badge: badge(2), cls: 'story' })}
  ${row({ ava: avatar('Pink', '设'), name: '设计小组', text: '<em>小林:</em> 新版图标已经上传', t: '09:33', mark: muted, badge: badge(18, 'mute') })}
  ${row({ ava: avatar('Blue', '主'), name: '主题爱好者', text: '<em class="typing">阿杰 正在输入…</em>', t: '09:33', badge: badge('@', 'at') + badge(12) })}
  ${row({ ava: avatar('Orange', '徒'), name: '周末徒步', text: '<em>你:</em> 明早七点老地方集合', t: '09:32', mark: '', badge: icon('ticks', 17, 'color:var(--chats_sentReadCheck)') })}
  ${row({ ava: avatar('Green', '读'), name: '读书会', text: '<em class="draft">草稿:</em> 这周读完第三章', t: '周三' })}
  ${row({ ava: avatar('Violet', '雨'), name: icon('lock', 15) + '小雨', text: '好的，晚上再说', t: '周三', cls: 'secret', badge: icon('ticks', 17, 'color:var(--chats_sentReadCheck)') })}
  ${row({ ava: avatar('Cyan', '旅'), name: '旅行计划', text: '<em>小周:</em> 机票订好啦 🍑', t: '周二', mark: verified, badge: badge(3, 'mute') })}
  ${row({ ava: avatar('Orange', '天'), name: '天气播报', text: '今晚有小雨，记得带伞', t: '周二', mark: muted })}
  </div>
  <div class="fab">${icon('edit', 24)}</div>
  <nav class="tabs glass"><span class="on">${icon('chats')}<i>4</i>聊天</span><span>${icon('contact')}联系人</span><span>${icon('gear')}设置</span><span>${avatar('Violet', '林', 24)}我的资料</span></nav>`);

// ---------------------------------------------------------------- 安卓：聊天
const header = (ava, title, sub) => `<div class="head"><span class="glass round">${icon('back')}</span>
  <span class="glass title">${ava}<span><b>${title}</b><small>${sub}</small></span></span><span class="glass round">${icon('dots')}</span></div>`;
const input = `<div class="input"><span class="glass field">${icon('smile')}<span>消息</span>${icon('clip')}</span><span class="micbtn">${icon('mic')}</span></div>`;
const fileCard = (name, size) => `<span class="file"><span class="disc">${icon('file', 22)}</span><span><b>${name}</b><small>${size}</small></span></span>`;
const quote = (name, text) => `<span class="quote"><b>${name}</b><small>${text}</small></span>`;
const react = (emoji, n, on) => `<span class="react${on ? ' on' : ''}">${emoji} ${n}</span>`;
const foot = (reactions, t) => `<span class="foot"><span>${reactions}</span>${t}</span>`;

const chat = theme => phone(theme, 'chat', `${status}${header(avatar('Red', 'N', 38), 'Nelly', '<em>在线</em>')}
  <div class="thread">
  ${pill('今天')}
  ${bubble('in', `新主题做好了吗？想换掉现在这个${time('09:26', 'in')}`)}
  ${bubble('out', fileCard(theme.dark ? 'Discord Dusk.attheme' : 'Discord Retro Raincloud.attheme', `${theme.size.android} ATTHEME`) + time('09:27', 'out'), { tail: false, cls: 'wide' })}
  ${bubble('out', `点开就能应用，背景和 Discord 一样会慢慢流动${time('09:27', 'out')}`)}
  ${bubble('in', quote('你', '点开就能应用，背景和 Discord 一…') + `装上了，颜色好舒服！${foot(react('❤️', 1, true) + react('👍', 2), time('09:29', 'in'))}`)}
  ${bubble('out', `<span class="voice"><span class="disc">${icon('play', 22)}</span><span>${wave(38, 15)}<small>0:14</small></span></span>${time('09:30', 'out', false)}`)}
  ${bubble('in', `周末一起去拍晚霞吧${time('09:30', 'in')}`, { tail: false })}
  ${bubble('in', `<span class="photo"><i></i></span><span class="over">${time('09:31', 'in')}</span>`, { cls: 'media' })}
  </div>${input}`);

// ---------------------------------------------------------------- 安卓：设置（图标的渐变色是客户端写死的，主题改不了）
const setting = (top, bottom, glyph, title, sub, value = '') => `<div class="set"><span class="glyph" style="--a:#${top};--b:#${bottom};--cut:#${bottom}">${icon(glyph, 20)}</span>
  <span class="t"><b>${title}</b>${sub ? `<small>${sub}</small>` : ''}</span>${value ? `<em>${value}</em>` : ''}</div>`;
const settings = theme => phone(theme, 'settings', `${status}
  <div class="corner">${icon('search')}${icon('dots')}</div>
  <div class="me">${avatar('Violet', '林', 90)}<b>林小雨</b><small>+1 212 555 0143</small></div>
  <div class="card">
  ${setting('1ca5ed', '1488e1', 'user', '账号', '手机号、用户名、简介')}
  ${setting('f09f1b', 'e18a11', 'bubble', '聊天设置', '壁纸、夜间模式、动画')}
  ${setting('55ca47', '27b434', 'key', '隐私与安全', '最后上线时间、设备、通行密钥')}
  ${setting('f45255', 'df3955', 'bell', '通知', '声音、通话、角标')}
  ${setting('4f85f6', '3568e8', 'pie', '数据与存储', '媒体下载设置')}
  ${setting('1ca5ed', '1387e1', 'folder', '聊天文件夹', '把聊天按文件夹分类')}
  ${setting('32c0ce', '1d9cc6', 'devices', '设备', '管理已登录的设备')}
  ${setting('f28b31', 'e26314', 'battery', '省电模式', '低电量时减少动画')}
  ${setting('c46ef4', '9f55df', 'globe', '语言', '简体中文')}
  </div>
  <nav class="tabs glass"><span>${icon('chats')}<i>4</i>聊天</span><span>${icon('contact')}联系人</span><span class="on">${icon('gear')}设置</span><span>${avatar('Violet', '林', 24)}我的资料</span></nav>`);

// ---------------------------------------------------------------- 安卓：紧凑模式（设置页底部连点两次版本号 → 调试菜单 → Compact Mode）
const who = (color, letter, name, t) => `<span class="who">${avatar(color, letter, 16)}<b style="color:var(--avatar_nameInMessage${color})">${name}</b><time>${t}</time></span>`;
const plain = (head, content) => `<div class="plain">${head}${content}</div>`;
const above = (glyph, text) => `<span class="above">${icon(glyph, 14)}${text}</span>`;

const compact = theme => phone(theme, 'chat compact', `${status}${header(avatar('Blue', '主', 38), '主题爱好者', '128 位成员，9 人在线')}
  <div class="thread">
  <div class="service"><span>今天</span></div>
  ${plain(who('Orange', '杰', '阿杰', '21:02'), '紧凑模式看着就像 Discord 一样')}
  ${plain(who('Green', '林', '小林', '21:03'), `没有气泡，名字和时间排在同一行<span class="reacts">${react('🔥', 4, true)}${react('👏', 2)}</span>`)}
  ${plain(who('Pink', 'N', 'Nelly', '21:04'), '<span class="shot"><i></i></span>今天的晚霞')}
  ${bubble('out', `在 <a>调试菜单</a> 里能打开${time('21:05', 'out')}`, { tail: false })}
  ${plain(above('reply', `${avatar('Pink', 'N', 14)} Nelly: 今天的晚霞`) + who('Violet', '雨', '小雨', '21:06'), '好美！在哪里拍的？')}
  ${plain(who('Pink', 'N', 'Nelly', '21:07'), `<span class="voice"><span class="disc">${icon('play', 22)}</span><span>${wave(40, 17, 2)}<small>0:21</small></span></span>`)}
  </div>${input}`);

// ---------------------------------------------------------------- 安卓：聊天细节
const code = (cls, text) => `<span style="color:var(--code_${cls})">${text}</span>`;
const answer = (percent, text, state, picked) => `<span class="answer ${state}"><small>${percent}%</small><span>${text}<u><i style="width:${percent}%"></i>${picked ? `<s>${icon(state === 'right' ? 'tick' : 'cross', 12)}</s>` : ''}</u></span></span>`;

const details = theme => phone(theme, 'chat details', `${status}${header(avatar('Pink', '设', 38), '设计小组', '<em>小林 正在输入…</em>')}
  <div class="glass pinned"><u></u><span><b>置顶消息</b><small>周六下午三点一起看新版图标</small></span>${icon('cross', 20)}</div>
  <div class="thread">
  ${bubble('out', `<span class="fwd">转发自 <b>主题爱好者</b></span>两款主题都在这里：<a>github.com/Ethan2258</a>
    <span class="quote link"><b>GitHub</b><strong>telegram-discord-themes</strong><small>复古雨云和黄昏，三端都能用</small></span>${time('21:05', 'out')}`)}
  <div class="keys"><span>${icon('eye', 16)}查看</span><span>${icon('arrow', 16)}下载</span></div>
  <div class="unread">未读消息</div>
  ${bubble('in', `<b class="from" style="color:var(--avatar_nameInMessageGreen)">小林</b><span class="code">${code('keyword', 'def')} ${code('function', 'theme')}${code('operator', '(name):')}
  ${code('keyword', 'return')} ${code('string', '"Dusk"')} ${code('operator', '*')} ${code('number', '2')}  ${code('comment', '# 黄昏')}</span>${time('21:06', 'in')}`, { tail: false })}
  ${bubble('in', `<b class="ask">黄昏的强调色是哪个？</b><small class="kind">匿名测验</small>
    ${answer(72, '雾紫 #7c82b8', 'right', true)}${answer(28, '天蓝 #3390ec', 'wrong', true)}${time('21:07', 'in')}`)}
  </div>
  <span class="glass jump">${icon('down', 24)}<i>3</i></span>
  <div class="input reply"><span class="glass field"><span class="answering">${icon('reply', 22)}<u></u><span><b>回复 小林</b><small>黄昏的强调色是哪个？</small></span>${icon('cross', 20)}</span>
    ${icon('smile')}<span>消息</span>${icon('clip')}</span><span class="micbtn">${icon('mic')}</span></div>`);

// ---------------------------------------------------------------- 安卓：永远深色的界面（图片查看器、语音聊天）
const member = (color, letter, name, state, key, glyph) => `<div class="member">${avatar(color, letter, 42)}<span class="t"><b>${name}</b><small style="color:var(--${key})">${state}</small></span>${icon(glyph, 22, `color:var(--${key})`)}</div>`;

const darkui = theme => phone(theme, 'darkui', `${status}
  <span class="photo big"><i></i></span>
  <div class="ask-box"><b>保存照片</b><p>要保存这张照片，还是全部 2 张？</p><span>这张照片</span><span>全部 2 张</span><span class="red">取消</span></div>
  <div class="voicechat"><div class="vtitle">${icon('left', 22)}<b>语音聊天</b>${icon('dots', 22)}</div>
  ${member('Red', 'N', 'Nelly', '正在说话', 'voipgroup_speakingText', 'mic')}
  ${member('Violet', '林', '林小雨', '正在聆听', 'voipgroup_listeningText', 'mic')}
  ${member('Green', '林', '小林', '已静音', 'voipgroup_lastSeenText', 'micoff')}
  <div class="controls"><span class="side">${icon('speaker', 26)}<small>扬声器</small></span><span class="mute">${icon('mic', 40)}</span><span class="side leave">${icon('cross', 26)}<small>离开</small></span></div></div>`);

// ---------------------------------------------------------------- 电脑版
const peer = (n, text, size = 46) => `<span class="ava" style="--s:${size}px;--a:var(--historyPeer${n}UserpicBg);--b:var(--historyPeer${n}UserpicBg2)">${text}</span>`;
const savedPeer = `<span class="ava" style="--s:46px;--a:var(--historyPeerSavedMessagesBg);--b:var(--historyPeerSavedMessagesBg2)">${icon('bookmark', 22)}</span>`;
const drow = (ava, name, text, t, extra = '', cls = '') => `<div class="drow ${cls}">${ava}<div class="mid"><div class="l1"><b>${name}</b><time>${t}</time></div><div class="l2"><span>${text}</span>${extra}</div></div></div>`;
const dmsg = (side, content, ava = '') => `<div class="msg ${side}">${ava || '<span class="gap"></span>'}<div class="bubble" data-tail="${ava ? 1 : 0}">${content}</div></div>`;
const menuItem = (glyph, text, cls = '') => `<span class="${cls}">${icon(glyph, 18)}${text}</span>`;

const desktop = theme => `<section class="desk ${theme.dark ? 'dark' : 'light'}" style="${vars(theme.desktop)};--wall:${freeform(wallpaper(theme.android), 160, 130)}">
  <div class="tbar"><span>${icon('minus', 14)}</span><span>${icon('square', 14)}</span><span>${icon('cross', 14)}</span></div>
  <aside class="side"><span class="burger"></span>${[['chats', '全部', 4, 'on'], ['folder', '工作', 11, 'quiet'], ['contact', '朋友', '', ''], ['bell', '频道', '', ''], ['bot', '机器人', '', '']]
    .map(([glyph, text, n, cls]) => `<span class="${cls}">${icon(glyph, 28)}${n ? `<i>${n}</i>` : ''}${text}</span>`).join('')}</aside>
  <div class="dlist"><div class="find">搜索</div>
  ${drow(savedPeer, '收藏夹', 'Discord Dusk.tdesktop-theme', '09:32')}
  ${drow(peer(6, '设'), '设计小组', '<em>小林:</em> 新版图标已经上传', '09:33', '<i>2</i>', 'on')}
  ${drow(peer(1, 'N'), 'Nelly', '明天见！', '09:30', '<i>2</i>')}
  ${drow(peer(4, '主'), '主题爱好者', '<em>阿杰:</em> 渐变色真好看', '09:33', '<i class="quiet">12</i>', 'over')}
  ${drow(peer(8, '徒'), '周末徒步', '<em>你:</em> 明早七点老地方集合', '09:32', icon('ticks', 16, 'color:var(--dialogsSentIconFg)'))}
  ${drow(peer(2, '读'), '读书会', '<em class="draft">草稿:</em> 这周读完第三章', '周三')}
  ${drow(peer(7, '旅'), '旅行计划', '<em>小周:</em> 机票订好啦 🍑', '周二', '<i class="quiet">3</i>')}
  ${drow(peer(5, '雨'), '小雨', '好的，晚上再说', '周二', icon('ticks', 16, 'color:var(--dialogsSentIconFg)'))}
  ${drow(peer(8, '天'), '天气播报', '今晚有小雨，记得带伞', '周二')}
  </div>
  <div class="dchat"><div class="dtop"><span><b>设计小组</b><small>8 位成员，3 人在线</small></span>${icon('search', 22)}${icon('phone', 22)}${icon('dots', 22)}</div>
  <div class="dthread">
  <div class="service"><span>今天</span></div>
  ${dmsg('in', `<b style="color:var(--historyPeer2NameFg)">小林</b>新版图标已经上传，大家看看哪个更顺眼<span class="time">09:33</span>`, peer(2, '林', 33))}
  ${dmsg('in', `<b style="color:var(--historyPeer1NameFg)">Nelly</b><span class="quote"><b>小林</b><small>新版图标已经上传，大家看看哪个更…</small></span>第二个！和 <a>新主题</a> 很搭<span class="time">09:34</span>`, peer(1, 'N', 33))}
  ${dmsg('out', `<span class="file"><span class="disc">${icon('file', 22)}</span><span><b>Discord ${theme.dark ? 'Dusk' : 'Retro Raincloud'}.tdesktop-theme</b><small>${theme.size.desktop}</small></span></span><span class="time">09:35${icon('ticks', 15)}</span>`)}
  ${dmsg('out', `点开就能应用，三个平台都有<span class="time">09:35${icon('ticks', 15)}</span>`, ' ')}
  </div>
  <div class="menu">${menuItem('reply', '回复')}${menuItem('copy', '复制文字')}${menuItem('pin', '置顶')}${menuItem('forward', '转发')}<hr>${menuItem('trash', '删除', 'red')}</div>
  <div class="dinput">${icon('clip', 22)}<span>输入消息…</span>${icon('smile', 22)}${icon('mic', 22)}</div></div></section>`;

// ---------------------------------------------------------------- iOS（默认头像、玻璃底和未选中的标签是客户端写死的）
const IOS_AVATARS = { red: 'ff885e,#ff516a', orange: 'ffcd6a,#ffa85c', violet: '82b1ff,#665fff', green: 'a0de7e,#54cb68', cyan: '00fcfd,#4acccd', blue: '72d5fd,#2a9ef1', pink: 'e0a2f3,#d669ed' };
const iava = (color, text, size = 60, extra = '') => `<span class="ava" style="--s:${size}px;background:linear-gradient(#${IOS_AVATARS[color]})">${text}${extra}</span>`;
const iphone = (theme, name, body) => {
  const c = theme.ios, list = i => c[`chat-message-outgoing-bubble-withWp-bgList-${i}`];
  return `<section class="phone ios ${theme.dark ? 'dark' : 'light'} ${name}" style="${vars(c)};--wall:${freeform(wallpaper(theme.android))};--outg:${freeform([0, 1, 2, 3].map(list))}">${body}<i class="home"></i></section>`;
};
const irow = (ava, name, text, t, extra = '', mark = '') => `<div class="row">${ava}<div class="mid"><div class="l1"><b>${name}</b>${mark}<time>${t}</time></div><div class="l2"><span>${text}</span>${extra}</div></div></div>`;

const iosList = theme => iphone(theme, 'ilist', `${status}
  <div class="inav"><span class="ig">编辑</span><b>聊天</b><span class="ig pair">${icon('plus', 22)}${icon('edit', 21)}</span></div>
  <div class="ig itabs"><span class="on">全部</span><span>工作<i>11</i></span><span>朋友</span><span>频道</span></div>
  ${irow(iava('blue', icon('bookmark', 30)), '收藏夹', 'Discord Dusk.tgios-theme', '09:32', icon('pin', 16, 'color:var(--chatList-pinnedBadge)'))}
  ${irow(iava('red', 'N', 60, '<u class="online"></u>'), 'Nelly', '明天见！', '09:30', badge(2))}
  ${irow(iava('pink', '设'), '设计小组', '<em>小林</em><br>新版图标已经上传', '09:33', badge(18, 'mute'), muted)}
  ${irow(iava('violet', '主'), '主题爱好者', '<em>阿杰</em><br>渐变色真好看', '09:33', badge(12))}
  ${irow(iava('orange', '徒'), '周末徒步', '明早七点老地方集合', '09:32', '', icon('ticks', 17, 'color:var(--chatList-checkmark);order:1;margin-left:auto'))}
  ${irow(iava('green', '读'), '读书会', '<em class="draft">草稿</em><br>这周读完第三章', '周三')}
  ${irow(iava('cyan', '旅'), '旅行计划', '<em>小周</em><br>机票订好啦 🍑', '周二', badge(3, 'mute'), muted)}
  <div class="ibottom"><nav class="ig"><span>${icon('user', 26)}联系人</span><span>${icon('phone', 26)}通话</span><span class="on">${icon('chats', 26)}<i>4</i>聊天</span><span>${icon('gear', 26)}设置</span></nav><span class="ig dot">${icon('search', 24)}</span></div>`);

const iosChat = theme => iphone(theme, 'ichat', `${status}
  <div class="inav"><span class="ig dot">${icon('left', 24)}</span><span class="ig name"><b>Nelly</b><small>在线</small></span>${iava('red', 'N', 44)}</div>
  <div class="thread">
  ${pill('今天')}
  ${bubble('in', `新主题做好了吗？想换掉现在这个${time('09:26', 'in')}`)}
  ${bubble('out', fileCard(theme.dark ? 'Discord Dusk.tgios-theme' : 'Discord Retro Raincloud…', theme.size.ios) + time('09:27', 'out'), { tail: false })}
  ${bubble('out', `点开就能应用，背景和 Discord 一样会慢慢流动${time('09:27', 'out')}`)}
  ${bubble('in', quote('你', '点开就能应用，背景和 Discord 一…') + `装上了，颜色好舒服！${foot(react('❤️', 1, true) + react('👍', 2), time('09:29', 'in'))}`)}
  ${bubble('out', `<span class="voice"><span class="disc">${icon('play', 22)}</span><span>${wave(36, 15)}<small>0:14</small></span></span>${time('09:30', 'out', false)}`)}
  ${bubble('in', `周末一起去拍晚霞吧${time('09:30', 'in')}`)}
  </div>
  <div class="ibottom"><span class="ig dot">${icon('clip', 24)}</span><span class="ig ifield"><span>消息</span>${icon('smile', 24)}</span><span class="ig dot">${icon('mic', 24)}</span></div>`);

// ---------------------------------------------------------------- 配色和小元素
const bar = (title, colors) => { const list = [...new Set(colors)]; return `<div class="tone"><small>${title}</small><span>${list.map(c => `<i style="background:${c}"></i>`).join('')}</span><code>${list.map(c => c.slice(0, 7)).join(' ')}</code></div>`; };
const swatch = (theme, title) => {
  const c = theme.android;
  return `<section class="board ${theme.dark ? 'dark' : 'light'}" style="${vars(c)};--wall:${freeform(wallpaper(c), 180, 56)};--outg:${freeform(outGradient(c), 180, 56)}"><h2>${title}</h2>
  <div class="hero">${bubble('in', `收到的消息${time('09:26', 'in')}`)}${bubble('out', `自己的消息${time('09:27', 'out')}`)}</div>
  ${bar('强调色：底色、图标、文字', [c.telegram_color, c.featuredStickers_addButton, c.glass_tabSelectedText, c.telegram_color_text])}
  ${bar('聊天背景，四色动态渐变', wallpaper(c))}
  ${bar('自己的气泡，四色动态渐变', outGradient(c))}
  ${bar('底色：页面、列表、气泡、悬浮层', [c.windowBackgroundGray, c.windowBackgroundWhite, c.chat_inBubble, c.glass_targetMainTabs])}
  ${bar('文字：正文、次要、占位', [c.windowBackgroundWhiteBlackText, c.windowBackgroundWhiteGrayText, c.windowBackgroundWhiteHintText])}
  ${bar('群里的名字', ['Red', 'Orange', 'Green', 'Cyan', 'Blue', 'Violet', 'Pink'].map(n => c['avatar_nameInMessage' + n]))}</section>`;
};

function donut(colors, shares) {
  let at = 0;
  const arcs = shares.map((share, i) => {
    const [a, b] = [at, at += share].map(v => (v / 100) * 2 * Math.PI - Math.PI / 2);
    const mid = (a + b) / 2, p = (r, t) => `${60 + r * Math.cos(t)} ${60 + r * Math.sin(t)}`;
    return `<path d="M${p(57, a)}A57 57 0 ${share > 50 ? 1 : 0} 1 ${p(57, b)}L${p(31, b)}A31 31 0 ${share > 50 ? 1 : 0} 0 ${p(31, a)}Z" fill="${colors[i]}" stroke="var(--windowBackgroundWhite)" stroke-width="2.4"/>
      ${share > 9 ? `<text x="${60 + 44 * Math.cos(mid)}" y="${64 + 44 * Math.sin(mid)}">${share}%</text>` : ''}`;
  });
  return `<svg class="donut" width="150" height="150" viewBox="0 0 120 120">${arcs.join('')}<text class="sum" x="60" y="60">1.2</text><text class="unit" x="60" y="74">GB</text></svg>`;
}
const legend = (color, name, size) => `<span><i style="background:${color}"></i>${name}<small>${size}</small></span>`;

const elements = (theme, title) => {
  const c = theme.android, line = n => c['statisticChartLine_' + n];
  return `<section class="board ${theme.dark ? 'dark' : 'light'}" style="${vars(c)}"><h2>${title}</h2>
  <h3>默认头像、收藏夹、快拍圈和在线点</h3><div class="line">${['Red', 'Orange', 'Green', 'Cyan', 'Blue', 'Violet', 'Pink'].map((n, i) => avatar(n, '红橙绿青蓝紫粉'[i], 44)).join('')}${saved(44)}<span class="story">${avatar('Red', 'N', 44, '<u class="online"></u>')}</span></div>
  <h3>角标：未读、静音、提到我、文件夹</h3><div class="line">${badge(3)}${badge(12, 'mute')}${badge('@', 'at')}<span class="folders"><span class="on">全部<i>4</i></span><span>工作<i>11</i></span></span></div>
  <h3>勾选框、单选、开关</h3><div class="line"><span class="check on">${icon('tick', 16)}</span><span class="check"></span><span class="radio on"></span><span class="radio"></span><span class="switch on"></span><span class="switch"></span></div>
  <h3>按钮</h3><div class="line"><span class="btn">应用主题</span><span class="btn quiet">取消</span><span class="btn red">终止会话</span></div>
  <h3>存储空间</h3><div class="line usage">${donut([line('blue'), line('lightblue'), line('purple'), line('green'), line('golden')], [38, 26, 16, 12, 8])}
  <div class="legend">${legend(line('blue'), '视频', '456 MB')}${legend(line('lightblue'), '照片', '312 MB')}${legend(line('purple'), '音乐', '192 MB')}${legend(line('green'), '文件', '144 MB')}${legend(line('golden'), '其他', '96 MB')}</div></div>
  <h3>提示条</h3><div class="line"><span class="undo">${icon('trash', 20)}消息已删除<b>撤销</b></span></div></section>`;
};

// ---------------------------------------------------------------- 出图
const SHEETS = {
  rain: () => chatList(RAIN) + chat(RAIN) + settings(RAIN),
  dusk: () => chatList(DUSK) + chat(DUSK) + settings(DUSK),
  'rain-desktop': () => desktop(RAIN),
  'dusk-desktop': () => desktop(DUSK),
  ios: () => iosList(RAIN) + iosChat(RAIN) + iosList(DUSK) + iosChat(DUSK),
  compact: () => compact(RAIN) + compact(DUSK),
  details: () => details(RAIN) + details(DUSK),
  darkui: () => darkui(RAIN) + darkui(DUSK),
  swatch: () => swatch(RAIN, '复古雨云 Retro Raincloud') + swatch(DUSK, '黄昏 Dusk'),
  elements: () => elements(RAIN, '复古雨云 Retro Raincloud') + elements(DUSK, '黄昏 Dusk'),
};

// 气泡的轮廓：四个圆角，最后一条在底部伸出一个小尾巴
function outline(w, h, side, tail) {
  const r = Math.min(17, h / 2), b = w - 7;
  const d = tail
    ? `M${r} 0H${b - r}A${r} ${r} 0 0 1 ${b} ${r}V${h - 13}C${b} ${h - 7} ${b + 2.5} ${h - 3} ${b + 6.5} ${h - .8}C${b + 2} ${h + .3} ${b - 3} ${h - 1} ${b - 6} ${h - 3.5}C${b - 9} ${h - 1} ${b - 13} ${h} ${b - r} ${h}H${r}A${r} ${r} 0 0 1 0 ${h - r}V${r}A${r} ${r} 0 0 1 ${r} 0Z`
    : `M${r} 0H${b - r}A${r} ${r} 0 0 1 ${b} ${r}V${h - 7}A7 7 0 0 1 ${b - 7} ${h}H${r}A${r} ${r} 0 0 1 0 ${h - r}V${r}A${r} ${r} 0 0 1 ${r} 0Z`;
  if (side === 'out') return d;
  // 收到的消息左右镜像：把每个 x 换成 w - x，圆弧方向取反
  return d.replace(/([MLC])([^A-Z]*)/g, (_, c, args) => c + args.trim().split(/[ ,]+/).map((v, i) => (i % 2 ? v : w - v)).join(' '))
    .replace(/H([^A-Z]*)/g, (_, v) => 'H' + (w - v))
    .replace(/A([^A-Z]*)/g, (_, args) => { const [rx, ry, rot, big, sweep, x, y] = args.trim().split(/[ ,]+/); return `A${rx} ${ry} ${rot} ${big} ${1 - sweep} ${w - x} ${y}`; });
}

function render() {
  const only = decodeURIComponent(location.search.slice(1));
  for (const [name, draw] of Object.entries(SHEETS)) {
    if (only && only !== name) continue;
    document.body.insertAdjacentHTML('beforeend', `<div class="sheet" id="${name}">${draw()}</div>`);
  }
  for (const el of document.querySelectorAll('.bubble')) {
    const side = el.parentElement.classList.contains('out') ? 'out' : 'in';
    el.style.clipPath = `path("${outline(el.offsetWidth, el.offsetHeight, side, el.dataset.tail === '1')}")`;
    const screen = el.closest('.phone, .hero')?.getBoundingClientRect(), box = el.getBoundingClientRect();
    if (screen) {   // 自己的气泡露出的是整屏渐变里对应位置的那一块
      el.style.backgroundSize = `${screen.width}px ${screen.height}px`;
      el.style.backgroundPosition = `${screen.x - box.x}px ${screen.y - box.y}px`;
    }
  }
}
document.fonts.ready.then(render);
