<script lang="ts">
  // 시간대별 사용 패턴: 0~23시 쌓인 막대(Swift hourChart, AnalyticsView.swift:346-366). x 눈금 0·3·...·21시.
  import { tn, tf } from '../lib/api.svelte';
  import ChartBox from './ChartBox.svelte';
  import Tip from './Tip.svelte';
  import { fmtTick, niceTicks, num, type Series } from './util';

  let { series }: { series: Series[] } = $props();
  // 시각별 쌓기 합(%p).
  const tot = $derived(Array.from({ length: 24 }, (_, h) => series.reduce((a, s) => a + (s.hours[h] ?? 0) * 100, 0)));
  const scale = $derived(niceTicks(Math.max(...tot)));
  let on = $state<number | null>(null);
  const ML = 4, MR = 44;
  const MB = 20, MT = 6;
</script>

<ChartBox>
  {#snippet children(w: number, h: number)}
    {@const pw = w - ML - MR}
    {@const ph = h - MB - MT}
    {@const slot = pw / 24}
    {@const bw = slot * 0.72}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <svg width={w} height={h} onmousemove={(e) => (on = Math.max(0, Math.min(23, Math.floor((e.offsetX - ML) / slot))))} onmouseleave={() => (on = null)}>
      {#each scale.ticks as v (v)}
        {@const y = MT + ph * (1 - v / scale.top)}
        <line x1={ML} x2={w - MR} y1={y} y2={y} class="grid" />
        <text x={w - MR + 5} {y} text-anchor="start" dominant-baseline="middle">{fmtTick(v)}</text>
      {/each}
      {#if on != null}<rect x={ML + slot * on} y={MT} width={slot} height={ph} class="band" />{/if}
      {#each w > 640 ? [0, 3, 6, 9, 12, 15, 18, 21] : [0, 6, 12, 18] as hr (hr)}
        <text x={ML + slot * (hr + 0.5)} y={h - 4} text-anchor="middle">{tn('analytics.hourFmt', hr)}</text>
      {/each}
      {#each Array.from({ length: 24 }, (_, i) => i) as hr (hr)}
        {@const x = ML + slot * (hr + 0.5) - bw / 2}
        {@const stack = series.map((s) => (s.hours[hr] ?? 0) * 100)}
        {#each series as s, i (s.item ?? s.provider)}
          {#if stack[i] > 0}
            {@const below = stack.slice(0, i).reduce((a, b) => a + b, 0)}
            {@const y1 = MT + ph * (1 - below / scale.top)}
            {@const y2 = MT + ph * (1 - (below + stack[i]) / scale.top)}
            <rect {x} y={y2} width={bw} height={Math.max(0.5, y1 - y2)} fill={s.color} rx="1.5" />
          {/if}
        {/each}
      {/each}
    </svg>
    {#if on != null}{@const n = on}<Tip x={ML + slot * (n + 0.5)} {w} title={tn('analytics.hourFmt', n)} total={tf('analytics.ppFmt', num(tot[n]))} rows={series.map((s) => ({ name: s.name, color: s.color, value: tf('analytics.ppFmt', num((s.hours[n] ?? 0) * 100)) }))} />{/if}
  {/snippet}
</ChartBox>

<style>
  .grid { stroke: var(--grid); stroke-width: 1; }
  .band { fill: var(--track); }
</style>
