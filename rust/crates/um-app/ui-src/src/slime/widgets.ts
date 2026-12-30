import type { SlimeCell } from '../lib/api.svelte';
import { labels } from './labels';
export interface Info { t: SlimeCell['t']; label: string; note: string }
/** AI 하나를 보이는 위젯. AI를 달리해 여러 개 넣을 수 있다. um-core `Widget::turns`와 같다. */
export const multi: Info[] = [
  { t: 'chart', label: labels['사용 추이'], note: labels['고른 AI의 지난 흐름'] },
  { t: 'percent', label: 'sl.w.percent', note: 'sl.w.percentNote' },
  { t: 'trend', label: 'sl.w.trend', note: 'sl.w.trendNote' },
  { t: 'pace', label: labels['소진 예상'], note: labels['지금 속도로 다 쓰는 시각'] },
  { t: 'reset', label: labels['다음 초기화'], note: 'sl.w.resetNote' },
  { t: 'detail', label: 'sl.w.detail', note: 'sl.w.detailNote' },
  { t: 'limits', label: 'sl.w.limits', note: 'sl.w.limitsNote' },
  { t: 'week', label: 'sl.w.week', note: 'sl.w.weekNote' },
  { t: 'days', label: 'sl.w.days', note: 'sl.w.daysNote' },
  { t: 'heat', label: 'sl.w.heat', note: 'sl.w.heatNote' }
];
export const single: Info[] = [
  { t: 'simple', label: 'sl.w.simple', note: 'sl.w.simpleNote' },
  { t: 'trends', label: 'sl.w.trends', note: 'sl.w.trendsNote' },
  { t: 'bars', label: 'sl.w.bars', note: 'sl.w.barsNote' },
  { t: 'resets', label: 'sl.w.resets', note: 'sl.w.resetsNote' },
  { t: 'tokens', label: labels['오늘 토큰'], note: labels['로컬 기록 읽기를 허락했을 때'] },
  { t: 'tokenDays', label: 'sl.w.tokenDays', note: 'sl.w.tokenDaysNote' },
  { t: 'models', label: 'sl.w.models', note: 'sl.w.modelsNote' },
  { t: 'tools', label: labels['단추 묶음'], note: labels['자세히, 분석, 새로고침, 설정'] }
];
export const isMulti = (t: SlimeCell['t']) => multi.some(o => o.t === t);
/** 다음에 넣을 AI. 첫 번째는 자동(빈 값), 그다음은 아직 보고 있지 않은 AI. 더 없으면 undefined. */
export function nextAi(used: string[], ais: string[], main: string): string | undefined {
  return used.length ? ais.find(id => !used.includes(id) && !(used.includes('') && id === main)) : '';
}
