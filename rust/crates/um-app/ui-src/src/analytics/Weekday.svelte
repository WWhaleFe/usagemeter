<script lang="ts">
  // 요일마다 하루 평균 소비(35일 기록). 막대 또는 일곱 갈래 그림.
  import { tf, ui } from '../lib/api.svelte';
  import ChartBox from './ChartBox.svelte';
  import { times, type Daily } from './util';
  let { daily, form, base }: { daily: Daily[]; form: string; base: string } = $props();
  // 기록이 시작된 날부터 오늘까지, 요일마다 며칠씩 있었는지로 나눈다.
  const avg = $derived.by(() => {
    const sum = Array<number>(7).fill(0), n = Array<number>(7).fill(0);
    const all = daily.flatMap((s) => s.days);
    if (!all.length) return sum;
    for (const [t, v] of all) sum[new Date(t * 1000).getDay()] += v;
    for (const d = new Date(Math.min(...all.map((x) => x[0])) * 1000); d.getTime() <= Date.now(); d.setDate(d.getDate() + 1)) n[d.getDay()]++;
    return sum.map((v, i) => (n[i] ? v / n[i] : 0));
  });
  const max = $derived(Math.max(1e-9, ...avg));
  const top = $derived(avg.indexOf(Math.max(...avg)));
  const names = $derived(Array.from({ length: 7 }, (_, i) => new Intl.DateTimeFormat(ui.s!.lang, { weekday: 'short' }).format(new Date(2023, 0, 1 + i))));
</script>

<ChartBox>
  {#snippet children(w: number, h: number)}
    <svg width={w} height={h}>
      {#if form === 'radar'}
        {@const R = Math.max(20, Math.min(w, h) / 2 - 18)}
        {@const P = (i: number, r: number) => [w / 2 + R * r * Math.sin((i / 7) * Math.PI * 2), h / 2 + 4 - R * r * Math.cos((i / 7) * Math.PI * 2)]}
        {@const ring = (r: number) => names.map((_, i) => P(i, r).map((v) => v.toFixed(1)).join(',')).join(' ')}
        {#each [0.33, 0.66, 1] as r (r)}<polygon points={ring(r)} class="g" />{/each}
        <polygon points={avg.map((v, i) => P(i, v / max).map((x) => x.toFixed(1)).join(',')).join(' ')} fill={base} fill-opacity=".22" stroke={base} stroke-width="1.8" stroke-linejoin="round" />
        {#each avg as v, i (i)}
          {@const p = P(i, v / max)}
          {@const q = P(i, 1.15)}
          <circle cx={p[0]} cy={p[1]} r="3" fill={base}><title>{names[i]}: {tf('analytics.timesFmt', times(v))}</title></circle>
          <text x={q[0]} y={q[1]} text-anchor="middle" dominant-baseline="central" class:on={i === top}>{names[i]}</text>
        {/each}
      {:else}
        {@const slot = w / 7}
        {#each avg as v, i (i)}
          {@const bh = (h - 44) * (v / max)}
          <rect x={slot * (i + 0.5) - Math.min(20, slot * 0.35)} width={Math.min(40, slot * 0.7)} y={h - 22 - bh} height={Math.max(1, bh)} rx="4" fill={base} fill-opacity={i === top ? 1 : 0.45} />
          <text x={slot * (i + 0.5)} y={h - 28 - bh} text-anchor="middle" class:on={i === top}>{times(v)}</text>
          <text x={slot * (i + 0.5)} y={h - 4} text-anchor="middle" class:on={i === top}>{names[i]}</text>
        {/each}
      {/if}
    </svg>
  {/snippet}
</ChartBox>

<style>
  .g { fill: none; stroke: var(--grid); }
  svg .on { fill: var(--ink); font-weight: 600; }
</style>
