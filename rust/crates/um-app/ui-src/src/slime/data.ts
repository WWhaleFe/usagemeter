export interface SettingRow { special?: string; when?: string; type?: string; key?: string; label?: string; help?: string; options?: any[]; condition?: number; slot?: string }
export interface PageData { id: string; title: string; desc: string; sections: {title: string; rows: SettingRow[]}[] }
export const pageData: PageData[] = [
  { "id":"shape", "title":"sl.shapePage", "desc":"sl.shapeDesc", "sections":[
    {"title":"","rows":[
      {"special":"formPs"}
    ]},
    {"title":"sl.058","rows":[
      {"special":"cornerPs","condition":34}
    ]},
    {"title":"sl.cornerMove","rows":[
      {"type":"rng","key":"flare","label":"sl.089","help":"sl.090","options":[0,40,1,"pt"],"condition":34,"slot":"edge"},
      {"type":"rng","key":"floatGap","label":"sl.floatGap","help":"sl.floatGapNote","options":[4,80,1,"pt"],"condition":35,"slot":"edge"},
      {"type":"sw","key":"fitR","label":"sl.086","help":"sl.087"},
      {"type":"rng","key":"radius","label":"sl.088","help":"","options":[8,40,1,"pt"],"condition":18},
      {"type":"rng","key":"bounce","label":"sl.092","help":"sl.093","options":[0,100,5,"%"]}
    ]}
  ]},
  { "id":"buttons", "title":"sl.viewButtons", "desc":"set.desc.buttons", "sections":[
    {"title":"","rows":[
      {"type":"seg","key":"openView","label":"sl.openView","help":"sl.openViewNote","options":[["glance","slime.glance"],["simple","slime.simple"],["detail","slime.detail"]]},
      {"type":"sw","key":"header","label":"sl.094","help":"sl.095"},
      {"type":"seg","key":"headBtn","label":"sl.headBtn","help":"sl.headBtnNote","options":[["icon","sl.btnIcon"],["text","sl.btnText"]],"condition":32},
      {"type":"seg","key":"toolBtn","label":"sl.toolBtn","help":"sl.toolBtnNote","options":[["icon","sl.btnIcon"],["text","sl.btnText"]]}
    ]}
  ]},
  { "id":"look", "title":"slime.mat", "desc":"sl.matDesc", "sections":[
    {"title":"","rows":[
      {"special":"matPs"}
    ]},
    {"title":"sl.077","rows":[
      {"type":"sw","key":"bgOn","label":"sl.bgOn","help":"sl.bgOnNote","condition":40},
      {"type":"col","key":"bgc","label":"sl.bg","help":"","options":[["bg","sl.bg"]],"condition":41},
      {"type":"seg","key":"tone","label":"sl.078","help":"","options":[["auto","sl.079"],["dark","sl.080"],["light","sl.081"]],"condition":15},
      {"type":"rng","key":"clear","label":"sl.082","help":"sl.083","options":[0,60,1,"%"],"condition":16},
      {"type":"sw","key":"blur","label":"sl.084","help":"sl.085","condition":17},
      {"type":"rng","key":"glow","label":"sl.glow","help":"sl.glowNote","options":[0,200,5,"%"],"condition":31},
      {"type":"rng","key":"glowW","label":"sl.glowW","help":"sl.glowWNote","options":[2,30,1,"pt"],"condition":30}
    ]}
  ]},
  { "id":"ringShape", "title":"set.page.ringShape", "desc":"set.desc.ringShape", "sections":[
    {"title":"","rows":[
      {"special":"ringPv"}
    ]},
    {"title":"sl.118","rows":[
      {"type":"seg","key":"ringSize","label":"slime.size","help":"sl.099","options":[["m","slime.sizeM"],["s","slime.sizeS"],["xs","slime.sizeXs"]]},
      {"type":"seg","key":"shape","label":"sl.119","help":"","options":[["full","sl.120"],["gauge","sl.121"],["seg","sl.122"]]},
      {"type":"rng","key":"th","label":"sl.123","help":"","options":[2,10,0.5,"pt"]},
      {"type":"seg","key":"cap","label":"sl.124","help":"","options":[["round","sl.125"],["butt","sl.126"]],"condition":23},
      {"type":"seg","key":"dir","label":"sl.127","help":"","options":[["cw","sl.128"],["ccw","sl.129"]]},
      {"type":"sw","key":"rtrack","label":"sl.130","help":""}
    ]},
    {"title":"sl.110","rows":[
      {"type":"seg","key":"ov","label":"sl.111","help":"","options":[["sep","sl.070"],["touch","sl.069"],["over","sl.112"]],"condition":20},
      {"type":"seg","key":"mainPos","label":"sl.113","help":"","options":[["out","sl.114"],["in","sl.115"]],"condition":21},
      {"type":"rng","key":"thSub","label":"sl.116","help":"sl.117","options":[20,120,5,"%"],"condition":22}
    ]}
  ]},
  { "id":"ringInfo", "title":"set.page.ringInfo", "desc":"set.desc.ringInfo", "sections":[
    {"title":"","rows":[
      {"special":"ringPv"}
    ]},
    {"title":"sl.100","rows":[
      {"type":"seg","key":"rings","label":"sl.096","help":"","options":[["fiveHour","subItems.kind5h"],["weekly","slime.weekly"],["both","sl.101"],["all","sl.102"]]},
      {"type":"seg","key":"main","label":"sl.103","help":"sl.104","options":[["fiveHour","subItems.kind5h"],["weekly","slime.weekly"]],"condition":19},
      {"type":"sw","key":"pace","label":"sl.108","help":"sl.109"}
    ]},
    {"title":"sl.152","rows":[
      {"type":"seg","key":"center","label":"sl.153","help":"","options":[["num","sl.154"],["time","sl.155"],["none","cap.none"]]},
      {"type":"seg","key":"under","label":"sl.156","help":"sl.157","options":[["name","sl.158"],["time","sl.155"],["none","cap.none"]]}
    ]}
  ]},
  { "id":"ringColor", "title":"set.page.ringColor", "desc":"set.desc.ringColor", "sections":[
    {"title":"","rows":[
      {"special":"ringPv"}
    ]},
    {"title":"sl.131","rows":[
      {"type":"sw","key":"mainColor","label":"sl.mainColor","help":"sl.mainColorNote"},
      {"type":"seg","key":"ringColor","condition":29,"label":"sl.132","help":"","options":[["one","sl.133"],["ai","sl.134"]]},
      {"special":"swatch","condition":47},
      {"type":"sw","key":"hoverColor","label":"sl.hoverColor","help":"sl.hoverColorNote"},
      {"type":"seg","key":"subMode","label":"sl.135","help":"sl.136","options":[["light","sl.137"],["dark","sl.138"],["same","sl.139"],["custom","sl.140"]],"condition":24},
      {"type":"rng","key":"subAmt","label":"sl.141","help":"","options":[10,80,5,"%"],"condition":25,"slot":"sub"},
      {"type":"col","key":"subc","label":"sl.142","help":"","options":[["sub1","sl.143"],["sub2","sl.144"]],"condition":26,"slot":"sub"}
    ]},
    {"title":"sl.145","rows":[
      {"type":"sw","key":"warn","label":"sl.146","help":"sl.147"},
      {"type":"col","key":"wc","label":"sl.148","help":"","options":[["w75","sl.149"],["w90","sl.150"]],"condition":27},
      {"type":"sw","key":"warnSub","label":"sl.151","help":"","condition":28}
    ]}
  ]},
  { "id":"open", "title":"slime.open", "desc":"set.desc.open", "sections":[
    {"title":"sl.003","rows":[
      {"type":"seg","key":"open","label":"sl.004","help":"","options":[["hover","sl.005"],["click","sl.006"],["mod","sl.007"],["card","hover.way.card"],["off","sl.008"]]},
      {"type":"rng","key":"delay","label":"sl.015","help":"sl.016","options":[0,600,20,"ms"],"condition":1,"slot":"wait"},
      {"type":"sel","key":"modKey","label":"sl.009","help":"sl.010","options":[["alt","sl.011"],["ctrl","sl.012"],["meta","sl.013"],["shift","sl.014"]],"condition":0,"slot":"wait"},
      {"type":"sw","key":"glide","label":"sl.017","help":"sl.018","condition":2}
    ]},
    {"title":"sl.019","rows":[
      {"type":"sw","key":"hotOn","label":"sl.020","help":"sl.021"},
      {"type":"sel","key":"hotkey","label":"sl.022","help":"","options":[["ctrl","sl.023"],["alt","sl.024"],["tick","sl.025"]],"condition":3},
      {"type":"seg","key":"hotAt","label":"sl.026","help":"","options":[["fixed","sl.027"],["mouse","sl.028"],["near","sl.029"]],"condition":4},
      {"type":"sel","key":"hotPlace","label":"sl.027","help":"","options":[["t","cap.upShort"],["b","cap.downShort"],["l","cap.leftEnd"],["r","cap.rightEnd"],["tl","sl.030"],["tr","sl.031"],["bl","sl.032"],["br","sl.033"]],"condition":5},
      {"type":"rng","key":"hotPos","label":"sl.034","help":"sl.035","options":[5,95,1,"%"],"condition":6}
    ]}
  ]},
  { "id":"tap", "title":"sl.tap", "desc":"set.desc.tap", "sections":[
    {"title":"","rows":[
      {"special":"tapPs","condition":36}
    ]},
    {"title":"","rows":[
      {"type":"seg","key":"tapMark","label":"sl.tapMark","help":"sl.tapMarkNote","options":[["none","cap.none"],["arrow","sl.tapArrow"],["dots","sl.tapDots"]],"condition":37},
      {"type":"seg","key":"tapForm","label":"sl.tapForm","help":"sl.tapFormNote","options":[["slime","sl.tapSlime"],["float","sl.tapFloat"]],"condition":36},
      {"type":"rng","key":"tapSize","label":"sl.tapSize","help":"","options":[60,180,5,"%"],"condition":36},
      {"type":"rng","key":"tapGap","label":"sl.floatGap","help":"","options":[2,24,1,"pt"],"condition":38},
      {"type":"sw","key":"tapOwn","label":"sl.tapOwn","help":"sl.tapOwnNote","condition":36},
      {"type":"col","key":"tapc","label":"sl.tapColor","help":"","options":[["tapColor","sl.tapColor"]],"condition":42},
      {"type":"rng","key":"tapClear","label":"sl.tapClear","help":"","options":[0,60,1,"%"],"condition":42}
    ]}
  ]},
  { "id":"close", "title":"set.page.close", "desc":"set.desc.close", "sections":[
    {"title":"","rows":[
      {"type":"rng","key":"closeDelay","label":"sl.040","help":"sl.040h","options":[0,10,0.5,"set.sec",1000],"condition":7},
      {"type":"sw","key":"escOn","label":"sl.041","help":"sl.042"},
      {"type":"sw","key":"delOn","label":"sl.043","help":"sl.044"}
    ]},
    {"title":"sl.045","rows":[
      {"type":"sw","key":"dragOff","label":"sl.046","help":""},
      {"type":"sw","key":"full","label":"sl.047","help":""},
      {"type":"sw","key":"menuAway","label":"sl.048","help":""}
    ]}
  ]},
  { "id":"place", "title":"set.page.place", "desc":"set.desc.place", "sections":[
    {"title":"sl.spot.btn","rows":[
      {"type":"seg","key":"tapAt","label":"sl.spot.where","help":"sl.spot.whereNote","options":[["edge","sl.spot.edge"],["spot","sl.spot.one"]]},
      {"special":"map"},
      {"type":"rng","key":"tapPos","label":"sl.034","help":"sl.035","options":[0,100,1,"%"],"condition":43}
    ]},
    {"title":"sl.spot.box","rows":[
      {"type":"seg","key":"posMode","label":"sl.spot.open","help":"sl.spot.openNote","options":[["cursor","sl.spot.same"],["fixed","sl.spot.side"],["spot","sl.spot.apart"]]},
      {"type":"sel","key":"boxPlace","label":"sl.027","help":"","options":[["t","cap.upShort"],["b","cap.downShort"],["l","cap.leftEnd"],["r","cap.rightEnd"],["tl","sl.030"],["tr","sl.031"],["bl","sl.032"],["br","sl.033"]],"condition":44},
      {"type":"rng","key":"pos","label":"sl.055","help":"sl.035","options":[5,95,1,"%"],"condition":8,"slot":"at"},
      {"type":"rng","key":"boxPos","label":"sl.034","help":"sl.035","options":[0,100,1,"%"],"condition":45,"slot":"at"}
    ]},
    {"title":"sl.spot.corner","rows":[
      {"type":"rng","key":"corner","label":"sl.056","help":"sl.057","options":[80,400,10,"pt"],"condition":46},
      {"type":"sw","key":"cornerQuiet","label":"sl.quiet","help":"sl.quietNote","condition":39},
      {"type":"sw","key":"hotAway","label":"sl.hotAway","help":"sl.hotAwayNote","condition":33}
    ]},
    {"title":"sl.059","rows":[
      {"type":"seg","key":"notch","label":"sl.060","help":"","options":[["side","sl.061"],["hide","sl.062"],["over","sl.063"]],"condition":9},
      {"type":"rng","key":"notchGap","label":"sl.064","help":"sl.065","options":[0,240,4,"pt"],"condition":10}
    ]}
  ]},
  { "id":"bars", "title":"set.page.bars", "desc":"set.desc.bars", "sections":[
    {"title":"zone.menuBar","rows":[
      {"special":"menuPs","condition":34}
    ]},
    {"title":"sl.074","rows":[
      {"special":"dockPs","condition":34}
    ]}
  ]}
];
/** 지금 값으로 쓰이는 줄인가. 선 옆 정보 카드를 쓰는 동안에는 상자가 꺼져 있어 상자를 여는 설정이 쓰이지 않는다. */
export const usable = (page: string, r: SettingRow, s: Record<string, any>, device: string) =>
  (!['open', 'tap'].includes(page) || s.mode !== 'line' || r.key === 'open') && (r.condition === undefined || conditions[r.condition](s, device));
