<script lang="ts">
  // AI마다, 또는 자세히 보기의 한도마다 색을 직접 고른다. 상자에만 쓰고 앱의 AI 색은 바꾸지 않는다.
  import { onDestroy } from 'svelte';
  import { ui, set, t } from '../lib/api.svelte';
  import Row from '../components/Row.svelte';
  import { mergedColors } from './art';
  let { kind }: { kind: 'ai' | 'detail' } = $props();
  const cfg = $derived(ui.s!.slime!);
  // 색판을 끄는 동안 앱이 돌려준 옛 값으로 되돌아가지 않게 고른 값을 먼저 보여 준다.
  let draft = $state<Record<string, string>>({});
  let timer: ReturnType<typeof setTimeout> | undefined;
  const slots = ['sl.pick.five', 'sl.pick.weekly', 'sl.pick.more1', 'sl.pick.more2', 'sl.pick.more3'];
  const rows = $derived.by(() => {
    if (kind === 'detail') return slots.map((key, i) => ({ id: String(i), name: t(key), color: cfg.itemColors[i % cfg.itemColors.length] ?? '#ffffff' }));
    const on = ui.s!.providers.filter(p => ui.s!.slimeAis.includes(p.id)), list = on.length ? on : ui.s!.providers.filter(p => !p.extra);
    const merged = mergedColors(list, cfg.aiColors);
    return list.map(p => ({ id: p.id, name: p.label || p.name, color: merged[p.id] }));
  });
  const own = $derived(kind === 'ai' && Object.keys(cfg.aiColors).length > 0);
  function flush() {
    clearTimeout(timer); timer = undefined;
    if (!Object.keys(draft).length) return;
    if (kind === 'ai') void set('slime', { mainColor: true, ringColor: 'ai', aiColors: { ...cfg.aiColors, ...draft } });
    else void set('slime', { mainColor: true, detailColor: 'item', itemColors: rows.map(r => draft[r.id] ?? r.color) });
  }
  function pick(id: string, color: string) { draft[id] = color; timer ??= setTimeout(flush, 60); }
  $effect(() => { for (const r of rows) if (draft[r.id] === r.color) delete draft[r.id]; });
  onDestroy(() => { if (timer) flush(); });
</script>
<Row label={t(kind === 'ai' ? 'sl.pick.ai' : 'sl.pick.detail')} note={t(kind === 'ai' ? 'sl.pick.aiNote' : 'sl.pick.detailNote')}>
  <div class="picks">
    {#each rows as r (r.id)}
      <label><input type="color" value={draft[r.id] ?? r.color} oninput={(e) => pick(r.id, e.currentTarget.value)} />{r.name}</label>
    {/each}
    {#if own}<button class="btn" onclick={() => { draft = {}; void set('slime', { aiColors: {} }); }}>{t('sl.pick.reset')}</button>{/if}
  </div>
</Row>
<style>
  .picks { display: flex; align-items: center; justify-content: flex-end; gap: 8px 16px; flex-wrap: wrap; }
  label { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; }
  input { width: 32px; height: 24px; padding: 0; border: 1px solid var(--line); border-radius: 4px; background: none; }
  input:focus-visible { outline: 2px solid var(--ink); outline-offset: 4px; }
</style>
