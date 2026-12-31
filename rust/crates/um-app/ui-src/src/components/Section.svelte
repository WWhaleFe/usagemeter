<script lang="ts">
  // 설정 묶음 상자(Swift `section(_:_)`).
  import type { Snippet } from 'svelte';
  import InfoTip from './InfoTip.svelte';
  import Icon from '../analytics/Icon.svelte';
  let { title = '', help = '', note = '', bare = false, fold = false, action, children }: { title?: string; help?: string; note?: string; bare?: boolean; fold?: boolean; action?: Snippet; children: Snippet } = $props();
</script>

{#if fold}
<!-- 가끔 쓰는 묶음은 접어 둔다. 설정 찾기로 들어오면 펼친다. -->
<details class="fold" data-label={title} class:bare>
  <summary>{title}{#if help}<InfoTip text={help} />{/if}{@render action?.()}<Icon name="chevron.down" size={16} /></summary>
  <div class="body">{@render children()}</div>
</details>
{:else}
<section class="mac settings-section" data-label={title} class:bare>
  {#if title}<h3>{title}{#if help}<InfoTip text={help} />{/if}</h3>{/if}
  {#if note}<p class="section-note">{note}</p>{/if}
  <div class="body">{@render children()}</div>
</section>
{/if}

<style>
  section { margin: 0 0 14px; }
  h3 { font-size: var(--fs); font-weight: 600; margin: 0 0 6px; }
  .body {
    background: var(--surface); border: 1px solid var(--surface-stroke); border-radius: var(--r-card);
    padding: 10px 12px; display: flex; flex-direction: column; gap: 6px;
  }
  section.mac { background: var(--surface); border-radius: 8px; padding: 12px; margin-bottom: 12px; }
  section.mac h3 { margin: 0 0 8px; font-size: 13px; line-height: 16px; font-weight: 700; }
  section.mac .body { background: none; border: none; border-radius: 0; padding: 0; gap: 8px; }
</style>
