<script lang="ts">
  // 상자가 솟는 자리. 화면이 여럿이면 실제 배치대로 그려 화면마다 고른다.
  import { ui, t, act } from '../lib/api.svelte';
  import Row from '../components/Row.svelte';
  import Segmented from '../components/Segmented.svelte';
  import { labels } from './labels';
  import type { Config } from './art';
  import { preview } from './session.svelte';
  let { config, change }: { config: Config; change: (patch: Config) => void } = $props();
  const text = (s: string) => t(labels[s]);
  const places = ['t','b','l','r','tl','tr','bl','br'];
  const names = ['위','아래','왼쪽','오른쪽','왼쪽 위','오른쪽 위','왼쪽 아래','오른쪽 아래'];
  const screens = $derived(ui.s?.displays || []);
  const many = $derived(screens.length > 1);
  type Screen = (typeof screens)[number];

  const main = (d: Screen) => d.primary;
  // um-core `SlimeConfig::off_at`과 같은 규칙.
  const picked = $derived(screens.some(d => config.screenIds.includes(d.id)));
  const used = (d: Screen) => config.screens === 'all' || (config.screens === 'pick' && picked ? config.screenIds.includes(d.id) : main(d));
  const off = (id: string): string[] => config.placeOff[id] || [];
  const on = (d: Screen, p: string) => one ? p === config.tapPlace : config.places.includes(p) && !off(d.id).includes(p);
  const one = $derived(config.tapAt === 'spot');
  const live = $derived(screens.filter(used).flatMap(d => places.filter(p => on(d, p) && !d.joined.includes(p as never)).map(p => d.id + p)));
  const last = (d: Screen, p: string) => live.length === 1 && live[0] === d.id + p;

  function toggle(d: Screen, p: string) {
    if (one) return change({ tapPlace: p });
    if (last(d, p)) return;
    const next = { ...config.placeOff };
    if (on(d, p)) {
      if (preview.place === p) preview.place = places.find(q => q !== p && on(d, q)) || 't';
      // 화면이 하나뿐이고 화면마다 정한 것도 없으면 앞으로 연결할 화면에도 함께 쓴다.
      if (!many && !Object.keys(next).length) return change({ places: config.places.filter((q: string) => q !== p) });
      next[d.id] = [...off(d.id), p];
      return change({ placeOff: next });
    }
    preview.place = p;
    next[d.id] = off(d.id).filter(q => q !== p);
    if (config.places.includes(p)) return change({ placeOff: next });
    // 모든 화면에서 꺼 둔 자리를 이 화면에서만 켠다.
    for (const o of screens) if (o.id !== d.id) next[o.id] = [...off(o.id).filter(q => q !== p), p];
    change({ places: [...config.places, p], placeOff: next });
  }
  function setScreens(v: string) {
    change(v === 'pick' ? { screens: v, screenIds: screens.filter(used).map(d => d.id) } : { screens: v });
  }
  function pick(d: Screen) {
    const now = screens.filter(used).map(o => o.id);
    if (now.length === 1 && now[0] === d.id) return;
    // 지금 빠져 있는 모니터를 골라 둔 것은 그대로 둔다.
    const away = config.screenIds.filter((id: string) => !screens.some(o => o.id === id));
    change({ screenIds: [...away, ...(now.includes(d.id) ? now.filter(id => id !== d.id) : [...now, d.id])] });
  }
  const noCorner = () => change({ places: ['t','b','l','r'].filter(p => config.places.includes(p)).length ? config.places.filter((p: string) => p.length === 1) : ['t','b','l','r'], placeOff: Object.fromEntries(Object.entries(config.placeOff as Record<string, string[]>).map(([id, o]) => [id, o.filter(p => p.length === 1)])) });

  const nameOf = (d: Screen) => d.name || t(d.builtin ? 'display.builtin' : 'display.unnamed');
  const identify = () => act('identifyDisplays', { labels: Object.fromEntries(screens.map(d => [d.id, nameOf(d) + (d.primary ? ` - ${t('display.primary')}` : '')])) });
  let width = $state(0);
  const box = $derived.by(() => {
    const r = screens.map(d => d.rect);
    const x = Math.min(...r.map(q => q[0])), y = Math.min(...r.map(q => q[1]));
    const w = Math.max(...r.map(q => q[0] + q[2])) - x, h = Math.max(...r.map(q => q[1] + q[3])) - y;
    const k = Math.min(width / w, 280 / h);
    return { x, y, w: w * k, h: h * k, k };
  });
  const at = (d: Screen) => `left:${(d.rect[0] - box.x) * box.k + 2}px;top:${(d.rect[1] - box.y) * box.k + 2}px;width:${d.rect[2] * box.k - 4}px;height:${d.rect[3] * box.k - 4}px`;
