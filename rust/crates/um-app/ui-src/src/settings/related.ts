import { ui, set, shownProviders } from '../lib/api.svelte';
import { absent, pageData, usable, type SettingRow } from '../slime/data';
import { device } from '../slime/config.svelte';
import type { Config } from '../slime/art';

/** 카드로 고르거나 다른 화면에 있어 data.ts에 줄이 없는 설정. home은 제자리 화면, here는 이 기기에 있는가, on은 지금 쓰이는가. */
const cards: (SettingRow & { home: string; here?: () => boolean; on?: (s: Config) => boolean })[] = [
  { home: 'general', type: 'seg', key: 'barFillMode', label: 'set.fill', help: 'set.fillNote', options: [['remaining', 'sl.106'], ['used', 'sl.107']] },
  { home: 'shape', type: 'seg', key: 'boxForm', label: 'sl.shapePage', options: [['slime', 'sl.formSlime'], ['float', 'sl.formFloat']] },
  { home: 'shape', type: 'seg', key: 'cshape', label: 'sl.058', options: [['bend', 'slime.cornerBend'], ['rect', 'slime.cornerRect']], on: s => s.boxForm !== 'float' },
  { home: 'look', type: 'seg', key: 'mat', label: 'slime.mat', options: [['solid', 'slime.matSolid'], ['bar', 'slime.matBar'], ['glass', 'slime.matGlass']] },
  { home: 'bars', type: 'sel', key: 'menuWay', label: 'zone.menuBar', options: [['cover', 'sl.295'], ['behind', 'sl.300'], ['below', 'sl.302'], ['hide', 'sl.062']], here: () => device() !== 'win' || ui.s?.dockSide === 'top', on: s => s.boxForm !== 'float' },
  { home: 'bars', type: 'sel', key: 'dockWay', label: 'sl.074', options: [['behind', 'sl.291'], ['above', 'sl.293'], ['cover', 'sl.295'], ['side', 'sl.061'], ['hide', 'sl.062']], here: () => device() !== 'win' || ui.s?.dockSide !== 'top', on: s => s.boxForm !== 'float' },
  { home: 'tap', type: 'sel', key: 'tapShape', label: 'sl.tap', options: [['long', 'sl.tapLong'], ['round', 'sl.tapRound'], ['thin', 'sl.tapThin'], ['arrow', 'sl.tapArrow']], on: s => s.mode !== 'line' && s.open === 'click' },
  { home: 'detailColor', type: 'sel', key: 'detailColor', label: 'set.page.detailColor', options: [['ring', 'sl.dt.ring'], ['ai', 'sl.dt.ai'], ['shade', 'sl.dt.shade'], ['sub', 'sl.dt.sub'], ['item', 'sl.dt.clear']], on: s => s.mainColor },
  { home: 'glance', type: 'sw', key: 'vTurn', label: 'sl.vTurn', help: 'sl.vTurnNote' },
  { home: 'infoCard', type: 'seg', key: 'cardView', label: 'hover.view', help: 'card.help', options: [['glance', 'slime.glance'], ['simple', 'slime.simple'], ['detail', 'slime.detail'], ['text', 'card.text']] },
  ...['Left', 'Right'].map(side => ({ home: 'trayClick', type: 'seg', key: 'tray' + side, label: 'tray.' + side.toLowerCase(), help: 'tray.doNote', options: ['menu', 'card', 'box'].map(v => [v, 'tray.do.' + v]) })),
];

/** 화면마다 함께 보일 설정. 줄 이름이면 그 자리에서 바꾸고, '>'로 시작하면 그 화면으로 가는 단추만 둔다. 값에 따라 넣고 빼지 않는다. */
const related: Record<string, string[]> = {
  general: ['>open', '>line'],
  notify: ['warn'],
  logs: ['>glance'],
  items: ['detailColor', '>line'],
  aiColor: ['mainColor', 'ringColor', '>boxColor'],
  glance: ['cshape', 'rings', 'toolBtn', '>chart', '>logs'],
  simple: ['openView', 'rings'],
  detail: ['openView', 'detailColor'],
  chart: ['>glance', '>logs'],
  buttons: ['>glance', '>simple', '>detail'],
  shape: ['mat', 'ringSize', 'vTurn', 'menuWay', 'dockWay'],
  look: ['boxForm', 'menuWay', 'dockWay'],
  ringShape: ['rings', 'barFillMode'],
  ringInfo: ['ringSize', 'barFillMode', 'warn', '>items'],
  ringColor: ['rings', 'detailColor', '>boxColor', '>aiColor'],
  theme: ['mainColor', '>boxColor', '>detailColor', '>aiColor'],
  boxColor: ['mainColor', 'ringColor', 'hoverColor', 'warn', '>aiColor'],
  detailColor: ['mainColor', 'openView', '>items'],
  open: ['tapShape', 'tapAt', 'posMode', 'closeDelay', 'trayLeft', 'trayRight', '>lineCard'],
  tap: ['open', 'tapAt'],
  close: ['open', 'header'],
  place: ['open', 'tapShape', 'glide', 'boxForm', 'cshape', 'vTurn', '>bars'],
  bars: ['boxForm', 'floatGap', 'mat', '>place'],
  line: ['open', 'barFillMode', '>aiColor'],
  lineCard: ['open'],
  menubar: ['barFillMode', '>items'],
  trayClick: ['cardView', 'openView', 'open'],
  infoCard: ['trayLeft', 'trayRight', '>glance', '>lineCard'],
};

