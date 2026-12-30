<script lang="ts">
  // 차트 위 값 표: 가리킨 자리의 이름과 값을 한 번에 읽는다. 오른쪽 절반에서는 왼쪽에 뜬다.
  let { x, w, title, rows, total = '' }: { x: number; w: number; title: string; rows: { name: string; color: string; value: string }[]; total?: string } = $props();
</script>

<div class="readout" style={x > w / 2 ? `right:${w - x + 12}px` : `left:${x + 12}px`}>
  <b>{title}{#if total}<span>{total}</span>{/if}</b>
  {#each rows as r (r.name)}<p><i style:background={r.color}></i><span>{r.name}</span><em>{r.value}</em></p>{/each}
</div>

<style>
  .readout { position: absolute; top: 0; z-index: 2; min-width: 148px; padding: 8px 12px; border-radius: 8px; background: var(--ink); color: var(--tip); font-size: 13px; line-height: 20px; pointer-events: none; font-variant-numeric: tabular-nums; }
  b { display: flex; justify-content: space-between; gap: 16px; font-weight: 600; }
  p { display: flex; align-items: center; gap: 8px; margin: 0; white-space: nowrap; }
  p span { flex: 1; }
  i { width: 8px; height: 8px; border-radius: 4px; flex: none; }
  em { font-style: normal; font-weight: 600; }
</style>
