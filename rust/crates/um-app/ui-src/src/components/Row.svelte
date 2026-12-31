<script lang="ts">
  import type { Snippet } from 'svelte';
  import { t } from '../lib/api.svelte';
  import InfoTip from './InfoTip.svelte';
  let { label, note = '', help = '', disabled = false, more, children }: { label: string; note?: string; help?: string; disabled?: boolean; more?: Snippet; children: Snippet } = $props();
</script>
<div class="row settings-row" data-label={label} class:disabled aria-disabled={disabled || undefined} title={disabled ? t('rel.off') : undefined}>
  <div class="l">{label}{#if help}<InfoTip text={help} />{/if}{#if note}<small class="control-note">{note}</small>{/if}{@render more?.()}</div>
  <div class="row-controls">{@render children()}</div>
</div>