export interface Related { page: string; row?: SettingRow; off?: boolean }
export function relatedTo(page: string, s: Config): Related[] {
  return (related[page] ?? []).flatMap((key): Related[] => {
    if (key[0] === '>') return [{ page: key.slice(1) }];
    const card = cards.find(c => c.key === key);
    if (card) return card.here?.() ?? true ? [{ page: card.home, off: !(card.on?.(s) ?? true), row: { ...card, options: card.options?.filter(o => (o[0] !== 'glass' || ui.s?.glass) && (o[0] !== 'side' || device() !== 'win')) } }] : [];
    for (const p of pageData) for (const row of p.sections.flatMap(x => x.rows))
      if (row.key === key) return absent(row, device()) ? [] : [{ page: p.id, row, off: !usable(p.id, row, s, device()) }];
    return [];
  });
}

/** 제목 아래 한 자리에 나오는 안내. 이 화면의 값이 쓰이지 않는 까닭과 푸는 방법 하나. 여러 개면 앞의 것만 보인다. */
export interface Notice {
  pages: string[]; on: (s: Config) => boolean; text: string;
  /** 이 화면에 있는 그 줄로 데려간다. */ row?: string;
  /** 다른 화면을 연다. */ page?: string;
  /** 바로 바꾼다. */ fix?: { label: string; run: () => void };
}
const box = ['kit', 'glance', 'simple', 'detail', 'chart', 'buttons', 'shape', 'look', 'ringShape', 'ringInfo', 'close', 'place', 'bars', 'theme', 'boxColor', 'ringColor', 'detailColor', 'myColors'];
const both = { label: 'sl.288', run: () => void set('slime', { mode: 'both' }) };
const lineCard = () => ui.s?.slime?.mode === 'line' && ui.s.main.hoverInfoEnabled !== false;
const notices: Notice[] = [
  { pages: ['items'], on: () => !!ui.s && shownProviders(ui.s).some(p => !p.itemsLive && p.items.length), text: 'subItems.lastKnown' },
  { pages: ['open', 'tap'], on: lineCard, text: 'rel.lineCard', page: 'lineCard' },
  { pages: [...box, 'tap'], on: s => s.mode === 'line', text: 'sl.287', fix: both },
  { pages: ['lineCard'], on: () => !lineCard(), text: 'rel.noLineCard', fix: { label: 'rel.use', run: () => { void set('main', { hoverInfoEnabled: true }); void set('slime', { mode: 'line' }); } } },
  { pages: ['line', 'lineLayout', 'linePart', 'lineCorner', 'lineNotch'], on: s => s.mode === 'box', text: 'line.off', fix: both },
  { pages: ['tap'], on: s => s.open !== 'click', text: 'rel.noTap', row: 'sl.004' },
  { pages: ['bars'], on: s => s.boxForm === 'float', text: 'sl.floatBars', row: 'sl.shapePage' },
  { pages: ['ringShape', 'ringColor'], on: s => !['both', 'all'].includes(s.rings), text: 'rel.oneRing', row: 'sl.096' },
  { pages: ['theme', 'boxColor', 'aiColor', 'detailColor'], on: s => !s.mainColor, text: 'rel.noMain', row: 'sl.mainColor' },
  { pages: ['theme', 'boxColor', 'aiColor'], on: s => s.ringColor === 'one', text: 'rel.oneColor', row: 'sl.132' },
  { pages: ['aiColor'], on: () => Object.keys(ui.s?.slime?.aiColors ?? {}).length > 0, text: 'rel.ownColors', page: 'boxColor' },
  { pages: ['place'], on: s => s.open === 'off', text: 'rel.noMouse', row: 'sl.004' },
  { pages: ['place'], on: s => s.boxForm === 'float', text: 'rel.float', row: 'sl.shapePage' },
  { pages: ['open'], on: s => s.open === 'off' && !s.hotOn, text: 'rel.noWay', row: 'tray.left' },
  { pages: ['open'], on: s => s.open !== 'off' && s.glide && s.tapAt !== 'spot' && s.posMode === 'fixed', text: 'rel.fixed', row: 'sl.spot.open' },
  { pages: ['trayClick'], on: s => s.mode === 'line' && [s.trayLeft, s.trayRight].includes('box'), text: 'rel.trayLine', row: 'sl.004' },
];
export const noticeFor = (page: string, s: Config) => notices.find(n => n.pages.includes(page) && n.on(s));
