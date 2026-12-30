<script lang="ts">
  // 계열마다 작은 그래프 하나씩. 겹치지 않아 각자의 오르내림이 잘 보인다.
  import ChartBox from './ChartBox.svelte';
  import type { Series } from './util';
  let { series, since, now }: { series: Series[]; since: number; now: number } = $props();
</script>

<div class="grid">
  {#each series as s (s.item ?? s.provider)}
    {@const last = s.remaining.at(-1)?.[1]}
    <div class="one">
      <div class="head"><i style:background={s.color}></i><span>{s.name}</span><b>{last == null ? '-' : `${Math.round(last * 100)}%`}</b></div>
      <ChartBox>
        {#snippet children(w: number, h: number)}
          {@const X = (t: number) => ((t - since) / (now - since)) * w}
          {@const Y = (r: number) => 2 + (h - 4) * (1 - r)}
          {@const pts = s.remaining.map(([t, r]) => `${X(t).toFixed(1)},${Y(r).toFixed(1)}`)}
          <svg width={w} height={h}>
            {#each [0, 0.5, 1] as v (v)}<line x1="0" x2={w} y1={Y(v)} y2={Y(v)} class="g" />{/each}
            {#if pts.length > 1}
              <polygon points={`${X(s.remaining[0][0])},${Y(0)} ${pts.join(' ')} ${X(s.remaining.at(-1)![0])},${Y(0)}`} fill={s.color} fill-opacity=".16" />
              <polyline points={pts.join(' ')} fill="none" stroke={s.color} stroke-width="1.8" stroke-linejoin="round" />
            {/if}
          </svg>
        {/snippet}
      </ChartBox>
    </div>
  {/each}
</div>

<style>
  .grid { flex: 1; min-height: 0; display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); grid-auto-rows: minmax(72px, 1fr); gap: 12px 24px; overflow: auto; }
  .one { display: flex; flex-direction: column; gap: 4px; }
  .head { display: flex; align-items: center; gap: 8px; font-size: 13px; line-height: 16px; color: var(--text2); }
  .head span { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  i { width: 8px; height: 8px; border-radius: 4px; }
  b { font-weight: 600; color: var(--ink); }
  .g { stroke: var(--grid); }
</style>
