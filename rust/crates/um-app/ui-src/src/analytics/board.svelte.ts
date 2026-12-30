// 분석 대시보드의 카드 목록과 구성(순서, 폭, 표시 형태). 구성은 이 창에만 저장한다.
export type CardId = 'now' | 'timeline' | 'share' | 'byHour' | 'remaining' | 'overTime' | 'compare' | 'calendar' | 'weekday' | 'heatmap' | 'records' | 'detail';
export interface CardSpec { id: CardId; title: string; desc: string; icon: string; forms: string[]; wide: boolean; height: number | null }
/** 카드마다 고를 수 있는 형태. 첫 번째가 기본. 이름은 `an.form.<값>`. */
export const CARDS: CardSpec[] = [
  { id: 'now', title: 'an.now', desc: 'an.nowDesc', icon: 'gauge', forms: ['rings', 'bars'], wide: true, height: null },
  { id: 'timeline', title: 'an.timeline', desc: 'an.timelineDesc', icon: 'clock', forms: [], wide: true, height: null },
  { id: 'share', title: 'analytics.share', desc: 'analytics.shareDesc', icon: 'pie', forms: ['donut', 'bars', 'strip'], wide: false, height: 312 },
  { id: 'byHour', title: 'analytics.byHour', desc: 'analytics.byHourDesc', icon: 'clock', forms: ['bars', 'dial'], wide: false, height: 312 },
  { id: 'remaining', title: 'analytics.remaining', desc: 'analytics.remainingDesc', icon: 'line', forms: ['lines', 'split'], wide: true, height: 336 },
  { id: 'overTime', title: 'analytics.overTime', desc: 'analytics.overTimeDesc', icon: 'bars2', forms: ['bars', 'lines', 'sum'], wide: false, height: 312 },
  { id: 'compare', title: 'an.compare', desc: 'an.compareDesc', icon: 'bars', forms: [], wide: false, height: 312 },
  { id: 'calendar', title: 'an.calendar', desc: 'an.calendarDesc', icon: 'cal', forms: ['calendar', 'bars'], wide: false, height: 312 },
  { id: 'weekday', title: 'analytics.byWeekday', desc: 'an.weekdayDesc', icon: 'bars2', forms: ['bars', 'radar'], wide: false, height: 312 },
  { id: 'heatmap', title: 'analytics.heatmap', desc: 'analytics.heatmapDesc', icon: 'grid', forms: [], wide: false, height: 312 },
  { id: 'records', title: 'an.records', desc: 'an.recordsDesc', icon: 'doc', forms: [], wide: false, height: 312 },
  { id: 'detail', title: 'analytics.detail', desc: 'analytics.detailDesc', icon: 'table', forms: [], wide: true, height: null },
];
export const spec = (id: CardId) => CARDS.find((c) => c.id === id)!;

export interface Slot { id: CardId; wide: boolean; form: string }
const slot = (id: CardId, form?: string, wide?: boolean): Slot => ({ id, wide: wide ?? spec(id).wide, form: form ?? spec(id).forms[0] ?? '' });
/** 바로 쓰는 구성. 이름은 `an.set.<id>`. */
export const SETS: { id: string; slots: Slot[] }[] = [
  { id: 'base', slots: [slot('now'), slot('share'), slot('byHour'), slot('remaining'), slot('overTime', 'bars', true), slot('compare'), slot('calendar'), slot('detail')] },
  { id: 'limits', slots: [slot('now', 'bars'), slot('timeline'), slot('remaining', 'split'), slot('detail')] },
  { id: 'habit', slots: [slot('calendar'), slot('records'), slot('byHour'), slot('weekday'), slot('heatmap', '', true), slot('overTime', 'sum', true)] },
  { id: 'all', slots: CARDS.map((c) => slot(c.id)) },
];

const KEY = 'um.analytics.board';
function read(): Slot[] {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? '') as Slot[];
    const seen = new Set<string>();
    const ok = v.filter((s) => { const c = CARDS.find((x) => x.id === s.id); return c && !seen.has(s.id) && seen.add(s.id); })
      .map((s) => slot(s.id, spec(s.id).forms.includes(s.form) ? s.form : undefined, !!s.wide));
    if (ok.length) return ok;
  } catch { /* 저장한 구성이 없다 */ }
  return structuredClone(SETS[0].slots);
}
export const board = $state<{ slots: Slot[] }>({ slots: read() });
export function save(slots: Slot[]) {
  board.slots = slots;
  localStorage.setItem(KEY, JSON.stringify(slots));
}
export const useSet = (id: string) => save(structuredClone(SETS.find((s) => s.id === id)!.slots));
export const patch = (id: CardId, p: Partial<Slot>) => save($state.snapshot(board.slots).map((s) => (s.id === id ? { ...s, ...p } : s)));
export const hide = (id: CardId) => save($state.snapshot(board.slots).filter((s) => s.id !== id));
export const add = (id: CardId) => save([...$state.snapshot(board.slots), slot(id)]);
export function move(id: CardId, by: number) {
  const v = $state.snapshot(board.slots), i = v.findIndex((s) => s.id === id), j = i + by;
  if (j < 0 || j >= v.length) return;
  [v[i], v[j]] = [v[j], v[i]];
  save(v);
}
/** 지금 구성과 같은 묶음의 id. 직접 바꿨으면 없음. */
export const current = () => SETS.find((s) => JSON.stringify(s.slots) === JSON.stringify(board.slots))?.id ?? '';
