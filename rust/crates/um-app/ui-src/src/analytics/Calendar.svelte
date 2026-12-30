<script lang="ts">
  // 남아 있는 기록(35일)을 하루씩. 달력은 농도, 막대는 AI별로 쌓은 높이.
  import { tf, ui } from '../lib/api.svelte';
  import ChartBox from './ChartBox.svelte';
  import { fmtMD, times, type Daily } from './util';
  let { daily, now, form, base }: { daily: Daily[]; now: number; form: string; base: string } = $props();
  const key = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime() / 1000;
  const days = $derived.by(() => {
    const maps = daily.map((s) => new Map(s.days));
    return Array.from({ length: 35 }, (_, i) => {
      const d = new Date(now * 1000);
      d.setDate(d.getDate() - 34 + i);
      const parts = maps.map((m) => m.get(key(d)) ?? 0);
      return { d, parts, sum: parts.reduce((a, b) => a + b, 0) };
    });
  });
  const max = $derived(Math.max(1e-9, ...days.map((x) => x.sum)));
  const lead = $derived(days[0].d.getDay());
  const weeks = $derived(Math.ceil((lead + 35) / 7));
  const names = $derived(Array.from({ length: 7 }, (_, i) => new Intl.DateTimeFormat(ui.s!.lang, { weekday: 'short' }).format(new Date(2023, 0, 1 + i))));
  const tip = (x: { d: Date; sum: number }) => `${fmtMD(x.d)}: ${tf('analytics.timesFmt', times(x.sum))}`;
</script>

<ChartBox>
  {#snippet children(w: number, h: number)}
    <svg width={w} height={h}>
      {#if form === 'bars'}
        {@const slot = w / 35}
        {#each days as x, i (i)}
          {#each x.parts as v, k (k)}
            {#if v > 0}
              {@const below = x.parts.slice(0, k).reduce((a, b) => a + b, 0)}
              <rect x={slot * i + slot * 0.14} width={slot * 0.72} y={4 + (h - 24) * (1 - (below + v) / max)} height={Math.max(0.5, ((h - 24) * v) / max)} rx="1.5" fill={daily[k].color}><title>{tip(x)}</title></rect>
            {/if}
          {/each}
          {#if (34 - i) % 7 === 0}<text x={slot * (i + 0.5)} y={h - 4} text-anchor={i > 30 ? 'end' : 'middle'}>{fmtMD(x.d)}</text>{/if}
        {/each}
        <line x1="0" x2={w} y1={h - 20} y2={h - 20} class="g" />
      {:else}
        {@const cw = w / 7}
        {@const ch = (h - 20) / weeks}
        {#each names as n, i (i)}<text x={cw * (i + 0.5)} y="12" text-anchor="middle">{n}</text>{/each}
        {#each days as x, i (i)}
          {@const c = (lead + i) % 7}
          {@const r = Math.floor((lead + i) / 7)}
          {@const a = x.sum > 0 ? 0.15 + 0.85 * (x.sum / max) : 0}
          <rect x={cw * c + 2} y={20 + ch * r + 2} width={cw - 4} height={ch - 4} rx="4" class="empty" />
          {#if a}<rect x={cw * c + 2} y={20 + ch * r + 2} width={cw - 4} height={ch - 4} rx="4" fill={base} fill-opacity={a}><title>{tip(x)}</title></rect>{/if}
          <text x={cw * (c + 0.5)} y={20 + ch * (r + 0.5)} text-anchor="middle" dominant-baseline="central" class="day">{x.d.getDate() === 1 || i === 0 ? fmtMD(x.d) : x.d.getDate()}</text>
        {/each}
      {/if}
    </svg>
  {/snippet}
</ChartBox>

<style>
  .g { stroke: var(--grid); }
  .empty { fill: var(--track); }
  svg .day { fill: var(--ink); pointer-events: none; }
</style>