/** 이 기기에 아예 없는 줄(맥의 유리·핫코너, 노치). */
export const absent = (r: SettingRow, device: string) =>
  r.condition !== undefined && [...(device === 'win' ? [15, 17, 30, 31, 33] : []), ...(device === 'notch' ? [] : [9, 10])].includes(r.condition);
/** 화면에 놓을 줄. 값을 바꿔도 줄 수와 자리가 그대로라 쓰이지 않는 줄은 off로만 알린다. 같은 slot끼리는 한 자리를 나눠 쓴다. */
export function lay(page: string, rows: SettingRow[], s: Record<string, any>, device: string) {
  const all = rows.filter(r => !absent(r, device)).map(row => ({ row, off: !usable(page, row, s, device) }));
  return all.filter((o, i) => {
    if (!o.row.slot) return true;
    const same = all.filter(x => x.row.slot === o.row.slot);
    return o === (same.find(x => !x.off) ?? same[0]);
  });
}
export const conditions: ((s: Record<string, any>, device: string) => boolean)[] = [(s: Record<string, any>, device: string)=>s.open==='mod',
(s: Record<string, any>, device: string)=>s.open==='hover',
(s: Record<string, any>, device: string)=>s.open!=='off',
(s: Record<string, any>, device: string)=>s.hotOn,
(s: Record<string, any>, device: string)=>s.hotOn,
(s: Record<string, any>, device: string)=>s.hotOn&&s.hotAt==='fixed',
(s: Record<string, any>, device: string)=>s.hotOn&&s.hotAt==='fixed'&&s.hotPlace.length<2,
(s: Record<string, any>, device: string)=>s.closeBy==='leave',
(s: Record<string, any>, device: string)=>s.posMode==='fixed',
(s: Record<string, any>,device: string)=>device==='notch'&&s.boxForm!=='float',
(s: Record<string, any>,device: string)=>device==='notch'&&s.notch!=='over'&&s.boxForm!=='float',
(s: Record<string, any>,device: string)=>device==='island'&&s.mat!=='bar',
(s: Record<string, any>,device: string)=>device==='island'&&s.isl==='swallow'&&s.mat!=='bar',
(s: Record<string, any>,device: string)=>device==='island',
(s: Record<string, any>,device: string)=>device==='island',
(s: Record<string, any>,device: string)=>s.mat==='glass'&&!s.bgOn&&device!=='win',
(s: Record<string, any>, device: string)=>s.mat!=='bar'||device!=='win',
(s: Record<string, any>, device: string)=>s.mat==='solid'&&s.clear>0&&device!=='win',
(s: Record<string, any>, device: string)=>!s.fitR,
(s: Record<string, any>, device: string)=>s.rings==='both'||s.rings==='all',
(s: Record<string, any>, device: string)=>s.rings==='both'||s.rings==='all',
(s: Record<string, any>, device: string)=>(s.rings==='both'||s.rings==='all')&&s.ov!=='over',
(s: Record<string, any>, device: string)=>s.rings==='both'||s.rings==='all',
(s: Record<string, any>, device: string)=>s.shape!=='seg',
(s: Record<string, any>, device: string)=>s.mainColor&&(s.rings==='both'||s.rings==='all'),
(s: Record<string, any>, device: string)=>s.mainColor&&(s.rings==='both'||s.rings==='all')&&(s.subMode==='light'||s.subMode==='dark'),
(s: Record<string, any>, device: string)=>s.mainColor&&(s.rings==='both'||s.rings==='all')&&s.subMode==='custom',
(s: Record<string, any>, device: string)=>s.warn,
(s: Record<string, any>, device: string)=>s.warn&&(s.rings==='both'||s.rings==='all'),
(s: Record<string, any>, device: string)=>s.mainColor,
(s: Record<string, any>, device: string)=>s.mat!=='solid'&&device!=='win'&&s.glow>0,
(s: Record<string, any>, device: string)=>s.mat!=='solid'&&device!=='win',
(s: Record<string, any>)=>s.header,
(s: Record<string, any>, device: string)=>device!=='win',
(s: Record<string, any>)=>s.boxForm!=='float',
(s: Record<string, any>)=>s.boxForm==='float',
(s: Record<string, any>)=>s.open==='click',
(s: Record<string, any>)=>s.open==='click'&&(s.tapShape==='long'||s.tapShape==='round'),
(s: Record<string, any>)=>s.open==='click'&&s.tapForm==='float',
(s: Record<string, any>)=>s.tapAt!=='spot'&&['tl','tr','bl','br'].some(p => !s.places.includes(p) || Object.values(s.placeOff as Record<string, string[]>).some(o => o.includes(p))),
(s: Record<string, any>)=>s.mat!=='bar',
(s: Record<string, any>)=>s.mat!=='bar'&&s.bgOn,
(s: Record<string, any>)=>s.open==='click'&&s.tapOwn,
(s: Record<string, any>)=>s.tapAt==='spot'&&s.tapPlace.length<2,
(s: Record<string, any>)=>s.posMode==='spot',
(s: Record<string, any>)=>s.posMode==='spot'&&s.boxPlace.length<2,
(s: Record<string, any>)=>s.tapAt!=='spot',
(s: Record<string, any>)=>s.mainColor&&s.ringColor==='one'];
