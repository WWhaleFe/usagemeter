<script lang="ts">
  import { ui, set, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Live from './Live.svelte';
  import Cards from './Cards.svelte';
  import { labels } from './labels';
  import { presets, type Preset } from './presets';
  import { formArt } from './choices';
  import { defaults } from './defaults';
  import { ring, aiArt, detailArt, themeArt, mergedColors, type Config } from './art';
  import ColorPick from './ColorPick.svelte';
  import MySets from './MySets.svelte';
  // group = presets.ts의 묶음 이름, 'mine'은 저장한 색. title이 있으면 다른 화면 안에 접힌 채로 들어간다.
  let { group, title = '' }: { group: string; title?: string } = $props();
  import { makeLayout, type LayoutId } from './layouts';
  const ringSample = { rings: 'both', main: 'fiveHour', center: 'num', pace: false };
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
  /** 상자의 생김새만 크게. 재질이나 고리가 섞이면 모서리와 자락의 차이가 보이지 않는다. */
  function boxArt(o: Config) {
    const r = (o.fitR ? (ui.s?.platform === 'win' ? 12 : 26) : o.radius) * .7, f = o.flare * .6, y = o.floatGap * .8;
    const d = o.boxForm === 'float' ? `M24 ${y + r}q0-${r} ${r}-${r}H${104 - r}q${r} 0 ${r} ${r}V${y + 48 - r}q0 ${r}-${r} ${r}H${24 + r}q-${r} 0-${r}-${r}z`
      : `M${24 - f} 0Q24 0 24 ${f}V${54 - r}q0 ${r} ${r} ${r}H${104 - r}q${r} 0 ${r}-${r}V${f}Q104 0 ${104 + f} 0z`;
    const cy = o.boxForm === 'float' ? y + 24 : 27;
    return `<svg width="128" height="80" viewBox="0 0 128 80"><path d="${d}"/>${[50, 78].map(x => `<circle cx="${x}" cy="${cy}" r="8" fill="none" stroke="#fff" stroke-width="3"/>`).join('')}</svg>`;
  }
  function art(p: Preset) {
    const o = view(p.s);
    if (group === 'box') return boxArt(o);
    if (group === 'theme') return themeArt(o);
    // 고리가 하나뿐이어도 놓는 방법의 차이가 보이게 둘로 그린다.
    if (group === 'ring') Object.assign(o, ringSample);
    if (group === 'ai') return aiArt(o);
    if (group === 'detail') return detailArt(o);
    if (group === 'form' || p.a) return `<svg width="120" height="80" viewBox="0 0 96 56">${formArt[p.a || 'slime']}</svg>`;
    if (['ring', 'info', 'color'].includes(group)) return ring(0, group === 'color' ? 46 : 54, o, fill) + (group === 'color' ? ring(2,46,o,fill) : '');
    if (o.mode === 'line') return `<svg width="120" height="80" viewBox="0 0 96 56">${formArt.line}</svg>`;
    const bg = o.mat === 'glass' ? (o.tone === 'light' ? '#d2d6d9' : '#303841') : o.mat === 'bar' ? '#36434e' : '#000';
    const r = (o.fitR ? (ui.s?.platform === 'win' ? 12 : 26) : o.radius) * .6;
    const box = o.boxForm === 'float' ? `M8 ${8+r}Q8 8 ${8+r} 8H${120-r}Q120 8 120 ${8+r}V${72-r}Q120 72 ${120-r} 72H${8+r}Q8 72 8 ${72-r}` : `M${8-o.flare*.2} 0Q8 0 8 8V${64-r}Q8 64 ${8+r} 64H${120-r}Q120 64 120 ${64-r}V8Q120 0 ${120+o.flare*.2} 0`;
    const y = o.boxForm === 'float' ? 19 : 8;
    return `<svg width="128" height="80" viewBox="0 0 128 80">${group === 'kit' && o.mode === 'both' ? '<rect x="1" y="1" width="126" height="78" rx="6" fill="none" stroke="#d97857" stroke-width="2"/>' : ''}<path d="${box}" fill="${bg}" fill-opacity="${1-o.clear/100}"/><g transform="translate(18 ${y})">${ring(0,42,o,fill)}</g><g transform="translate(68 ${y})">${ring(2,42,o,fill)}</g></svg>`;
  }
  const items = $derived((presets[group] || []).filter(p => ui.s?.glass || p.s?.mat !== 'glass').map((p,i) => ({value:String(i),name:p.n,desc:p.d,art:art(p),active:same(p),group:p.g})));
  /** 같은 제목끼리 묶는다. 이 기기에 없는 카드를 뺀 뒤라 빈 묶음은 생기지 않는다. */
  const parts = $derived([...new Set(items.map(i => i.group))].map(g => ({ g, items: items.filter(i => i.group === g) })));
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
    <MySets kind="colors" art={(s) => themeArt(view(s))} apply={(colors) => { remember(); void set('slime', lighten(colors)); }} />
  {:else}
    {#if group === 'kit'}<MySets kind="presets" art={(s) => art({ n: '', d: '', s })} apply={(s) => { remember(); void set('slime', JSON.parse(JSON.stringify(s))); }} />{/if}
    <Section title={group === 'kit' ? t('sl.mp.ready') : title} fold={!!title} action={title ? undoButton : undefined} bare>
      {#each parts as part (part.g)}
        {#if part.g}<h4 class="part">{t(part.g)}</h4>{/if}
        <Cards items={part.items} dark={['ai','detail','theme','ring','info','color'].includes(group)} onchange={choose} />
      {/each}
    </Section>
    {#if group === 'ai' || group === 'detail'}<Section title={t('sl.pick.title')}><ColorPick kind={group} /></Section>{/if}
  {/if}
{/if}
<style>
  /* 접힌 묶음에서는 제목 줄 오른쪽, 따로 선 화면에서는 화면 제목 오른쪽. */
  .undo { margin-left: auto; }
  .part { margin: 20px 0 8px; font-size: 13px; line-height: 20px; font-weight: 600; color: var(--muted); }
  .part:first-child { margin-top: 0; }
  .undo.top { position: absolute; top: 28px; right: 28px; }
</style>
