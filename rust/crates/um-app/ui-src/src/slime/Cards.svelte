<script lang="ts">
  import { t } from '../lib/api.svelte';
  let { items, value, onchange, dark = false, disabled = false, columns = 4 }: {
    items: { value: string; name: string; desc: string; art: string; active?: boolean }[];
    value?: string; onchange: (value: string) => void; dark?: boolean; disabled?: boolean; columns?: number;
  } = $props();
</script>
<div class="pg" class:dark class:disabled title={disabled ? t('rel.off') : undefined} style:--columns={columns}>
  {#each items as item (item.value)}
    <button class="pc" {disabled} aria-pressed={item.active ?? value === item.value} onclick={() => onchange(item.value)} data-label={t(item.name)}>
      <span class="art" aria-hidden="true">{@html item.art}</span>
      <b>{t(item.name)}</b><small>{t(item.desc)}</small>
    </button>
  {/each}
</div>
<style>
  .pg { display: grid; grid-template-columns: repeat(var(--columns), minmax(0, 1fr)); gap: 12px; }
  .pc { border: 1px solid var(--line); border-radius: 12px; background: var(--card); padding: 12px; text-align: start; display: flex; flex-direction: column; min-width: 0; color: var(--ink); }
  .pc:hover { border-color: var(--muted); }
  .pc[aria-pressed=true] { outline: 2px solid var(--ink); outline-offset: -2px; }
  .pc:focus-visible { outline: 2px solid var(--ink); outline-offset: 4px; }
  b { font-size: 13px; font-weight: 600; margin-top: 12px; }
  small { word-break: keep-all; font-size: 12px; line-height: 20px; color: var(--muted); }
  .art { display: flex; align-items: center; justify-content: center; gap: 8px; height: 80px; width: 100%; border-radius: 8px; background: var(--seg); position: relative; overflow: hidden; }
  .pg:not(.dark) .art { background: linear-gradient(#8fb4d6 0 46%, #64857c 46% 70%, #c5a43f 70%); }
  .dark .art { background: #000; }
  .art :global(svg) { max-width: 100%; max-height: 100%; }
  @media (max-width: 880px) { .pg { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
</style>
