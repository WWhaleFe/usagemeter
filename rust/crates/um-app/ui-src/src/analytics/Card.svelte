<script lang="ts">
  // 차트 카드(Swift `card`, AnalyticsView.swift:613-624: 아이콘+제목, 설명 2줄, 내용).
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  import Segmented from '../components/Segmented.svelte';
  // height = null이면 내용 높이를 따른다(목록 카드).
  // forms = 고를 수 있는 표시 형태.
  let { title, desc, icon, height = 264, forms = [], form = '', onform, children }:
    { title: string; desc: string; icon: string; height?: number | null; forms?: { value: string; label: string }[]; form?: string; onform?: (v: string) => void; children: Snippet } = $props();
</script>

<section class="card" style:height={height == null ? null : `${height}px`}>
  <div class="top">
    <h2><Icon name={icon} size={16} />{title}</h2>
    {#if forms.length > 1}<div class="forms"><Segmented label={title} options={forms} value={form} onchange={(v) => onform?.(v)} /></div>{/if}
  </div>
  <p class="desc">{desc}</p>
  {@render children()}
</section>

<style>
  .card { display: flex; flex-direction: column; gap: 8px; padding: 16px 20px; min-width: 0; background: var(--card-bg); border: var(--card-border); border-radius: var(--card-r); }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 28px; }
  .forms { flex: none; }
  .forms :global(div.seg.seg[role="group"]) { padding: 2px; border-radius: 8px; }
  .forms :global(div.seg.seg[role="group"] button) { min-height: 24px; padding: 2px 8px; border-radius: 6px; font-size: 13px; }
  h2 { display: flex; align-items: center; gap: 8px; margin: 0; font-size: 16px; line-height: 20px; font-weight: 600; }
  .desc { margin: 0; font-size: 13px; line-height: 20px; color: var(--muted); display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
</style>
