<script lang="ts">
  // 바로 앞 같은 길이 기간과 견주기. 옅은 막대가 앞 기간, 진한 막대가 이번 기간.
  import { t, tf } from '../lib/api.svelte';
  import { num, times, type Series } from './util';
  let { series, itemMode }: { series: Series[]; itemMode: boolean } = $props();
  const list = $derived(series.filter((s) => s.prev != null && (s.consumed > 0 || s.prev > 0)));
  const max = $derived(Math.max(1e-9, ...list.map((s) => Math.max(s.consumed, s.prev!))));
  const val = (v: number) => (itemMode ? tf('analytics.ppFmt', num(v * 100)) : tf('analytics.timesFmt', times(v)));
  const signed = (p: number) => `${p > 0 ? '+' : p < 0 ? '-' : ''}${Math.abs(p)}%`;
  const change = (s: Series) => (s.prev! < 0.005 ? t('an.newUse') : signed(Math.round((s.consumed / s.prev! - 1) * 100)));
</script>

{#if list.length === 0}
  <p>{t('an.noPrev')}</p>
{:else}
  <div class="list">
    {#each list as s (s.item ?? s.provider)}
      <div class="cmp">
        <div class="head"><span>{s.name}</span><em>{val(s.prev!)} → {val(s.consumed)}</em><b>{change(s)}</b></div>
        <span class="bar pale" style:width="{(s.prev! / max) * 100}%" style:background={s.color}></span>
        <span class="bar" style:width="{(s.consumed / max) * 100}%" style:background={s.color}></span>
      </div>
    {/each}
  </div>
{/if}

<style>
  p { margin: auto; font-size: 14px; color: var(--text2); text-align: center; white-space: pre-line; }
  .list { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; gap: 12px; padding-top: 4px; }
  .cmp { display: flex; flex-direction: column; gap: 4px; }
  .head { display: flex; gap: 8px; font-size: 13px; line-height: 16px; color: var(--text2); }
  .head span { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  em { font-style: normal; color: var(--muted); }
  b { min-width: 44px; text-align: right; font-weight: 600; color: var(--ink); }
  .bar { height: 6px; min-width: 2px; border-radius: 3px; }
  .pale { opacity: .35; }
</style>
