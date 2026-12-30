<script lang="ts">
  // 잔여량 추이 선 차트(Swift remainingChart, AnalyticsView.swift:372-396): y 0~100%, x = 기간 시작~지금. 아래에 범례 한 줄.
  import ChartBox from './ChartBox.svelte';
  import Tip from './Tip.svelte';
  import { fmtHM, fmtMD, timeTicks, type Series } from './util';

  let { series, since, now }: { series: Series[]; since: number; now: number } = $props();
  const ticks = $derived(timeTicks(since, now));
  // 리셋으로 솟은 곳에서 끊는다. 쓰는 동안은 굵은 선, 리셋은 가는 점선.
  const runs = (p: [number, number][]) => {
    const out: [number, number][][] = [];
    p.forEach((v, i) => { if (i === 0 || v[1] - p[i - 1][1] > 0.05) out.push([v]); else out[out.length - 1].push(v); });
    return out;
  };
  const last = (s: Series) => (s.remaining.length ? `${Math.round(s.remaining.at(-1)![1] * 100)}%` : '-');
  let hx = $state<number | null>(null);
  const at = (s: Series, t: number) => { let v: number | null = null; for (const [a, r] of s.remaining) { if (a > t) break; v = r; } return v; };
  const ML = 4, MR = 48;
  const MB = 20, MT = 6;
</script>

<div class="wrap">
  <ChartBox>
    {#snippet children(w: number, h: number)}
      {@const pw = w - ML - MR}
      {@const ph = h - MB - MT}
      {@const X = (t: number) => ML + ((t - since) / (now - since)) * pw}
      {@const Y = (r: number) => MT + ph * (1 - r)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <svg width={w} height={h} onmousemove={(e) => (hx = Math.max(ML, Math.min(ML + pw, e.offsetX)))} onmouseleave={() => (hx = null)}>
        {#each [0, 50, 100] as v (v)}
          <line x1={ML} x2={w - MR} y1={Y(v / 100)} y2={Y(v / 100)} class="grid" />
          <text x={w - MR + 5} y={Y(v / 100)} text-anchor="start" dominant-baseline="middle">{v}%</text>
        {/each}
        {#each ticks as tk (tk.t)}
          <line x1={X(tk.t)} x2={X(tk.t)} y1={MT} y2={MT + ph} class="grid v" />
          <text x={X(tk.t)} y={h - 4} text-anchor="middle">{tk.label}</text>
        {/each}
        {#each series as s (s.item ?? s.provider)}
          {@const rs = runs(s.remaining)}
          {#each rs as r, i (i)}
            {#if i > 0}{@const p = rs[i - 1].at(-1)!}<line x1={X(p[0])} y1={Y(p[1])} x2={X(r[0][0])} y2={Y(r[0][1])} stroke={s.color} stroke-width="1" stroke-dasharray="2 3" />{/if}
            <polyline points={r.map(([t, v]) => `${X(t).toFixed(1)},${Y(v).toFixed(1)}`).join(' ')} fill="none" stroke={s.color} stroke-width="2.4" stroke-linejoin="round" stroke-linecap="round" />
          {/each}
        {/each}
        {#if hx != null}<line x1={hx} x2={hx} y1={MT} y2={MT + ph} class="cursor" />{/if}
      </svg>
      {#if hx != null}
        {@const t = since + ((hx - ML) / pw) * (now - since)}
        {@const d = new Date(t * 1000)}
        <Tip x={hx} {w} title={`${fmtMD(d)} ${fmtHM(d)}`} rows={series.map((s) => { const v = at(s, t); return { name: s.name, color: s.color, value: v == null ? '-' : `${Math.round(v * 100)}%` }; })} />
      {/if}
    {/snippet}
  </ChartBox>
  <div class="legend">
    {#each series as s (s.item ?? s.provider)}
      <span><i style:background={s.color}></i>{s.name}<b>{last(s)}</b></span>
    {/each}
  </div>
</div>

<style>
  .wrap { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 6px; }
  .grid { stroke: var(--grid); stroke-width: 1; }
  .grid.v { stroke-dasharray: 2 3; }
  .cursor { stroke: var(--ink); stroke-width: 1; }
  .legend b { font-weight: 600; color: var(--ink); }
  .legend { display: flex; flex-wrap: wrap; gap: 4px 16px; font-size: 13px; line-height: 20px; color: var(--text2); }
  .legend span { display: inline-flex; align-items: center; gap: 4px; white-space: nowrap; }
  .legend i { width: 8px; height: 8px; border-radius: 50%; }
</style>
