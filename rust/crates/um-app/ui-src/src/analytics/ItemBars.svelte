<script lang="ts">
  // 항목별 소비량 가로 막대(Swift itemUseChart, AnalyticsView.swift:325-340). 막대 끝에 %p 값.
  import { tf } from '../lib/api.svelte';
  import { num, times as fmtTimes, type Series } from './util';

  // times = 회분으로 적는다(AI끼리 견줄 때). 아니면 %p.
  let { series, times = false }: { series: Series[]; times?: boolean } = $props();
  const val = (v: number) => (times ? tf('analytics.timesFmt', fmtTimes(v)) : tf('analytics.ppFmt', num(v * 100)));
  const max = $derived(Math.max(0.0001, ...series.map((s) => s.consumed)));
</script>

<div class="bars">
  {#each series as s (s.item ?? s.provider)}
    <div class="row" title="{s.name}: {val(s.consumed)}">
      <span class="name">{s.name}</span>
      <span class="track"><span class="bar" style:width="{(s.consumed / max) * 100}%" style:background={s.color}></span></span>
      <span class="val">{val(s.consumed)}</span>
    </div>
  {/each}
</div>

<style>
  .bars { flex: 1; min-height: 0; display: flex; flex-direction: column; justify-content: space-around; gap: 6px; overflow: auto; }
  .row { display: grid; grid-template-columns: minmax(48px, 30%) 1fr auto; align-items: center; gap: 8px; min-height: 22px; }
  .name { font-size: 13px; color: var(--text2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .track { display: block; height: 16px; min-width: 0; }
  .bar { display: block; height: 100%; min-width: 2px; border-radius: 3px; }
  .val { font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }
</style>
