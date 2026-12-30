import type { SlimeCell } from '../lib/api.svelte';
/** 항목이 커질 수 있는 칸 수 [가로, 세로]. um-core `slime::edit::limits`와 같다. */
export function limits(t: SlimeCell['t'], kind: 'h' | 'v' | 'c'): [number, number] {
  const small: Partial<Record<SlimeCell['t'], [number, number]>> = { ring: [2, 2], reset: [3, 2], pace: [3, 2], tokens: [3, 2], simple: [3, 2], tools: [1, 1] };
  const [w, h] = small[t] ?? [6, 3];
  return kind === 'c' ? [Math.min(w, 3), 1] : [w, h];
}
