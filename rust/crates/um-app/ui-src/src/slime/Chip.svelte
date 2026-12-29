<script lang="ts">
  // 누르면 위젯이 들어가는 단추. check면 다시 눌러 뺀다.
  let { label, note = '', on = false, check = false, count = 0, onclick }: { label: string; note?: string; on?: boolean; check?: boolean; count?: number; onclick: () => void } = $props();
</script>
<button class="chip" aria-pressed={on} title={note || undefined} {onclick}>
  <svg viewBox="0 0 12 12" aria-hidden="true"><path d={check && on ? 'm2.5 6.5 2.5 2.5 4.5-5.5' : 'M6 2.5v7M2.5 6h7'} /></svg>{label}{#if count}<span class="num">{count}</span>{/if}
</button>
<style>
  .chip.chip { display: inline-flex; align-items: center; gap: 4px; color: var(--muted); }
  .chip.chip[aria-pressed=true] { background: var(--seg); color: var(--ink); }
  svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .num { font-variant-numeric: tabular-nums; opacity: .7; }
</style>
