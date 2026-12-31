<script lang="ts">
  // 지금 상자 색(내 색)이나 상자 설정(내 프리셋) 한 벌을 이름 붙여 저장하고 다시 쓴다.
  import { ui, set, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Row from '../components/Row.svelte';
  import type { Config } from './art';
  let { kind, art, apply }: { kind: 'colors' | 'presets'; art: (values: Config) => string; apply: (values: Config) => void } = $props();
  const MAX = 20;
  const COLOR_KEYS = ['mainColor', 'ringColor', 'color', 'aiColors', 'subMode', 'subAmt', 'sub1', 'sub2', 'warn', 'warnSub', 'w75', 'w90', 'detailColor', 'itemColors', 'bgOn', 'bg', 'tapOwn', 'tapColor'];
  /** 프리셋에 담지 않는 것: 저장 목록, 자리와 화면, 단축키 글쇠, 메뉴바와 정보 카드. */
  const OWN_KEYS = ['myColors', 'myPresets', 'places', 'placeOff', 'screens', 'screenIds', 'hotkey', 'modKey', 'tapAt', 'tapPlace', 'tapPos', 'posMode', 'pos', 'boxPlace', 'boxPos', 'hotPlace', 'hotPos', 'trayLeft', 'trayRight', 'trayInfo', 'trayHover', 'cardView', 'lineView', 'lineInfo'];
  const color = $derived(kind === 'colors');
  const text = (key: string) => t((color ? 'sl.my.' : 'sl.mp.') + key);
  const cfg = $derived(ui.s!.slime! as Config);
  type Saved = { name: string; values: Config };
  const saved = $derived<Saved[]>(color ? ui.s!.slime!.myColors.map(s => ({ name: s.name, values: s.colors })) : ui.s!.slime!.myPresets);
  let name = $state('');
  let removed = $state<Saved[] | null>(null);
  let editing = $state<number | null>(null);
  let newName = $state('');
  function focus(input: HTMLInputElement) { input.select(); }
  function rename(i: number) {
    const n = newName.trim();
    if (n && n !== saved[i].name) void store(saved.map((s, k) => k === i ? { ...s, name: n } : s));
    editing = null;
  }
  const now = () => JSON.parse(JSON.stringify(Object.fromEntries((color ? COLOR_KEYS : Object.keys(cfg).filter(k => !OWN_KEYS.includes(k))).map(k => [k, cfg[k]]))));
  const canonical = (v: any): string => JSON.stringify(v, (_, x) => x && typeof x === 'object' && !Array.isArray(x) ? Object.fromEntries(Object.entries(x).sort(([a], [b]) => a.localeCompare(b))) : x);
  const using = (values: Config) => Object.entries(color ? { mainColor: true, ...values } : values).every(([k, v]) => canonical(cfg[k]) === canonical(v));
  const store = (next: Saved[]) => set('slime', color ? { myColors: next.map(s => ({ name: s.name, colors: s.values })) } : { myPresets: next });
  function save() {
    if (saved.length >= MAX) return;
    let n = saved.length + 1;
    const auto = () => text('title') + ' ' + n;
    while (!name.trim() && saved.some(s => s.name === auto())) n++;
    removed = null;
    editing = null;
    void store([...saved, { name: name.trim() || auto(), values: now() }]);
    name = '';
  }
</script>
<Section title={color ? '' : text('title')} help={color ? undefined : text('note')}>
  <form data-label={text('save')} class="row settings-row" onsubmit={(e) => { e.preventDefault(); save(); }}>
    <input type="text" maxlength="40" placeholder={t('sl.my.name')} aria-label={t('sl.my.name')} bind:value={name} />
    <button class="primary" type="submit" disabled={saved.length >= MAX}>{text('save')}</button>
  </form>
    {#each saved as item, i}
      <div class="row settings-row" data-label={item.name}>
        <span class="art" class:scene={!color} aria-hidden="true">{@html art(item.values)}</span>
        <div class="body" class:editing={editing === i}>
        {#if editing === i}
          <input type="text" maxlength="40" aria-label={t('sl.my.rename')} placeholder={item.name} use:focus bind:value={newName}
            onkeydown={(e) => { if (e.key === 'Enter' && !e.isComposing) rename(i); if (e.key === 'Escape') { e.stopPropagation(); editing = null; } }} />
          <div class="row-controls">
            <button onclick={() => editing = null}>{t('acct.cancel')}</button>
            <button class="primary" onclick={() => rename(i)}>{t('acct.save')}</button>
          </div>
        {:else}
        <b>{item.name}</b>
        <div class="row-controls">
          <button disabled={using(item.values)} onclick={() => apply(item.values)}>{t(using(item.values) ? 'sl.my.using' : 'sl.my.apply')}</button>
          <button disabled={using(item.values)} title={text('replaceNote')} onclick={() => store(saved.map((s, n) => n === i ? { ...s, values: now() } : s))}>{text('replace')}</button>
          <button aria-label={t('sl.my.rename') + ' ' + item.name} onclick={() => { newName = item.name; editing = i; }}>{t('sl.my.rename')}</button>
          <button aria-label={t('set.delete') + ' ' + item.name} onclick={() => { removed = saved; editing = null; void store(saved.filter((_, n) => n !== i)); }}>{t('set.delete')}</button>
        </div>
        {/if}
        </div>
      </div>
    {:else}<p class="caption">{text('empty')}</p>{/each}
    {#if removed}<Row label={text('removed')}><button onclick={() => { editing = null; void store(removed!); removed = null; }}>{t('sl.my.undo')}</button></Row>{/if}
</Section>
<style>
  input { flex: 1; min-width: 0; }
  /* 이름을 위, 버튼을 아래에 둬 언어와 폭이 달라도 이름 자리가 줄지 않는다. 고칠 때도 높이가 같다. */
  .body { flex: 1; min-width: 0; min-height: 60px; display: flex; flex-direction: column; justify-content: center; gap: 8px; }
  .body.editing { flex-direction: row; align-items: center; }
  .body .row-controls { margin: 0; justify-content: flex-start; flex-wrap: wrap; }
  .body.editing .row-controls { flex: none; }
  b { font-size: 13px; font-weight: 600; overflow-wrap: anywhere; }
  .art { flex: none; display: flex; border-radius: 8px; background: #000; padding: 0 4px; }
  .art :global(svg) { width: 88px; height: 52px; }
  .scene { background: linear-gradient(#8fb4d6 0 46%, #64857c 46% 70%, #c5a43f 70%); }
</style>
