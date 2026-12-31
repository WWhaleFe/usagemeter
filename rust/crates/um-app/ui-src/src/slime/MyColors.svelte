<script lang="ts">
  // 지금 상자 색 한 벌을 이름 붙여 저장하고 다시 쓴다.
  import { ui, set, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Row from '../components/Row.svelte';
  import { aiArt, detailArt, type Config } from './art';
  let { view, apply }: { view: (colors: Config) => Config; apply: (colors: Config) => void } = $props();
  const MAX = 20;
  const COLOR_KEYS = ['mainColor', 'ringColor', 'color', 'aiColors', 'subMode', 'subAmt', 'sub1', 'sub2', 'warn', 'warnSub', 'w75', 'w90', 'detailColor', 'itemColors', 'bgOn', 'bg', 'tapOwn', 'tapColor'];
  const cfg = $derived(ui.s!.slime! as Config);
  const saved = $derived(ui.s!.slime!.myColors);
  let name = $state('');
  let removed = $state<typeof saved | null>(null);
  const now = () => JSON.parse(JSON.stringify(Object.fromEntries(COLOR_KEYS.map(k => [k, cfg[k]]))));
  const canonical = (v: any): string => JSON.stringify(v, (_, x) => x && typeof x === 'object' && !Array.isArray(x) ? Object.fromEntries(Object.entries(x).sort(([a], [b]) => a.localeCompare(b))) : x);
  const using = (colors: Config) => Object.entries({ mainColor: true, ...colors }).every(([k, v]) => canonical(cfg[k]) === canonical(v));
  const store = (next: typeof saved) => set('slime', { myColors: next });
  function save() {
    if (saved.length >= MAX) return;
    let n = saved.length + 1;
    const auto = () => t('sl.my.title') + ' ' + n;
    while (!name.trim() && saved.some(s => s.name === auto())) n++;
    removed = null;
    void store([...saved, { name: name.trim() || auto(), colors: now() }]);
    name = '';
  }
</script>
<Section>
  <form data-label={t('sl.my.save')} class="row settings-row" onsubmit={(e) => { e.preventDefault(); save(); }}>
    <input type="text" maxlength="40" placeholder={t('sl.my.name')} aria-label={t('sl.my.name')} bind:value={name} />
    <button class="primary" type="submit" disabled={saved.length >= MAX}>{t('sl.my.save')}</button>
  </form>
    {#each saved as item, i}
      <div class="row settings-row" data-label={item.name}>
        <span class="art" aria-hidden="true">{@html aiArt(view(item.colors))}{@html detailArt(view(item.colors))}</span>
        <b>{item.name}</b>
        <div class="row-controls">
          <button disabled={using(item.colors)} onclick={() => apply(item.colors)}>{t(using(item.colors) ? 'sl.my.using' : 'sl.my.apply')}</button>
          <button disabled={using(item.colors)} title={t('sl.my.replaceNote')} onclick={() => store(saved.map((s, n) => n === i ? { ...s, colors: now() } : s))}>{t('sl.my.replace')}</button>
          <button aria-label={t('set.delete') + ' ' + item.name} onclick={() => { removed = saved; void store(saved.filter((_, n) => n !== i)); }}>{t('set.delete')}</button>
        </div>
      </div>
    {:else}<p class="caption">{t('sl.my.empty')}</p>{/each}
    {#if removed}<Row label={t('sl.my.removed')}><button onclick={() => { void store(removed!); removed = null; }}>{t('sl.my.undo')}</button></Row>{/if}
</Section>
<style>
  form input { flex: 1; }
  b { flex: 1; font-size: 13px; font-weight: 600; overflow-wrap: anywhere; }
  .art { display: flex; border-radius: 8px; background: #000; padding: 0 4px; }
  .art :global(svg) { width: 88px; height: 52px; }
</style>
