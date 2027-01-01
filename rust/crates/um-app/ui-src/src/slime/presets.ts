/** g는 카드 위에 서는 작은 제목. 같은 제목끼리 이어서 둔다. */
export interface Preset { n: string; d: string; g?: string; a?: string; lay?: string; s?: Record<string, any> }
const glass = { mat: 'glass', tone: 'dark', clear: 60 };
/** 한 벌에 드는 값 전부. 앞서 고른 벌의 값이 남지 않게 프리셋마다 모두 채운다. 솟는 자리와 단축키 글쇠는 사람마다 달라 넣지 않는다. */
const kit = (s: Record<string, any>) => ({
  mode: 'box', open: 'hover', hotOn: true, hotAt: 'fixed', openView: 'glance', header: true,
  boxForm: 'slime', floatGap: 12, menuWay: 'cover', dockWay: 'behind', fitR: true, radius: 28, flare: 20, bounce: 55,
  tapForm: 'slime', tapShape: 'long', tapMark: 'none', tapSize: 100, tapGap: 6, tapOwn: false,
  mat: 'solid', tone: 'auto', clear: 0, blur: true, bgOn: false, glow: 40, glowW: 9,
  rings: 'both', main: 'fiveHour', mainPos: 'out', ov: 'sep', shape: 'full', th: 5, thSub: 60, cap: 'round', dir: 'cw', rtrack: true, pace: false, center: 'num', under: 'name', ringSize: 'm',
  mainColor: true, ringColor: 'ai', aiColors: {}, hoverColor: true, detailColor: 'ring', subMode: 'dark', subAmt: 45, warn: true, warnSub: true, w75: '#ffab2e', w90: '#ff5a4f',
  ...s
});
/** 여는 방법. 상자와 선 가운데 무엇을 보일지는 건드리지 않는다. */
const tap = (s: Record<string, any>) => ({ open: 'click', tapSize: 100, tapGap: 6, tapMark: 'none', ...s });
/** 고리의 생김새만. 무엇을 담을지는 `ringInfo`가 따로 정한다. */
const ringForm = (s: Record<string, any>) => ({ mainPos: 'out', ov: 'sep', shape: 'full', th: 5, thSub: 60, cap: 'round', dir: 'cw', rtrack: true, ...s });
const ringInfo = (s: Record<string, any>) => ({ rings: 'both', main: 'fiveHour', pace: false, center: 'num', under: 'name', ...s });
const warn = { warn: true, w75: '#ffab2e', w90: '#ff5a4f' }, safeWarn = { w75: '#f0e442', w90: '#d55e00' };
const one = (color: string, subMode: string) => ({ ringColor: 'one', color, subMode, subAmt: 45, ...warn });
const aiColor = (aiColors: Record<string, string>) => ({ ringColor: 'ai', aiColors, subMode: 'dark', subAmt: 45, ...warn });
const items = (itemColors: string[]) => ({ detailColor: 'item', itemColors });
/** 색 테마. AI별 색, 자세히 보기의 한도 색, 둘을 함께 바꾸는 상자 테마가 모두 이 목록 하나를 쓴다. */
const themes = [
  { n: 'sl.ai.vivid', d: 'sl.ai.vividNote', ai: { claude: '#f28ab2', gemini: '#4a82e8', antigravity: '#4fd6c8', codex: '#5cb84b', grok: '#dab2f4', muse: '#ffb870', kimi: '#8f7fe0' }, items: ['#4ab4b7', '#4a82e8', '#dab2f4', '#f0a3c0', '#a9cf6a'], warn: {} },
  { n: 'sl.ai.pastel', d: 'sl.ai.pastelNote', ai: { claude: '#f0a3c0', gemini: '#8ec5f0', antigravity: '#b9e6dc', codex: '#a9cf6a', grok: '#e3cfa6', muse: '#dab2f4', kimi: '#ffd0b0' }, items: ['#8ec5f0', '#a9cf6a', '#f0a3c0', '#e3cfa6', '#dab2f4'], warn: {} },
  { n: 'sl.ai.sea', d: 'sl.ai.seaNote', ai: { claude: '#4ab4b7', gemini: '#4a82e8', antigravity: '#2f8f6a', codex: '#8ec5f0', grok: '#c9e4f5', muse: '#2f6fb0', kimi: '#b9e6dc' }, items: ['#4ab4b7', '#8ec5f0', '#4a82e8', '#c9e4f5', '#2f9e9a'], warn: {} },
  { n: 'sl.ai.sunset', d: 'sl.ai.sunsetNote', ai: { claude: '#ff9e80', gemini: '#f0a3c0', antigravity: '#ffe08a', codex: '#dab2f4', grok: '#ffd0b0', muse: '#d46a9f', kimi: '#c98bd9' }, items: ['#ff9e80', '#f0a3c0', '#dab2f4', '#ffd0b0', '#d46a9f'], warn: {} },
  { n: 'sl.ai.forest', d: 'sl.ai.forestNote', ai: { claude: '#a9cf6a', gemini: '#4ab4b7', antigravity: '#6fc3a0', codex: '#409332', grok: '#e3cfa6', muse: '#c9d98a', kimi: '#2f6f5a' }, items: ['#a9cf6a', '#4ab4b7', '#e3cfa6', '#409332', '#9fae7a'], warn: {} },
  { n: 'sl.ai.berry', d: 'sl.ai.berryNote', ai: { claude: '#d46a9f', gemini: '#dab2f4', antigravity: '#7fb4f0', codex: '#8f7fe0', grok: '#f0a3c0', muse: '#b04fc0', kimi: '#f7c6dc' }, items: ['#d46a9f', '#8f7fe0', '#dab2f4', '#f0a3c0', '#7fb4f0'], warn: {} },
  { n: 'sl.ai.earth', d: 'sl.ai.earthNote', ai: { claude: '#d97857', gemini: '#e3cfa6', antigravity: '#6fa8a0', codex: '#c49a6c', grok: '#9fae7a', muse: '#8f6a5a', kimi: '#d9b86f' }, items: ['#d97857', '#e3cfa6', '#9fae7a', '#c49a6c', '#6fa8a0'], warn: {} },
  { n: 'sl.ai.marker', d: 'sl.ai.markerNote', ai: { claude: '#f7a6ff', gemini: '#7fc8ff', antigravity: '#ffb870', codex: '#7fe0a0', grok: '#f3f08a', muse: '#b9a6ff', kimi: '#ff9e9e' }, items: ['#7fc8ff', '#f7a6ff', '#7fe0a0', '#f3f08a', '#ffb870'], warn: {} },
  { n: 'sl.ai.mono', d: 'sl.ai.monoNote', ai: { claude: '#ffffff', gemini: '#c4c8ce', antigravity: '#e2e5ea', codex: '#959aa3', grok: '#6d727b', muse: '#aeb3bb', kimi: '#82878f' }, items: ['#ffffff', '#c4c8ce', '#959aa3', '#6d727b', '#e2e5e9'], warn: {} },
  { n: 'sl.ai.safe', d: 'sl.ai.safeNote', ai: { claude: '#56b4e9', gemini: '#e69f00', antigravity: '#f0e442', codex: '#009e73', grok: '#cc79a7', muse: '#0072b2', kimi: '#d55e00' }, items: ['#56b4e9', '#e69f00', '#009e73', '#cc79a7', '#ffffff'], warn: safeWarn }
];
export const presets: Record<string, Preset[]> = {
  "kit": [
    { n: 'slime.sizeM', d: 'sl.163', g: 'sl.g.start', lay: 'base', s: kit({}) },
    { n: 'sl.166', d: 'sl.167', g: 'sl.g.start', lay: 'base', s: kit({ mode: 'both' }) },
    { n: 'sl.164', d: 'sl.165', g: 'sl.g.start', lay: 'base', s: kit({ mode: 'line' }) },
    { n: 'sl.168', d: 'sl.169', g: 'sl.g.start', a: 'pressRound', lay: 'tools', s: kit({ open: 'click', tapForm: 'float', tapShape: 'round', tapMark: 'arrow' }) },
    { n: 'sl.171', d: 'sl.264', g: 'sl.g.mat', lay: 'base', s: kit({ ...glass }) },
    { n: 'sl.265', d: 'sl.266', g: 'sl.g.mat', lay: 'base', s: kit({ ...glass, tone: 'light' }) },
    { n: 'sl.k.float', d: 'sl.k.floatNote', g: 'sl.g.mat', lay: 'tools', s: kit({ ...glass, boxForm: 'float', tapForm: 'float' }) },
    { n: 'sl.184', d: 'sl.185', g: 'sl.g.mat', lay: 'tools', s: kit({ mat: 'bar', menuWay: 'below', th: 4 }) },
    { n: 'slime.sizeS', d: 'sl.170', g: 'sl.g.info', lay: 'rings', s: kit({ rings: 'fiveHour', th: 8, ringSize: 's' }) },
    { n: 'sl.176', d: 'sl.177', g: 'sl.g.info', lay: 'time', s: kit({ pace: true, th: 6, under: 'time' }) },
    { n: 'sl.178', d: 'sl.179', g: 'sl.g.info', lay: 'focus', s: kit({ rings: 'all', th: 4, thSub: 90 }) },
    { n: 'sl.180', d: 'sl.181', g: 'sl.g.info', lay: 'all', s: kit({ rings: 'all', th: 4, thSub: 90 }) },
    { n: 'sl.121', d: 'sl.175', g: 'sl.g.use', lay: 'tools', s: kit({ shape: 'gauge', th: 6, ringColor: 'one', color: '#4ab4b7', subMode: 'light', fitR: false, radius: 22, flare: 14, bounce: 0 }) },
    { n: 'sl.173', d: 'sl.174', g: 'sl.g.use', lay: 'rings', s: kit({ ov: 'over', th: 8, thSub: 40, ringColor: 'one', color: '#f0a3c0', fitR: false, radius: 34, flare: 36, bounce: 90 }) },
    { n: 'sl.186', d: 'sl.187', g: 'sl.g.use', a: 'mouse', lay: 'base', s: kit({ ...glass, open: 'off', hotAt: 'mouse' }) },
    { n: 'sl.190', d: 'sl.191', g: 'sl.g.use', lay: 'base', s: kit({ shape: 'seg', th: 6, ringColor: 'one', color: '#56b4e9', w75: '#f0e442', w90: '#d55e00' }) }
  ],
  "form": [
    { n: 'sl.005', d: 'sl.193', g: 'sl.g.mouse', a: 'slime', s: { open: 'hover' } },
    { n: 'sl.196', d: 'sl.197', g: 'sl.g.mouse', a: 'mod', s: { open: 'mod', modKey: 'alt' } },
    { n: 'sl.f.long', d: 'sl.195', g: 'sl.g.button', a: 'press', s: tap({ tapForm: 'slime', tapShape: 'long' }) },
    { n: 'sl.f.thin', d: 'sl.f.thinNote', g: 'sl.g.button', a: 'pressThin', s: tap({ tapForm: 'slime', tapShape: 'thin' }) },
    { n: 'sl.f.round', d: 'sl.f.roundNote', g: 'sl.g.button', a: 'pressRound', s: tap({ tapForm: 'float', tapShape: 'round', tapMark: 'arrow' }) },
    { n: 'sl.f.arrow', d: 'sl.f.arrowNote', g: 'sl.g.button', a: 'pressArrow', s: tap({ tapForm: 'float', tapShape: 'arrow' }) },
    { n: 'sl.198', d: 'sl.199', g: 'sl.g.keys', a: 'keys', s: { open: 'off', hotOn: true, hotAt: 'fixed' } },
    { n: 'sl.f.near', d: 'sl.f.nearNote', g: 'sl.g.keys', a: 'near', s: { open: 'off', hotOn: true, hotAt: 'near' } },
    { n: 'sl.200', d: 'sl.201', g: 'sl.g.keys', a: 'mouse', s: { open: 'off', hotOn: true, hotAt: 'mouse' } }
  ],
  "ring": [
    { n: 'slime.sizeM', d: 'sl.207', g: 'sl.g.place', s: ringForm({}) },
    { n: 'sl.208', d: 'sl.209', g: 'sl.g.place', s: ringForm({ mainPos: 'in', th: 6, thSub: 50 }) },
    { n: 'sl.210', d: 'sl.211', g: 'sl.g.place', s: ringForm({ ov: 'over', th: 8, thSub: 40 }) },
    { n: 'sl.212', d: 'sl.213', g: 'sl.g.place', s: ringForm({ ov: 'touch', thSub: 100 }) },
    { n: 'sl.214', d: 'sl.215', g: 'sl.g.line', s: ringForm({ th: 2.5, thSub: 100 }) },
    { n: 'sl.r.bold', d: 'sl.r.boldNote', g: 'sl.g.line', s: ringForm({ th: 8 }) },
    { n: 'sl.233', d: 'sl.234', g: 'sl.g.line', s: ringForm({ th: 6, thSub: 70, cap: 'butt' }) },
    { n: 'sl.231', d: 'sl.232', g: 'sl.g.line', s: ringForm({ th: 6, rtrack: false }) },
    { n: 'sl.121', d: 'sl.225', g: 'sl.g.form', s: ringForm({ shape: 'gauge', th: 6 }) },
    { n: 'sl.122', d: 'sl.226', g: 'sl.g.form', s: ringForm({ shape: 'seg', th: 6 }) }
  ],
  "info": [
    { n: 'slime.sizeM', d: 'sl.i.baseNote', s: ringInfo({}) },
    { n: 'sl.218', d: 'sl.219', s: ringInfo({ main: 'weekly' }) },
    { n: 'sl.i.five', d: 'sl.221', s: ringInfo({ rings: 'fiveHour' }) },
    { n: 'sl.220', d: 'sl.221', s: ringInfo({ rings: 'weekly' }) },
    { n: 'sl.222', d: 'sl.223', s: ringInfo({ rings: 'all' }) },
    { n: 'sl.227', d: 'sl.228', s: ringInfo({ center: 'time' }) },
    { n: 'sl.229', d: 'sl.230', s: ringInfo({ pace: true }) },
    { n: 'sl.i.bare', d: 'sl.i.bareNote', s: ringInfo({ center: 'none', under: 'none' }) }
  ],
  "color": [
    { n: 'sl.235', d: 'sl.236', g: 'sl.g.one', s: one('#ffffff', 'dark') },
    { n: 'sl.248', d: 'sl.249', g: 'sl.g.one', s: one('#ffffff', 'same') },
    { n: 'sl.241', d: 'sl.242', g: 'sl.g.one', s: one('#8ec5f0', 'dark') },
    { n: 'sl.239', d: 'sl.238', g: 'sl.g.one', s: one('#4a82e8', 'light') },
    { n: 'sl.237', d: 'sl.238', g: 'sl.g.one', s: one('#4ab4b7', 'light') },
    { n: 'sl.240', d: 'sl.238', g: 'sl.g.one', s: one('#409332', 'light') },
    { n: 'sl.243', d: 'sl.242', g: 'sl.g.one', s: one('#a9cf6a', 'dark') },
    { n: 'sl.247', d: 'sl.242', g: 'sl.g.one', s: one('#e3cfa6', 'dark') },
    { n: 'sl.246', d: 'sl.242', g: 'sl.g.one', s: one('#ee6c75', 'dark') },
    { n: 'sl.244', d: 'sl.242', g: 'sl.g.one', s: one('#f0a3c0', 'dark') },
    { n: 'sl.245', d: 'sl.242', g: 'sl.g.one', s: one('#dab2f4', 'dark') },
    { n: 'sl.190', d: 'sl.254', g: 'sl.g.one', s: { ...one('#56b4e9', 'dark'), ...safeWarn } },
    { n: 'sl.250', d: 'sl.251', g: 'sl.g.two', s: { ...one('#4ab4b7', 'custom'), sub1: '#4a82e8', sub2: '#dab2f4' } },
    { n: 'sl.252', d: 'sl.251', g: 'sl.g.two', s: { ...one('#8ec5f0', 'custom'), sub1: '#f0a3c0', sub2: '#e3cfa6' } },
    { n: 'sl.253', d: 'sl.251', g: 'sl.g.two', s: { ...one('#a9cf6a', 'custom'), sub1: '#e3cfa6', sub2: '#4ab4b7' } }
  ],
  "theme": [
    { n: 'sl.ai.app', d: 'sl.ai.appNote', s: { ...aiColor({}), detailColor: 'ring' } },
    ...themes.map(o => ({ n: o.n, d: o.d, s: { ...aiColor(o.ai), ...o.warn, ...items(o.items) } }))
  ],
  "ai": [
    { n: 'sl.ai.app', d: 'sl.ai.appNote', s: aiColor({}) },
    ...themes.map(o => ({ n: o.n, d: o.d, s: { ...aiColor(o.ai), ...o.warn } }))
  ],
  "detail": [
    { n: 'sl.dt.ring', d: 'sl.dt.ringNote', g: 'sl.g.follow', s: { detailColor: 'ring' } },
    { n: 'sl.dt.ai', d: 'sl.dt.aiNote', g: 'sl.g.follow', s: { detailColor: 'ai' } },
    { n: 'sl.dt.shade', d: 'sl.dt.shadeNote', g: 'sl.g.follow', s: { detailColor: 'shade' } },
    { n: 'sl.dt.sub', d: 'sl.dt.subNote', g: 'sl.g.follow', s: { detailColor: 'sub' } },
    ...themes.map(o => ({ n: o.n, d: o.d, g: 'sl.dt.clear', s: items(o.items) }))
  ],
  "box": [
    { n: 'slime.sizeM', d: 'sl.257', g: 'sl.formSlime', s: { boxForm: 'slime', fitR: true, radius: 28, flare: 20, bounce: 55 } },
    { n: 'sl.258', d: 'sl.259', g: 'sl.formSlime', s: { boxForm: 'slime', fitR: false, radius: 34, flare: 36, bounce: 90 } },
    { n: 'sl.260', d: 'sl.261', g: 'sl.formSlime', s: { boxForm: 'slime', fitR: false, radius: 22, flare: 14, bounce: 0 } },
    { n: 'sl.262', d: 'sl.263', g: 'sl.formSlime', s: { boxForm: 'slime', fitR: false, radius: 10, flare: 0, bounce: 15 } },
    { n: 'slime.sizeM', d: 'sl.257', g: 'sl.formFloat', s: { boxForm: 'float', fitR: true, radius: 28, floatGap: 12, bounce: 55 } },
    { n: 'sl.b.round', d: 'sl.b.roundNote', g: 'sl.formFloat', s: { boxForm: 'float', fitR: false, radius: 40, floatGap: 20, bounce: 90 } },
    { n: 'sl.b.near', d: 'sl.b.nearNote', g: 'sl.formFloat', s: { boxForm: 'float', fitR: false, radius: 22, floatGap: 4, bounce: 0 } },
    { n: 'sl.262', d: 'sl.263', g: 'sl.formFloat', s: { boxForm: 'float', fitR: false, radius: 10, floatGap: 12, bounce: 15 } }
  ],
  "mat": [
    { n: 'slime.matSolid', d: 'sl.solidNote', g: 'sl.g.plain', s: { mat: 'solid', bgOn: false, clear: 0, blur: true } },
    { n: 'sl.matThin', d: 'sl.matThinNote', g: 'sl.g.plain', s: { mat: 'solid', bgOn: false, clear: 35, blur: true } },
    { n: 'slime.matBar', d: 'sl.m.barNote', g: 'sl.g.plain', s: { mat: 'bar', clear: 0 } },
    { n: 'sl.171', d: 'sl.264', g: 'slime.matGlass', s: { ...glass, bgOn: false, glow: 40, glowW: 9 } },
    { n: 'sl.matDeep', d: 'sl.matDeepNote', g: 'slime.matGlass', s: { ...glass, clear: 15, bgOn: false, glow: 40, glowW: 9 } },
    { n: 'sl.m.shine', d: 'sl.m.shineNote', g: 'slime.matGlass', s: { ...glass, bgOn: false, glow: 140, glowW: 18 } },
    { n: 'sl.265', d: 'sl.266', g: 'slime.matGlass', s: { ...glass, tone: 'light', bgOn: false, glow: 40, glowW: 9 } }
  ],
  "lay": [
    {"n":"slime.sizeM","d":"sl.271","lay":"base"},
    {"n":"sl.272","d":"sl.273","lay":"rings"},
    {"n":"sl.274","d":"sl.275","lay":"tools"},
    {"n":"sl.276","d":"sl.277","lay":"time"},
    {"n":"sl.278","d":"sl.279","lay":"focus"},
    {"n":"sl.280","d":"sl.281","lay":"two"},
    {"n":"sl.282","d":"sl.283","lay":"trend"},
    {"n":"sl.180","d":"sl.284","lay":"all"}
  ]
};
