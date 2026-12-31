import { t } from '../lib/api.svelte';
import { labels } from './labels';
import { defaults } from './defaults';
import type { Grid } from './layouts';
export type Config = Record<string, any>;
export const examples = [
  { id: 'claude', name: 'Claude', color: '#d97857', used: [38, 55, 50], time: ['2:14', '78:00', '78:00'], hours: [2 + 14 / 60, 78, 78] },
  { id: 'gemini', name: 'Gemini', color: '#4285f5', used: [4, 7, 12], time: ['4:40', '122:00', '122:00'], hours: [4 + 40 / 60, 122, 122] },
  { id: 'codex', name: 'Codex', color: '#0fa380', used: [78, 46], time: ['0:48', '57:00'], hours: [.8, 57] },
  { id: 'grok', name: 'Grok', color: '#9ea3b3', used: [22, 31], time: ['1:05', '97:00'], hours: [1 + 5 / 60, 97] }
];
const hex = (c: string) => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16));
const safeColor = (c: string) => /^#[\da-f]{6}$/i.test(c) ? c : '#ffffff';
const mix = (c: string, d: string, v: number) => '#' + hex(c).map((x, i) => Math.round(x + (hex(d)[i] - x) * v).toString(16).padStart(2, '0')).join('');
const lum = (c: string) => { const [x, y, z] = hex(c); return (x * .3 + y * .59 + z * .11) / 255; };
/** 메인 색을 껐으면 흰색 하나로 그린다(um-render `shown`과 같은 규칙). */
const shown = (o: Config): Config => o.mainColor === false ? { ...o, mainColor: true, ringColor: 'one', color: '#ffffff', subMode: 'dark', detailColor: 'ring' } : o;
export function baseC(a: number, o: Config) { return safeColor(o.ringColor === 'ai' ? o.aiColors?.[examples[a].id] || examples[a].color : o.color); }
function tone(a: number, u: number, o: Config, c?: string) { return safeColor(o.warn && u >= 90 ? o.w90 : o.warn && u >= 75 ? o.w75 : c || baseC(a, o)); }
function subC(a: number, n: number, o: Config) {
  const c = baseC(a, o), v = o.subAmt / 100;
  if (o.subMode === 'custom') return safeColor(n === 1 ? o.sub1 : o.sub2);
  if (o.subMode === 'same') return c;
  const light = o.subMode === 'light' && lum(c) <= .85;
  return mix(c, light ? '#ffffff' : '#000000', Math.min(.82, v * (n === 1 ? 1 : 1.45)));
}
/** 앱에서 정한 AI 색 위에 상자에서 고른 색을 덮는다. */
export function mergedColors(providers: { id: string; service: string; color: string }[], own: Record<string, string> = {}) {
  return Object.fromEntries(providers.map(p => [p.id, own[p.id] ?? own[p.service] ?? p.color]));
}
const aiC = (a: number, o: Config) => baseC(a, { ...o, ringColor: 'ai' });
/** 자세히 보기의 한도 색(um-render `detail_color`와 같은 규칙). */
function detailC(a: number, i: number, o: Config) {
  if (o.detailColor === 'ai') return aiC(a, o);
  if (o.detailColor === 'shade') return mix(aiC(a, o), '#ffffff', Math.min(.7, i * .28));
  if (o.detailColor === 'item') return o.itemColors?.length ? safeColor(o.itemColors[i % o.itemColors.length]) : aiC(a, o);
  if (o.detailColor === 'sub') return safeColor(o.subColors?.[examples[a].id]?.[i] || aiC(a, o));
  return baseC(a, o);
}
/** AI 넷의 고리를 나란히. */
export function aiArt(o: Config) {
  const c = (x: number, r: number, w: number, v: number, col: string) => `<circle cx="${x}" cy="40" r="${r}" pathLength="100" stroke="${col}" stroke-width="${w}" stroke-linecap="round" stroke-dasharray="${v} 1000" transform="rotate(-90 ${x} 40)"/>`;
  return `<svg width="136" height="80" viewBox="0 0 136 80"><g fill="none">${examples.map((_, a) => { const x = 17 + a * 34, u = [70, 88, 62, 78][a]; return c(x, 13, 4, 100, '#313338') + c(x, 13, 4, u, baseC(a, o)) + c(x, 7, 2.5, 100, '#313338') + c(x, 7, 2.5, u - 18, subC(a, 1, o)); }).join('')}</g></svg>`;
}
/** 자세히 보기의 이름과 막대. */
export function detailArt(o: Config) {
  const w = [[52, 34, 44], [46, 56, 26]];
  return `<svg width="136" height="80" viewBox="0 0 136 80">${[0, 1].map(a => { const x = 4 + a * 68; return `<rect x="${x}" y="12" width="24" height="4" rx="2" fill="#8f939b"/>` + w[a].map((v, i) => `<rect x="${x}" y="${28 + i * 14}" width="60" height="5" rx="2.5" fill="#33353a"/><rect x="${x}" y="${28 + i * 14}" width="${v}" height="5" rx="2.5" fill="${detailC(a, i, o)}"/>`).join(''); }).join('')}</svg>`;
}
/** 색 한 벌: 위에 AI 넷의 고리, 아래에 자세히 보기의 한도 막대. */
export function themeArt(o: Config) {
  const u = [70, 88, 62, 78], w = [104, 76, 52];
  const c = (x: number, r: number, v: number, col: string, t: number) => `<circle cx="${x}" cy="22" r="${r}" pathLength="100" stroke="${col}" stroke-width="${t}" stroke-linecap="round" stroke-dasharray="${v} 1000" transform="rotate(-90 ${x} 22)"/>`;
  return `<svg width="128" height="80" viewBox="0 0 128 80"><g fill="none">${examples.map((_, a) => { const x = 19 + a * 30; return c(x, 11, 100, '#313338', 4) + c(x, 11, u[a], baseC(a, o), 4) + c(x, 5.5, 100, '#313338', 2.5) + c(x, 5.5, u[a] - 18, subC(a, 1, o), 2.5); }).join('')}</g>${w.map((v, i) => `<rect x="12" y="${45 + i * 10}" width="104" height="5" rx="2.5" fill="#33353a"/><rect x="12" y="${45 + i * 10}" width="${v}" height="5" rx="2.5" fill="${detailC(0, i, o)}"/>`).join('')}</svg>`;
}
export function ringPlan(a: number, config: Config) {
  const o = shown(config);
  const ix = ({ both: [0, 1], fiveHour: [0], weekly: [1], all: [0, 1, 2] }[o.rings as string] || [0, 1]).filter(i => examples[a].used[i] !== undefined);
  const main = o.main === 'weekly' && ix.includes(1) ? 1 : ix[0];
  let n = 0;
  const list = [main, ...ix.filter(i => i !== main)].map(i => {
    const u = examples[a].used[i], isMain = i === main;
    if (!isMain) n++;
    return { i, u, main: isMain, c: isMain ? tone(a, u, o) : o.warnSub ? tone(a, u, o, subC(a, n, o)) : subC(a, n, o) };
  });
  return { main, list: o.mainPos === 'in' && o.ov !== 'over' ? [...list.slice(1), list[0]] : list };
}
export function ring(a: number, sz: number, config: Config, fill = 'remaining') {
  const o = { ...defaults, ...config }, { main, list } = ringPlan(a, o), m = sz / 2, k = sz / 54, over = o.ov === 'over';
  let q = 1, free = 0;
  let rs: (typeof list[number] & { w: number; r: number })[];
  for (;;) {
    let r = m - .5;
    rs = list.map(x => {
      const w = (x.main ? o.th : o.th * o.thSub / 100) * k * q;
      if (over) return { ...x, w, r: m - .5 - o.th * k * q / 2 };
      const e = { ...x, w, r: r - w / 2 }; r -= w + (o.ov === 'touch' ? 0 : 2 * k); return e;
    });
    const last = rs[rs.length - 1]; free = over ? m - .5 - o.th * k * q : last.r - last.w / 2;
    if (free >= 12 * k || q < .3) break;
    q -= .05;
  }
  const sw = o.shape === 'gauge' ? .75 : 1, rot = o.shape === 'gauge' ? 135 : -90, seg = o.shape === 'seg';
  const val = (u: number) => fill === 'remaining' ? 100 - u : u;
  const dash = (v: number) => {
    if (seg) { const on = Math.round(v / 100 * 12); return on ? Array(on).fill(`${100 / 12 - 2.2} 2.2`).join(' ') + ' 0 1000' : '0 1000'; }
    return `${v * sw} 1000`;
  };
  const cap = o.cap === 'round' && !seg ? 'round' : 'butt';
  const el = (x: typeof rs[number], v: number, c: string) => `<circle cx="${m}" cy="${m}" r="${x.r.toFixed(2)}" pathLength="100" stroke="${c}" stroke-width="${x.w.toFixed(2)}" stroke-linecap="${cap}" stroke-dasharray="${dash(v)}"/>`;
  let g = rs.map((x, i) => (o.rtrack && !(over && i) ? el(x, 100, '#313338') : '') + (val(x.u) <= 0 ? '' : el(x, val(x.u), x.c))).join('');
  if (o.pace) {
    const x = rs.find(x => x.main)!, elapsed = Math.min(1, examples[a].hours[main] / (main ? 168 : 5));
    const theta = (fill === 'remaining' ? elapsed : 1 - elapsed) * sw * 2 * Math.PI, c = Math.cos(theta), d = Math.sin(theta), r1 = x.r - x.w / 2 - 1.2 * k, r2 = x.r + x.w / 2 + .5;
    const path = `M${m + c * r1} ${m + d * r1}L${m + c * r2} ${m + d * r2}`;
    g += `<path d="${path}" stroke="#000" stroke-width="${4 * k}"/><path d="${path}" stroke="#fff" stroke-width="${1.7 * k}"/>`;
  }
  const time = main && examples[a].hours[main] >= 24 ? `${Math.floor(examples[a].hours[main] / 24)}${t('slime.day')}` : examples[a].time[main];
  const text = o.center === 'none' ? '' : o.center === 'num' ? val(examples[a].used[main]) : time;
  const fs = Math.max(12, Math.min(sz * (o.center === 'time' ? .22 : .28), free * (o.center === 'time' ? .72 : 1.05)));
  const aria = examples[a].name + ' ' + rs.map(x => `${t(labels[['5시간', '주간', '모델별 한도'][x.i]])} ${val(x.u)}%`).join(', ');
  return `<svg width="${sz}" height="${sz}" viewBox="0 0 ${sz} ${sz}" role="img" aria-label="${aria.replaceAll('&', '&amp;').replaceAll('"', '&quot;').replaceAll('<', '&lt;')}"><g fill="none" transform="${o.dir === 'ccw' ? `translate(${sz} 0) scale(-1 1) ` : ''}rotate(${rot} ${m} ${m})">${g}</g><text fill="#fff" text-anchor="middle" x="${m}" y="${(m + fs * .36).toFixed(1)}" font-size="${fs}">${text}</text></svg>`;
}
export function layoutArt(g: Grid) {
  return `<svg width="104" height="60" viewBox="0 0 ${g.c * 20} ${g.r * 20}" aria-hidden="true">${g.w.map(o => o.t === 'ring' ? `<circle cx="${(o.x + o.w / 2) * 20}" cy="${(o.y + o.h / 2) * 20}" r="${Math.min(o.w, o.h) * 10 - 4}" fill="none" stroke="#fff" stroke-width="${2.5 * Math.min(o.w, o.h)}"/>` : o.t === 'chart' ? `<path d="M${o.x * 20 + 3} ${o.y * 20 + 14}l${o.w * 5 - 2}-6 ${o.w * 5 - 2} 4 ${o.w * 5 - 2}-7 ${o.w * 5 - 2} 5" fill="none" stroke="#fff" stroke-width="2"/>` : `<rect x="${o.x * 20 + 3}" y="${o.y * 20 + 3}" width="${o.w * 20 - 6}" height="${o.h * 20 - 6}" rx="4" fill="#fff" fill-opacity="${o.t === 'tools' ? .25 : .5}"/>`).join('')}</svg>`;
}
