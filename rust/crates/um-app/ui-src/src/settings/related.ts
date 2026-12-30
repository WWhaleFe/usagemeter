import { ui } from '../lib/api.svelte';
import { pageData, conditions, type SettingRow } from '../slime/data';
import { device } from '../slime/config.svelte';
import type { Config } from '../slime/art';

/** 카드로 고르거나 다른 화면에 있어 data.ts에 줄이 없는 설정. home은 제자리 화면이다. */
const cards: (SettingRow & { home: string; on?: (s: Config) => boolean })[] = [
  { home: 'general', type: 'seg', key: 'mode', label: 'set.visible', options: [['box', 'set.mode.box'], ['both', 'set.mode.both'], ['line', 'set.mode.line']] },
  { home: 'general', type: 'seg', key: 'barFillMode', label: 'set.fill', help: 'set.fillNote', options: [['remaining', 'sl.106'], ['used', 'sl.107']] },
  { home: 'shape', type: 'seg', key: 'boxForm', label: 'sl.shapePage', options: [['slime', 'sl.formSlime'], ['float', 'sl.formFloat']] },
  { home: 'look', type: 'seg', key: 'mat', label: 'slime.mat', options: [['solid', 'slime.matSolid'], ['bar', 'slime.matBar'], ['glass', 'slime.matGlass']] },
  { home: 'bars', type: 'sel', key: 'menuWay', label: 'zone.menuBar', options: [['cover', 'sl.295'], ['behind', 'sl.300'], ['below', 'sl.302'], ['hide', 'sl.062']], on: s => s.boxForm !== 'float' && (device() !== 'win' || ui.s?.dockSide === 'top') },
  { home: 'bars', type: 'sel', key: 'dockWay', label: 'sl.074', options: [['behind', 'sl.291'], ['above', 'sl.293'], ['cover', 'sl.295'], ['side', 'sl.061'], ['hide', 'sl.062']], on: s => s.boxForm !== 'float' && (device() !== 'win' || ui.s?.dockSide !== 'top') },
  { home: 'detailColor', type: 'sel', key: 'detailColor', label: 'set.page.detailColor', options: [['ring', 'sl.dt.ring'], ['ai', 'sl.dt.ai'], ['shade', 'sl.dt.shade'], ['sub', 'sl.dt.sub'], ['item', 'sl.dt.clear']], on: s => s.mainColor },
  { home: 'layout', type: 'sw', key: 'vTurn', label: 'sl.vTurn', help: 'sl.vTurnNote' },
  { home: 'lineHover', type: 'seg', key: 'cardView', label: 'hover.view', options: [['glance', 'slime.glance'], ['simple', 'slime.simple'], ['detail', 'slime.detail']], on: s => s.mode === 'line' || [s.trayLeft, s.trayRight].includes('card') },
  ...['Left', 'Right'].map(side => ({ home: 'menubar', type: 'seg', key: 'tray' + side, label: 'tray.' + side.toLowerCase(), help: 'tray.doNote', options: ['menu', 'card', 'box'].map(v => [v, 'tray.do.' + v]) })),
];

/** 화면마다 함께 보일 설정. 줄 이름이면 그 자리에서 바꾸고, '>'로 시작하면 그 화면으로 가는 단추만 둔다. */
const related: Record<string, string[]> = {
  general: ['>open', '>line'],
  notify: ['warn'],
  logs: ['>layout'],
  items: ['detailColor', 'mode', '>line'],
  aiColor: ['mainColor', 'ringColor', '>boxColor'],
  layout: ['rings', 'openView', 'header', 'toolBtn', '>logs'],
  shape: ['mat', 'ringSize', 'vTurn', 'menuWay', 'dockWay'],
  look: ['boxForm', 'menuWay', 'dockWay'],
  ringShape: ['rings', 'barFillMode'],
  ringInfo: ['ringSize', 'barFillMode', 'warn', '>items'],
  ringColor: ['rings', 'detailColor', '>boxColor', '>aiColor'],
  boxColor: ['mainColor', 'ringColor', 'hoverColor', 'warn', '>aiColor'],
  detailColor: ['mainColor', 'openView', '>items'],
  open: ['posMode', 'closeDelay', 'trayLeft', 'trayRight', '>place'],
  close: ['open', 'header'],
  place: ['open', 'glide', 'boxForm', 'vTurn', '>bars'],
  bars: ['boxForm', 'floatGap', 'mat', '>place'],
  line: ['mode', 'barFillMode', '>lineHover', '>aiColor'],
  lineHover: ['barFillMode', '>menubar'],
  menubar: ['mode', 'openView', 'cardView', '>open', '>items'],
};

export interface Group { page: string; rows: SettingRow[] }
function group(keys: string[], s: Config): Group[] {
  const out: Group[] = [];
  const add = (page: string, row?: SettingRow) => {
    let g = out.find(g => g.page === page);
    if (!g) out.push(g = { page, rows: [] });
    if (row) g.rows.push(row);
  };
  for (const key of keys) {
    if (key[0] === '>') { add(key.slice(1)); continue; }
    const card = cards.find(c => c.key === key);
    if (card) {
      if (card.on?.(s) ?? true) add(card.home, { ...card, options: card.options?.filter(o => (o[0] !== 'glass' || ui.s?.glass) && (o[0] !== 'side' || device() !== 'win')) });
      continue;
    }
    for (const p of pageData) for (const r of p.sections.flatMap(x => x.rows))
      if (r.key === key && (r.condition === undefined || conditions[r.condition](s, device()))) add(p.id, r);
  }
  return out;
}
export const relatedTo = (page: string, s: Config) => group(related[page] ?? [], s);

/** 다른 설정 때문에 이 화면의 값이 쓰이지 않거나 감춰지는 경우. keys를 바꾸면 풀린다. */
const notices: { pages: string[]; on: (s: Config) => boolean; text: string; keys: string[] }[] = [
  { pages: ['ringShape', 'ringColor'], on: s => !['both', 'all'].includes(s.rings), text: 'rel.oneRing', keys: ['rings'] },
  { pages: ['boxColor', 'aiColor', 'detailColor'], on: s => !s.mainColor, text: 'rel.noMain', keys: ['mainColor'] },
  { pages: ['boxColor', 'aiColor'], on: s => s.mainColor && s.ringColor === 'one', text: 'rel.oneColor', keys: ['ringColor'] },
  { pages: ['aiColor'], on: s => s.mainColor && s.ringColor === 'ai' && Object.keys(ui.s?.slime?.aiColors ?? {}).length > 0, text: 'rel.ownColors', keys: ['>boxColor'] },
  { pages: ['place'], on: s => s.open === 'off', text: 'rel.noMouse', keys: ['open'] },
  { pages: ['place'], on: s => s.boxForm === 'float', text: 'rel.float', keys: ['boxForm'] },
  { pages: ['open'], on: s => s.open === 'off' && !s.hotOn, text: 'rel.noWay', keys: ['trayLeft', 'trayRight'] },
  { pages: ['open'], on: s => s.open !== 'off' && s.glide && s.posMode === 'fixed', text: 'rel.fixed', keys: ['posMode'] },
  { pages: ['menubar'], on: s => s.mode === 'line' && [s.trayLeft, s.trayRight].includes('box'), text: 'rel.trayLine', keys: ['mode'] },
];
export const noticesFor = (page: string, s: Config) => notices.filter(n => n.pages.includes(page) && n.on(s)).map(n => ({ text: n.text, keys: n.keys, groups: group(n.keys, s) }));
