<script lang="ts">
  // 세부 항목 탭(Swift SettingsView.swift:513-579): AI별 분리 토글, 항목별 색·미니 바·바/메뉴 표시.
  import { ui, settingsProviders, t, set, act, fromHex } from '../../lib/api.svelte';
  import InfoTip from '../../components/InfoTip.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  import ColorPicker from '../../components/ColorPicker.svelte';
  const s = $derived(ui.s!);
  const providers = $derived(settingsProviders(s));
  const m = $derived(s.main);
  const splitIDs = $derived<string[]>(m.subItemSplitIDs ?? []);
  const colors = $derived((m.subItemColors ?? {}) as Record<string, number[]>);
  const barHidden = $derived<string[]>(m.subItemBarHidden ?? []);
  const menuHidden = $derived<string[]>(m.subItemMenuHidden ?? []);
  const chartShown = $derived<string[]>(m.subItemChartShown ?? []);
  const analyticsHidden = $derived<string[]>(m.subItemAnalyticsHidden ?? []);
  const member = (list: string[], v: string, on: boolean) => (on ? (list.includes(v) ? list : [...list, v]) : list.filter((x) => x !== v));
  function setColor(key: string, hex: string) {
    set('main', { subItemColors: { ...colors, [key]: fromHex(hex) } });
  }
  function resetColor(key: string) {
    const { [key]: _drop, ...rest } = colors;
    set('main', { subItemColors: rest });
  }
</script>
<p class="caption">{t('subItems.desc')}</p>
{#if providers.some(p => !p.itemsLive && p.items.length)}<p class="caption warn">{t('subItems.lastKnown')}</p>{/if}
<Section>
  <div class="table-scroll">
    <table class="tbl">
      <thead><tr>
        <th scope="col">{t('set.item')}<InfoTip text={t('help.subItemOpts') + ' ' + t('subItems.viewDesc')} /></th>
        <th scope="col">{t('color.custom')}</th>
        {#each ['bar', 'menu', 'chart', 'analytics'] as key}<th scope="col" data-label={t('subItems.' + key)}>{t('subItems.' + key)}</th>{/each}
      </tr></thead>
      <tbody>
        {#each providers as p (p.id)}
          {@const split = splitIDs.includes(p.id)}
          <tr class="group"><th scope="rowgroup" colspan="6">
            <div class="provider"><span>{p.name}</span>
              <label data-label={t('subItems.split')}><input type="checkbox" checked={split} onchange={(e) => set('main', { subItemSplitIDs: member(splitIDs, p.id, e.currentTarget.checked) })} />{t('subItems.split')}<InfoTip text={t('help.subItemSplit')} /></label>
            </div>
          </th></tr>
          {#if !p.items.length}<tr><td colspan="6" class="caption">{t('subItems.noData')}</td></tr>{/if}
          {#each p.items as it (it.key)}
            {@const locked = it.key.endsWith('/5h')}
            {@const custom = !locked && it.key in colors}
            <tr>
              <th scope="row"><span>{it.name}</span><small class="caption">{Math.round(it.ratio * 100)}% · {t('subItems.used')} {100 - Math.round(it.ratio * 100)}%</small></th>
              <td><div class="colors">
                {#if s.platform === 'mac'}
                  <button class="color-well" disabled={!split || locked} title={locked ? t('subItems.followsAi') : t('color.custom')} aria-label={it.name} onclick={() => act('pickColor', { id: p.id, item: it.key })}><span style:background={it.color}></span></button>
                {:else}
                  <ColorPicker value={it.color} disabled={!split || locked} title={locked ? t('subItems.followsAi') : ''} label={it.name} onpick={(h) => setColor(it.key, h)} />
                {/if}
                {#if custom}<button class="reset" aria-label={t('subItems.resetColor')} title={t('subItems.resetColor')} onclick={() => resetColor(it.key)}>↶</button>{/if}
              </div></td>
              <td><input aria-label={it.name + ' ' + t('subItems.bar')} type="checkbox" checked={!barHidden.includes(it.key)} disabled={!split} onchange={(e) => set('main', { subItemBarHidden: member(barHidden, it.key, !e.currentTarget.checked) })} /></td>
              <td><input aria-label={it.name + ' ' + t('subItems.menu')} type="checkbox" checked={!menuHidden.includes(it.key)} onchange={(e) => set('main', { subItemMenuHidden: member(menuHidden, it.key, !e.currentTarget.checked) })} /></td>
              <td><input aria-label={it.name + ' ' + t('subItems.chart')} type="checkbox" checked={chartShown.includes(it.key)} onchange={(e) => set('main', { subItemChartShown: member(chartShown, it.key, e.currentTarget.checked) })} /></td>
              <td><input aria-label={it.name + ' ' + t('subItems.analytics')} type="checkbox" checked={!analyticsHidden.includes(it.key)} onchange={(e) => set('main', { subItemAnalyticsHidden: member(analyticsHidden, it.key, !e.currentTarget.checked) })} /></td>
            </tr>
          {/each}
        {/each}
      </tbody>
    </table>
  </div>
</Section>
<style>
  .table-scroll { overflow-x:auto; }
  .tbl { width:100%; border-collapse:collapse; font-size:13px; }
  th, td { padding:8px 4px; text-align:center; min-width:48px; font-weight:400; border-bottom:1px solid var(--line); }
  th:first-child { text-align:left; }
  thead th { font-size:12px; color:var(--muted); font-weight:500; }
  .group th { padding-top:16px; font-weight:600; }
  .provider { display:flex; align-items:center; justify-content:space-between; gap:12px; }
  .provider label { display:flex; align-items:center; gap:8px; font-size:12px; font-weight:400; }
  tbody tr:last-child > * { border-bottom:0; }
  small { display:block; }
  .colors { display:flex; align-items:center; gap:4px; }
  .color-well { width:32px; padding:4px; }
  .color-well span { display:block; width:100%; height:16px; border-radius:4px; }
  .reset { padding:4px; }
</style>
