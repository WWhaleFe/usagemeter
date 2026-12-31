<script lang="ts">
  import { ui, set, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Live from './Live.svelte';
  import Cards from './Cards.svelte';
  import { labels } from './labels';
  import { presets, type Preset } from './presets';
  import { formArt } from './choices';
  import { defaults } from './defaults';
  import { ring, aiArt, detailArt, mergedColors, type Config } from './art';
  import ColorPick from './ColorPick.svelte';
  import MySets from './MySets.svelte';
  // group = presets.ts의 묶음 이름, 'mine'은 저장한 색. title이 있으면 다른 화면 안에 접힌 채로 들어간다.
  let { group, title = '' }: { group: string; title?: string } = $props();
  import { makeLayout, type LayoutId } from './layouts';
  let previous = $state<Config | null>(null);
  // 색을 고르면 꺼 둔 메인 색도 함께 켠다.
  const lighten = (s: Config = {}): Config => 'ringColor' in s || 'detailColor' in s ? { mainColor: true, ...s } : { ...s };
  // 그림에 쓸 값: 앱의 AI 색과 세부 항목 색을 채운다.
  const view = (s: Config = {}): Config => {
    const o: Config = { ...defaults, ...cfg, ...lighten(s) }, providers = ui.s?.providers || [];
    return { ...o, aiColors: mergedColors(providers, o.aiColors), subColors: Object.fromEntries(providers.map(p => [p.id, p.items.map(i => i.color)])) };
  };
  const cfg = $derived(ui.s?.slime);
  const fill = $derived(ui.s?.main.barFillMode || 'remaining');
  const canonical = (value: any): string => JSON.stringify(value, (key, v) => key === 'ai' && !v ? undefined : v && typeof v === 'object' && !Array.isArray(v) ? Object.fromEntries(Object.entries(v).sort(([a],[b]) => a.localeCompare(b))) : v);
  function same(p: Preset) {
    if (!cfg) return false;
    const s: Config = cfg;
    if (group === 'form' && s.mode === 'line') return false;
    if (!Object.entries(lighten(p.s)).every(([k,v]) => canonical(s[k]) === canonical(v))) return false;
    if (!p.lay) return true;
    if (p.lay === 'base') return cfg.layouts === null;
    const current = cfg.layouts;
    if (!current) return false;
    const simplify = (l: any) => ({ ...l, c: { c:0,r:0,w:l.c.w.map((o: any) => ({t:o.t,...(o.ai ? {ai:o.ai}:{}),w:o.w})) } });
    return canonical(simplify(current)) === canonical(simplify(makeLayout(p.lay as LayoutId, ui.s?.slimeAis || [])));
  }
  function art(p: Preset) {
    const o = view(p.s);
    if (group === 'ai') return aiArt(o);
    if (group === 'detail') return detailArt(o);
    if (group === 'form' || p.a) return `<svg width="120" height="80" viewBox="0 0 96 56">${formArt[p.a || 'slime']}</svg>`;
    if (group === 'ring' || group === 'color') return ring(0, group === 'ring' ? 54 : 46,o,fill) + (group === 'color' ? ring(2,46,o,fill) : '');
    if (o.mode === 'line') return `<svg width="120" height="80" viewBox="0 0 96 56">${formArt.line}</svg>`;
    const bg = o.mat === 'glass' ? (o.tone === 'light' ? '#d2d6d9' : '#303841') : o.mat === 'bar' ? '#36434e' : '#000';
    const r = (o.fitR ? (ui.s?.platform === 'win' ? 12 : 26) : o.radius) * .6;
    const box = o.boxForm === 'float' ? `M8 ${8+r}Q8 8 ${8+r} 8H${120-r}Q120 8 120 ${8+r}V${72-r}Q120 72 ${120-r} 72H${8+r}Q8 72 8 ${72-r}` : `M${8-o.flare*.2} 0Q8 0 8 8V${64-r}Q8 64 ${8+r} 64H${120-r}Q120 64 120 ${64-r}V8Q120 0 ${120+o.flare*.2} 0`;
    const y = o.boxForm === 'float' ? 19 : 8;
    return `<svg width="128" height="80" viewBox="0 0 128 80">${o.mode === 'both' ? '<rect x="1" y="1" width="126" height="78" rx="6" fill="none" stroke="#d97857" stroke-width="2"/>' : ''}<path d="${box}" fill="${bg}" fill-opacity="${1-o.clear/100}"/><g transform="translate(18 ${y})">${ring(0,42,o,fill)}</g><g transform="translate(68 ${y})">${ring(2,42,o,fill)}</g></svg>`;
  }
  const items = $derived((presets[group] || []).filter(p => ui.s?.glass || p.s?.mat !== 'glass').map((p,i) => ({value:String(i),name:p.n,desc:p.d,art:art(p),active:same(p)})));
  function remember() { const { myColors: _colors, myPresets: _presets, ...rest } = JSON.parse(JSON.stringify(cfg)); previous = rest; }
  async function choose(value: string) {
    if (!cfg) return;
    const p = (presets[group] || []).filter(p => ui.s?.glass || p.s?.mat !== 'glass')[Number(value)];
    remember();
    const patch: Config = lighten(p.s);
    // 상자를 여는 방법을 고르면 꺼 둔 상자도 켠다.
    if (group === 'form' && cfg.mode === 'line') patch.mode = 'both';
    if (p.lay) patch.layouts = p.lay === 'base' ? null : makeLayout(p.lay as LayoutId, ui.s?.slimeAis || []);
    await set('slime',patch);
  }
  async function undo() { if (previous) { const saved = previous; previous = null; await set('slime',saved); } }
</script>
{#snippet undoButton()}
  <button class="undo" class:top={!title} disabled={!previous} onclick={(e) => { e.preventDefault(); void undo(); }}>{t(labels['되돌리기'])}</button>
{/snippet}
{#if cfg}
  {#if !title}<Live />{@render undoButton()}{/if}
  {#if group === 'mine'}
    <MySets kind="colors" art={(s) => aiArt(view(s)) + detailArt(view(s))} apply={(colors) => { remember(); void set('slime', lighten(colors)); }} />
  {:else}
    {#if group === 'kit'}<MySets kind="presets" art={(s) => art({ n: '', d: '', s })} apply={(s) => { remember(); void set('slime', JSON.parse(JSON.stringify(s))); }} />{/if}
    <Section title={group === 'kit' ? t('sl.mp.ready') : title} fold={!!title} action={title ? undoButton : undefined} bare>
      <Cards {items} dark={['ai','detail','ring','color'].includes(group)} onchange={choose} />
    </Section>
    {#if group === 'ai' || group === 'detail'}<Section title={t('sl.pick.title')}><ColorPick kind={group} /></Section>{/if}
  {/if}
{/if}
<style>
  /* 접힌 묶음에서는 제목 줄 오른쪽, 따로 선 화면에서는 화면 제목 오른쪽. */
  .undo { margin-left: auto; }
  .undo.top { position: absolute; top: 28px; right: 28px; }
</style>