</script>
{#snippet spots(d: Screen, name: string)}
  {#each places as p, i}
    {#if !d.joined.includes(p as never)}
      <button class="spot {p}" class:corner={p.length > 1} disabled={!used(d)} title={many ? text(names[i]) : undefined} aria-label={name + text(names[i])} aria-pressed={on(d, p)} aria-disabled={!one && last(d, p)} onclick={() => toggle(d, p)}>{many ? '' : text(names[i])}</button>
    {/if}
  {/each}
{/snippet}
{#if many}
  <Row label={t('sl.scr.title')} help={t('sl.scr.help')}>
    <Segmented label={t('sl.scr.title')} options={['all','main','pick'].map(value => ({ value, label: t('sl.scr.' + value) }))} value={config.screens} onchange={setScreens} />
  </Row>
  <p class="note">{t(one ? 'sl.spot.note' : config.screens === 'pick' ? 'sl.scr.pickNote' : 'sl.scr.note')}</p>
  <div class="desk" bind:clientWidth={width}>
    <div class="area" style="width:{box.w}px;height:{box.h}px">
      {#each screens as d, i (d.id)}
        <div class="map small" class:unused={!used(d)} style={at(d)} role="group" aria-label={`${i + 1}. ${nameOf(d)}`}>
          {#if config.screens === 'pick'}
            <button class="name" aria-pressed={used(d)} onclick={() => pick(d)}><b>{i + 1}</b><span>{nameOf(d)}</span></button>
          {:else}
            <div class="name"><b>{i + 1}</b><span>{nameOf(d)}</span></div>
          {/if}
          {@render spots(d, `${i + 1}. ${nameOf(d)}, `)}
        </div>
      {/each}
    </div>
  </div>
{:else if screens.length}
  <div class="map" role="group" aria-label={text('상자')} data-label={text('배치')}>{@render spots(screens[0], '')}</div>
{/if}
<div class="tools">
  <button disabled={one} onclick={() => change({ places, placeOff: {} })}>{t('sl.scr.allOn')}</button>
  <button disabled={one} onclick={noCorner} data-label={t('sl.scr.noCorner')}>{t('sl.scr.noCorner')}</button>
  {#if many}<button onclick={identify}>{t('display.identify')}</button>{/if}
</div>
<style>
  .map { position: relative; height: 216px; margin: 12px 0; border-radius: 12px; background: var(--seg); }
  .map .spot { position: absolute; border: 0; background: transparent; padding: 0; color: var(--muted); font-size: 12px; font-weight: 500; }
  .map .spot::before { content: ''; position: absolute; background: var(--off); border-radius: 4px; }
  .map .spot[aria-pressed=true] { color: var(--ink); font-weight: 600; }
  .map .spot[aria-pressed=true]::before { background: var(--ink); }
  .map .t,.map .b { left: 50%; width: 160px; height: 56px; margin-left: -80px; }
  .map .t { top: 0; padding-top: 20px; }.map .b { bottom: 0; padding-bottom: 20px; }
  .map .t::before { inset: 0 0 auto; height: 16px; border-radius: 0 0 8px 8px; }.map .b::before { inset: auto 0 0; height: 16px; border-radius: 8px 8px 0 0; }
  .map .l,.map .r { top: 50%; height: 80px; width: 88px; margin-top: -40px; }
  .map .l { left: 0; }.map .r { right: 0; }
  .map .l::before { inset: 0 auto 0 0; width: 16px; border-radius: 0 8px 8px 0; }.map .r::before { inset: 0 0 0 auto; width: 16px; border-radius: 8px 0 0 8px; }
  .map .corner { width: 104px; height: 48px; }.map .corner::before { width: 32px; height: 24px; }
  .map .tl,.map .bl { left: 0; padding-left: 36px; }.map .tr,.map .br { right: 0; padding-right: 36px; }
  .map .tl,.map .tr { top: 0; }.map .bl,.map .br { bottom: 0; }
  .map .tl::before { left: 0; top: 0; border-radius: 0 0 8px; }.map .tr::before { right: 0; top: 0; border-radius: 0 0 0 8px; }
  .map .bl::before { left: 0; bottom: 0; border-radius: 0 8px 0 0; }.map .br::before { right: 0; bottom: 0; border-radius: 8px 0 0; }
  .spot:disabled { cursor: default; }
  .note { margin: 12px 0 0; color: var(--muted); font-size: 12px; line-height: 20px; }
  .desk { margin: 12px 0; }
  .area { position: relative; margin: 0 auto; }
  .small { position: absolute; margin: 0; border-radius: 8px; overflow: hidden; }
  .small.unused .spot { opacity: .35; }
  .small.unused .name { opacity: .6; }
  .small .spot { padding: 0; }
  .small .spot:hover:not(:disabled)::before { background: var(--muted); }
  .small .t,.small .b { left: 36px; right: 36px; width: auto; height: 24px; margin: 0; }
  .small .l,.small .r { top: 32px; bottom: 32px; width: 24px; height: auto; margin: 0; }
  .small .t::before,.small .b::before { height: 8px; }
  .small .l::before,.small .r::before { width: 8px; }
  .small .corner { width: 32px; height: 28px; }
  .small .corner::before { width: 20px; height: 16px; }
  .name { position: absolute; inset: 28px; display: grid; place-content: center; justify-items: center; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 12px; line-height: 16px; min-height: 0; padding: 0; overflow: hidden; }
  .name b { font-size: 16px; line-height: 20px; font-weight: 600; }
  .name span { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .small button.name { border: 1px solid var(--off); border-radius: 8px; background: transparent; }
  .small button.name[aria-pressed=true] { border-color: var(--ink); background: var(--card); color: var(--ink); }
  .tools { display: flex; gap: 8px; flex-wrap: wrap; padding: 0 0 12px; }
  button:focus-visible { outline: 2px solid var(--ink); outline-offset: -2px; }
</style>
