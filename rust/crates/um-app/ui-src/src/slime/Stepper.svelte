<script lang="ts">
  import { tf } from '../lib/api.svelte';
  let { label, value, less, more, step }: { label: string; value: number; less: boolean; more: boolean; step: (d: number) => void } = $props();
</script>
<div class="stepper" role="group" aria-label={label}>
  <span>{label}</span>
  <button class="btn" disabled={!less} aria-label={label + ' -'} title={label + ' -'} onclick={() => step(-1)}>-</button>
  <output>{tf('sl.cells', String(value))}</output>
  <button class="btn" disabled={!more} aria-label={label + ' +'} title={label + ' +'} onclick={() => step(1)}>+</button>
</div>
<style>
  .stepper { display: flex; align-items: center; gap: 8px; font-size: 13px; }
  span { color: var(--muted); }
  .btn { width: 32px; padding: 4px; }
  output { min-width: 32px; text-align: center; font-variant-numeric: tabular-nums; }
</style>
