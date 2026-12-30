<script lang="ts">
  // AI별 소비 비중 도넛(Swift shareChart, AnalyticsView.swift:312-323: 안쪽 반지름 0.62, 조각 사이 틈).
  import { tf } from '../lib/api.svelte';
  import ChartBox from './ChartBox.svelte';
  import { sector, times, type Series } from './util';

  let { series }: { series: Series[] } = $props();
  const data = $derived(series.filter((s) => s.consumed > 0));
  const sum = $derived(data.reduce((a, s) => a + s.consumed, 0));

  function slices(R: number) {
    let a = 0;
    const gap = data.length > 1 ? 3 / R : 0;
    return data.map((s) => {
      const span = (s.consumed / sum) * Math.PI * 2;
      const out = { s, a0: a + gap / 2, a1: a + span - gap / 2, span };
      a += span;
      return out;
    });
  }
  const tip = (s: Series) => `${s.name}: ${tf('analytics.timesFmt', times(s.consumed))} (${((s.consumed / sum) * 100).toFixed(0)}%)`;
</script>

<ChartBox>
  {#snippet children(w: number, h: number)}
    {@const R = Math.max(10, Math.min(w, h) / 2 - 4)}
    <svg width={w} height={h}>
      {#if data.length === 1}
        <circle cx={w / 2} cy={h / 2} r={(R + R * 0.62) / 2} fill="none" stroke={data[0].color} stroke-width={R * 0.38}><title>{tip(data[0])}</title></circle>
      {:else}
        {#each slices(R) as sl (sl.s.name)}
          <path d={sector(w / 2, h / 2, R, R * 0.62, sl.a0, sl.a1)} fill={sl.s.color}><title>{tip(sl.s)}</title></path>
        {/each}
      {/if}
      <text x={w / 2} y={h / 2} text-anchor="middle" dominant-baseline="central" class="sum">{tf('analytics.timesFmt', times(sum))}</text>
    </svg>
  {/snippet}
</ChartBox>

<style>
  svg .sum { font-size: 16px; font-weight: 700; fill: var(--ink); }
</style>
