export interface Preset { n: string; d: string; a?: string; lay?: string; s?: Record<string, any> }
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
export const presets: Record<string, Preset[]> = {
  "kit": [
    { n: 'slime.sizeM', d: 'sl.163', lay: 'base', s: kit({}) },
    { n: 'sl.166', d: 'sl.167', lay: 'base', s: kit({ mode: 'both' }) },
    { n: 'sl.164', d: 'sl.165', lay: 'base', s: kit({ mode: 'line' }) },
    { n: 'sl.168', d: 'sl.169', a: 'pressRound', lay: 'tools', s: kit({ open: 'click', tapForm: 'float', tapShape: 'round', tapMark: 'arrow' }) },
    { n: 'sl.171', d: 'sl.264', lay: 'base', s: kit({ ...glass }) },
    { n: 'sl.182', d: 'sl.183', lay: 'base', s: kit({ ...glass, tone: 'light' }) },
    { n: 'sl.k.float', d: 'sl.k.floatNote', lay: 'tools', s: kit({ ...glass, boxForm: 'float', tapForm: 'float' }) },
    { n: 'sl.184', d: 'sl.185', lay: 'tools', s: kit({ mat: 'bar', menuWay: 'below', th: 4 }) },
    { n: 'slime.sizeS', d: 'sl.170', lay: 'rings', s: kit({ rings: 'fiveHour', th: 8, ringSize: 's' }) },
    { n: 'sl.176', d: 'sl.177', lay: 'time', s: kit({ pace: true, th: 6, under: 'time' }) },
    { n: 'sl.178', d: 'sl.179', lay: 'focus', s: kit({ rings: 'all', th: 4, thSub: 90 }) },
    { n: 'sl.180', d: 'sl.181', lay: 'all', s: kit({ rings: 'all', th: 4, thSub: 90 }) },
    { n: 'sl.121', d: 'sl.175', lay: 'tools', s: kit({ shape: 'gauge', th: 6, ringColor: 'one', color: '#4ab4b7', subMode: 'light', fitR: false, radius: 22, flare: 14, bounce: 0 }) },
    { n: 'sl.173', d: 'sl.174', lay: 'rings', s: kit({ ov: 'over', th: 8, thSub: 40, ringColor: 'one', color: '#f0a3c0', fitR: false, radius: 34, flare: 36, bounce: 90 }) },
    { n: 'sl.186', d: 'sl.187', a: 'mouse', lay: 'base', s: kit({ ...glass, open: 'off', hotAt: 'mouse' }) },
    { n: 'sl.190', d: 'sl.191', lay: 'base', s: kit({ shape: 'seg', th: 6, ringColor: 'one', color: '#56b4e9', w75: '#f0e442', w90: '#d55e00' }) }
  ],
  "form": [
    { n: 'sl.005', d: 'sl.193', a: 'slime', s: { open: 'hover' } },
    { n: 'sl.f.long', d: 'sl.195', a: 'press', s: tap({ tapForm: 'slime', tapShape: 'long' }) },
    { n: 'sl.f.round', d: 'sl.f.roundNote', a: 'pressRound', s: tap({ tapForm: 'float', tapShape: 'round', tapMark: 'arrow' }) },
    { n: 'sl.f.arrow', d: 'sl.f.arrowNote', a: 'pressArrow', s: tap({ tapForm: 'float', tapShape: 'arrow' }) },
    { n: 'sl.196', d: 'sl.197', a: 'mod', s: { open: 'mod', modKey: 'alt' } },
    { n: 'sl.198', d: 'sl.199', a: 'keys', s: { open: 'off', hotOn: true, hotAt: 'fixed' } },
    { n: 'sl.f.near', d: 'sl.f.nearNote', a: 'near', s: { open: 'off', hotOn: true, hotAt: 'near' } },
    { n: 'sl.200', d: 'sl.201', a: 'mouse', s: { open: 'off', hotOn: true, hotAt: 'mouse' } }
  ],
  "ring": [
    {"n":"slime.sizeM","d":"sl.207","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"sep","shape":"full","th":5,"thSub":60,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.208","d":"sl.209","s":{"rings":"both","main":"fiveHour","mainPos":"in","ov":"sep","shape":"full","th":6,"thSub":50,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.210","d":"sl.211","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"over","shape":"full","th":8,"thSub":40,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.212","d":"sl.213","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"touch","shape":"full","th":5,"thSub":100,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.214","d":"sl.215","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"sep","shape":"full","th":2.5,"thSub":100,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.216","d":"sl.217","s":{"rings":"fiveHour","main":"fiveHour","mainPos":"out","ov":"sep","shape":"full","th":8,"thSub":60,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.218","d":"sl.219","s":{"rings":"both","main":"weekly","mainPos":"out","ov":"sep","shape":"full","th":5,"thSub":60,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.220","d":"sl.221","s":{"rings":"weekly","main":"fiveHour","mainPos":"out","ov":"sep","shape":"full","th":6,"thSub":60,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.222","d":"sl.223","s":{"rings":"all","main":"fiveHour","mainPos":"out","ov":"sep","shape":"full","th":4,"thSub":90,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.224","d":"sl.209","s":{"rings":"all","main":"fiveHour","mainPos":"in","ov":"touch","shape":"full","th":4,"thSub":90,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.121","d":"sl.225","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"sep","shape":"gauge","th":6,"thSub":60,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.122","d":"sl.226","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"sep","shape":"seg","th":6,"thSub":60,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"num"}},
    {"n":"sl.227","d":"sl.228","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"sep","shape":"full","th":4,"thSub":60,"cap":"round","dir":"cw","rtrack":true,"pace":false,"center":"time"}},
    {"n":"sl.229","d":"sl.230","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"sep","shape":"full","th":6,"thSub":60,"cap":"round","dir":"cw","rtrack":true,"pace":true,"center":"num"}},
    {"n":"sl.231","d":"sl.232","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"sep","shape":"full","th":6,"thSub":60,"cap":"round","dir":"cw","rtrack":false,"pace":false,"center":"num"}},
    {"n":"sl.233","d":"sl.234","s":{"rings":"both","main":"fiveHour","mainPos":"out","ov":"sep","shape":"full","th":6,"thSub":70,"cap":"butt","dir":"cw","rtrack":true,"pace":false,"center":"num"}}
  ],
  "color": [
    {"n":"sl.235","d":"sl.236","s":{"ringColor":"one","subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#ffffff"}},
    {"n":"sl.237","d":"sl.238","s":{"ringColor":"one","subMode":"light","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#4ab4b7"}},
    {"n":"sl.239","d":"sl.238","s":{"ringColor":"one","subMode":"light","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#4a82e8"}},
    {"n":"sl.240","d":"sl.238","s":{"ringColor":"one","subMode":"light","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#409332"}},
    {"n":"sl.241","d":"sl.242","s":{"ringColor":"one","subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#8ec5f0"}},
    {"n":"sl.243","d":"sl.242","s":{"ringColor":"one","subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#a9cf6a"}},
    {"n":"sl.244","d":"sl.242","s":{"ringColor":"one","subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#f0a3c0"}},
    {"n":"sl.245","d":"sl.242","s":{"ringColor":"one","subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#dab2f4"}},
    {"n":"sl.246","d":"sl.242","s":{"ringColor":"one","subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#ee6c75"}},
    {"n":"sl.247","d":"sl.242","s":{"ringColor":"one","subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#e3cfa6"}},
    {"n":"sl.248","d":"sl.249","s":{"ringColor":"one","subMode":"same","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#ffffff"}},
    {"n":"sl.250","d":"sl.251","s":{"ringColor":"one","subMode":"custom","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#4ab4b7","sub1":"#4a82e8","sub2":"#dab2f4"}},
    {"n":"sl.252","d":"sl.251","s":{"ringColor":"one","subMode":"custom","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#8ec5f0","sub1":"#f0a3c0","sub2":"#e3cfa6"}},
    {"n":"sl.253","d":"sl.251","s":{"ringColor":"one","subMode":"custom","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f","color":"#a9cf6a","sub1":"#e3cfa6","sub2":"#4ab4b7"}},
    {"n":"sl.190","d":"sl.254","s":{"ringColor":"one","subMode":"dark","subAmt":45,"warn":true,"w75":"#f0e442","w90":"#d55e00","color":"#56b4e9"}}
  ],
  "ai": [
    {"n":"sl.ai.app","d":"sl.ai.appNote","s":{"ringColor":"ai","aiColors":{},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.vivid","d":"sl.ai.vividNote","s":{"ringColor":"ai","aiColors":{"claude":"#f28ab2","gemini":"#4a82e8","antigravity":"#4fd6c8","codex":"#5cb84b","grok":"#dab2f4"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.pastel","d":"sl.ai.pastelNote","s":{"ringColor":"ai","aiColors":{"claude":"#f0a3c0","gemini":"#8ec5f0","antigravity":"#b9e6dc","codex":"#a9cf6a","grok":"#e3cfa6"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.sea","d":"sl.ai.seaNote","s":{"ringColor":"ai","aiColors":{"claude":"#4ab4b7","gemini":"#4a82e8","antigravity":"#2f8f6a","codex":"#8ec5f0","grok":"#c9e4f5"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.sunset","d":"sl.ai.sunsetNote","s":{"ringColor":"ai","aiColors":{"claude":"#ff9e80","gemini":"#f0a3c0","antigravity":"#ffe08a","codex":"#dab2f4","grok":"#ffd0b0"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.forest","d":"sl.ai.forestNote","s":{"ringColor":"ai","aiColors":{"claude":"#a9cf6a","gemini":"#4ab4b7","antigravity":"#6fc3a0","codex":"#409332","grok":"#e3cfa6"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.berry","d":"sl.ai.berryNote","s":{"ringColor":"ai","aiColors":{"claude":"#d46a9f","gemini":"#dab2f4","antigravity":"#7fb4f0","codex":"#8f7fe0","grok":"#f0a3c0"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.earth","d":"sl.ai.earthNote","s":{"ringColor":"ai","aiColors":{"claude":"#d97857","gemini":"#e3cfa6","antigravity":"#6fa8a0","codex":"#c49a6c","grok":"#9fae7a"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.marker","d":"sl.ai.markerNote","s":{"ringColor":"ai","aiColors":{"claude":"#f7a6ff","gemini":"#7fc8ff","antigravity":"#ffb870","codex":"#7fe0a0","grok":"#f3f08a"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.mono","d":"sl.ai.monoNote","s":{"ringColor":"ai","aiColors":{"claude":"#ffffff","gemini":"#c4c8ce","antigravity":"#e2e5ea","codex":"#959aa3","grok":"#6d727b"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#ffab2e","w90":"#ff5a4f"}},
    {"n":"sl.ai.safe","d":"sl.ai.safeNote","s":{"ringColor":"ai","aiColors":{"claude":"#56b4e9","gemini":"#e69f00","antigravity":"#f0e442","codex":"#009e73","grok":"#cc79a7"},"subMode":"dark","subAmt":45,"warn":true,"w75":"#f0e442","w90":"#d55e00"}}
  ],
  "detail": [
    {"n":"sl.dt.ring","d":"sl.dt.ringNote","s":{"detailColor":"ring"}},
    {"n":"sl.dt.ai","d":"sl.dt.aiNote","s":{"detailColor":"ai"}},
    {"n":"sl.dt.shade","d":"sl.dt.shadeNote","s":{"detailColor":"shade"}},
    {"n":"sl.dt.sub","d":"sl.dt.subNote","s":{"detailColor":"sub"}},
    {"n":"sl.dt.clear","d":"sl.dt.itemNote","s":{"detailColor":"item","itemColors":["#4ab4b7","#4a82e8","#dab2f4","#f0a3c0","#a9cf6a"]}},
    {"n":"sl.dt.soft","d":"sl.ai.pastelNote","s":{"detailColor":"item","itemColors":["#8ec5f0","#a9cf6a","#f0a3c0","#e3cfa6","#dab2f4"]}},
    {"n":"sl.ai.sea","d":"sl.ai.seaNote","s":{"detailColor":"item","itemColors":["#4ab4b7","#8ec5f0","#4a82e8","#c9e4f5","#2f9e9a"]}},
    {"n":"sl.ai.sunset","d":"sl.ai.sunsetNote","s":{"detailColor":"item","itemColors":["#ff9e80","#f0a3c0","#dab2f4","#ffd0b0","#d46a9f"]}},
    {"n":"sl.ai.forest","d":"sl.ai.forestNote","s":{"detailColor":"item","itemColors":["#a9cf6a","#4ab4b7","#e3cfa6","#409332","#9fae7a"]}},
    {"n":"sl.ai.mono","d":"sl.ai.monoNote","s":{"detailColor":"item","itemColors":["#ffffff","#c4c8ce","#959aa3","#6d727b","#e2e5e9"]}},
    {"n":"sl.ai.safe","d":"sl.ai.safeNote","s":{"detailColor":"item","itemColors":["#56b4e9","#e69f00","#009e73","#cc79a7","#ffffff"]}}
  ],
  "box": [
    {"n":"slime.sizeM","d":"sl.257","s":{"fitR":true,"radius":28,"flare":20,"bounce":55}},
    {"n":"sl.258","d":"sl.259","s":{"fitR":false,"radius":34,"flare":36,"bounce":90}},
    {"n":"sl.260","d":"sl.261","s":{"fitR":false,"radius":22,"flare":14,"bounce":0}},
    {"n":"sl.262","d":"sl.263","s":{"fitR":false,"radius":10,"flare":0,"bounce":15}}
  ],
  "mat": [
    {"n":"slime.matSolid","d":"sl.solidNote","s":{"mat":"solid","clear":0,"blur":true}},
    {"n":"sl.matThin","d":"sl.matThinNote","s":{"mat":"solid","clear":35,"blur":true}},
    {"n":"sl.171","d":"sl.264","s":{"mat":"glass","tone":"dark","clear":60,"glow":40,"glowW":9}},
    {"n":"sl.265","d":"sl.266","s":{"mat":"glass","tone":"light","clear":60,"glow":40,"glowW":9}},
    {"n":"sl.matDeep","d":"sl.matDeepNote","s":{"mat":"glass","tone":"dark","clear":15,"glow":40,"glowW":9}},
    {"n":"sl.m.shine","d":"sl.m.shineNote","s":{"mat":"glass","tone":"dark","clear":60,"glow":140,"glowW":18}},
    {"n":"slime.matBar","d":"sl.m.barNote","s":{"mat":"bar","clear":0}}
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
