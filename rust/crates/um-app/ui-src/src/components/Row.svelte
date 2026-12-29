<script lang="ts">
  import type { Snippet } from 'svelte';
  import InfoTip from './InfoTip.svelte';
  let { label, note = '', help = '', disabled = false, children }: { label: string; note?: string; help?: string; disabled?: boolean; children: Snippet } = $props();
</script>
<div class="row settings-row" data-label={label} class:disabled aria-disabled={disabled || undefined}>
  <div class="l">{label}{#if help}<InfoTip text={help} />{/if}{#if note}<small class="control-note">{note}</small>{/if}</div>
  <div class="row-controls">{@render children()}</div>
</div>
