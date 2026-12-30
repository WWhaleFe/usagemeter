<script lang="ts">
  // 24시간 시계판: 0시가 위, 시계 방향. 계열마다 안에서 밖으로 쌓는다.
  import { tf, tn } from '../lib/api.svelte';
  import ChartBox from './ChartBox.svelte';
  import { num, sector, type Series } from './util';
  let { series }: { series: Series[] } = $props();
  const tot = $derived(Array.from({ length: 24 }, (_, h) => series.reduce((a, s) => a + (s.hours[h] ?? 0), 0)));
  const max = $derived(Math.max(1e-9, ...tot));
</script>

<ChartBox>
  {#snippet children(w: number, h: number)}
    {@const R = Math.max(24, Math.min(w, h) / 2 - 18)}
    {@const r0 = R * 0.3}
    {@const cx = w / 2}
    {@const cy = h / 2}
    <svg width={w} height={h}>
      <circle {cx} {cy} r={R} class="g" /><circle {cx} {cy} r={(R + r0) / 2} class="g" />
      {#each tot as total, hr (hr)}
        {@const a0 = (hr / 24) * Math.PI * 2 + 0.02}
        {@const a1 = ((hr + 1) / 24) * Math.PI * 2 - 0.02}
        <path d={sector(cx, cy, r0 + 2, r0, a0, a1)} class="base" />
        {#each series as s, i (s.item ?? s.provider)}
          {#if (s.hours[hr] ?? 0) > 0}
            {@const below = series.slice(0, i).reduce((a, b) => a + (b.hours[hr] ?? 0), 0)}
            <path d={sector(cx, cy, r0 + ((R - r0) * (below + s.hours[hr])) / max, r0 + ((R - r0) * below) / max, a0, a1)} fill={s.color}><title>{tn('analytics.hourFmt', hr)} {s.name}: {tf('analytics.ppFmt', num(s.hours[hr] * 100))}</title></path>
          {/if}
        {/each}
      {/each}
      <text x={cx} y={cy - R - 6} text-anchor="middle">{tn('analytics.hourFmt', 0)}</text>
      <text x={cx + R + 6} y={cy} dominant-baseline="middle">{tn('analytics.hourFmt', 6)}</text>
      <text x={cx} y={cy + R + 14} text-anchor="middle">{tn('analytics.hourFmt', 12)}</text>
      <text x={cx - R - 6} y={cy} text-anchor="end" dominant-baseline="middle">{tn('analytics.hourFmt', 18)}</text>
    </svg>
  {/snippet}
</ChartBox>

<style>
  .g { fill: none; stroke: var(--grid); }
  .base { fill: var(--track); }
</style>
