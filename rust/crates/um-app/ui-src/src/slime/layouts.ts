export type Widget = 'ring' | 'chart' | 'percent' | 'trend' | 'trends' | 'bars' | 'reset' | 'pace' | 'tokens' | 'tools' | 'limits' | 'week' | 'days' | 'heat' | 'resets' | 'tokenDays' | 'models' | 'detail' | 'simple';
export interface Cell { t: Widget; ai?: string; x: number; y: number; w: number; h: number }
export interface Grid { c: number; r: number; w: Cell[] }
export interface Layouts { h: Grid; v: Grid; c: { c: 0; r: 0; w: { t: Widget; ai?: string; w: number }[] } }
export const layoutIds = ['base', 'rings', 'tools', 'time', 'focus', 'two', 'trend', 'all'] as const;
export type LayoutId = typeof layoutIds[number];
const cell = (t: Widget, x: number, y: number, w = 1, h = 1, ai?: string): Cell => ({ t, ...(ai ? { ai } : {}), x, y, w, h });
const ring = (ai: string, x: number, y: number, w = 1, h = 1) => cell('ring', x, y, w, h, ai);
const grid = (w: Cell[]): Grid => ({ c: Math.max(1, ...w.map(o => o.x + o.w)), r: Math.max(1, ...w.map(o => o.y + o.h)), w });

/** 로그인한 계정 순서대로 만든다. 기본 배치는 저장할 때 null을 쓴다. */
export function makeLayout(id: LayoutId, accounts: string[]): Layouts {
  const ais = accounts.slice(0, 20), list = id === 'two' ? ais.slice(0, 2) : ais, n = list.length;
  let h: Cell[] = list.map((a, i) => ring(a, i, 0));
  let v: Cell[] = list.map((a, i) => ring(a, 0, i));
  let c: Layouts['c']['w'] = list.map(ai => ({ t: 'ring', ai, w: 1 }));
  const extras = (types: Widget[]) => {
    h.push(...types.map((t, i) => cell(t, n + i, 0)));
    v.push(...types.map((t, i) => cell(t, 0, n + i)));
    c.push(...types.map(t => ({ t, w: 1 })));
  };
  if (id === 'base') {
    h.push(cell('chart', n, 0, 2));
    v.push(cell('reset', 0, n), cell('tools', 0, n + 1));
    c.push({ t: 'chart', w: 2 }, { t: 'reset', w: 1 }, { t: 'tools', w: 1 });
  } else if (id === 'tools') extras(['tools']);
  else if (id === 'time') extras(['reset', 'pace']);
  else if (id === 'two') extras(['reset', 'tools']);
  else if (id === 'focus') {
    const rest = ais.slice(1), start = ais.length ? 2 : 0;
    h = ais.length ? [ring(ais[0], 0, 0, 2, 2)] : [];
    v = [...h];
    rest.forEach((a, i) => {
      h.push(ring(a, start + Math.floor(i / 2), i % 2));
      v.push(ring(a, i % 2, start + Math.floor(i / 2)));
    });
    h.push(cell('tools', start + Math.floor(rest.length / 2), rest.length % 2));
    const x = Math.max(start, ...h.map(o => o.x + o.w));
    h.push(cell('chart', x, 0, 2), cell('reset', x, 1, 2));
    v.push(cell('tools', rest.length % 2, start + Math.floor(rest.length / 2)));
    c = ais.map((ai, i) => ({ t: 'ring', ai, w: i ? 1 : 2 }));
    c.push({ t: 'reset', w: 1 }, { t: 'tools', w: 1 });
  } else if (id === 'trend') {
    const cols = Math.max(1, Math.ceil(n / 2));
    h = ais.map((a, i) => ring(a, i % cols, Math.floor(i / cols)));
    h.push(cell('chart', cols, 0, 3), cell('tokens', cols, 1), cell('pace', cols + 1, 1), cell('tools', cols + 2, 1));
    v = ais.map((a, i) => ring(a, i % 2, Math.floor(i / 2)));
    const rows = Math.ceil(n / 2);
    v.push(cell('chart', 0, rows, 2), cell('tokens', 0, rows + 1), cell('pace', 1, rows + 1));
    c.push({ t: 'chart', w: 2 }, { t: 'tokens', w: 1 });
  } else if (id === 'all') {
    const types: Widget[] = ['chart', 'reset', 'pace', 'tokens', 'tools'];
    h.push(...types.map((t, i) => cell(t, i, 1)));
    v.push(...types.map((t, i) => cell(t, 1, i)));
    c.push({ t: 'reset', w: 1 }, { t: 'tools', w: 1 });
  }
  return { h: grid(h), v: grid(v), c: { c: 0, r: 0, w: c } };
}
