<script lang="ts">
  // 비중을 한 줄로 이은 띠와 그 아래 목록.
  import { tf } from '../lib/api.svelte';
  import { times, type Series } from './util';
  // bare = 띠 없이 목록만(도넛 옆).
  let { series, bare = false }: { series: Series[]; bare?: boolean } = $props();
  const data = $derived(series.filter((s) => s.consumed > 0).sort((a, b) => b.consumed - a.consumed));
  const sum = $derived(data.reduce((a, s) => a + s.consumed, 0));
</script>

{#if !bare}<div class="strip">{#each data as s (s.provider)}<span style:flex-grow={s.consumed} style:background={s.color} title={s.name}></span>{/each}</div>{/if}
<ul class:bare>
  {#each data as s (s.provider)}
    <li><i style:background={s.color}></i><span>{s.name}</span><em>{tf('analytics.timesFmt', times(s.consumed))}</em><b>{Math.round((s.consumed / sum) * 100)}%</b></li>
  {/each}
</ul>

<style>
  .strip { display: flex; gap: 2px; height: 32px; margin: 8px 0; border-radius: 8px; overflow: hidden; flex: none; }
  .strip span { flex-basis: 0; min-width: 2px; }
  ul { list-style: none; margin: 0; padding: 0; overflow: auto; }
  ul.bare { align-self: center; }
  li { display: flex; align-items: center; gap: 8px; min-height: 28px; font-size: 14px; color: var(--text2); }
  li span { flex: 1; }
  i { width: 8px; height: 8px; border-radius: 4px; }
  em { font-style: normal; font-size: 13px; color: var(--muted); }
  b { width: 40px; text-align: right; font-weight: 600; color: var(--ink); }
</style>
