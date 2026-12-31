<script lang="ts">
  // 세부 항목 탭(Swift SettingsView.swift:513-579): AI별 분리 토글, 항목별 색·미니 바·바/메뉴 표시.
  import { ui, settingsProviders, t, set, act, fromHex } from '../../lib/api.svelte';
  import InfoTip from '../../components/InfoTip.svelte';
  import Section from '../../components/Section.svelte';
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
  // 화면의 값도 바로 바꿔, 저장이 돌아오기 전에 다른 색을 골라도 앞의 색이 남는다.
  function save(next: Record<string, number[]>) {
    m.subItemColors = next;
    set('main', { subItemColors: $state.snapshot(next) });
  }
  function setColor(key: string, hex: string) {
    save({ ...colors, [key]: [...fromHex(hex).slice(0, 3), colors[key]?.[3] ?? 1] });
  }
  const share = (r: number) => `${Math.round(r * 100)}% · ${t('subItems.used')} ${100 - Math.round(r * 100)}%`;
  function resetColor(key: string) {
    const { [key]: _drop, ...rest } = colors;
    save(rest);
  }
</script>

<Section>
  <table class="tbl">
    <colgroup><col />{#each { length: 5 }}<col class="opt" />{/each}</colgroup>
    <thead><tr>
      <th scope="col">{t('set.item')}<InfoTip text={t('help.subItemOpts') + ' ' + t('subItems.viewDesc')} /></th>
      {#each ['color', 'bar', 'menu', 'chart', 'analytics'] as key}<th scope="col" data-label={t('subItems.' + key)}>{t('subItems.' + key)}</th>{/each}
    </tr></thead>
    {#each providers as p (p.id)}
      {@const split = splitIDs.includes(p.id)}
      <tbody>
        <tr class="group">
          <th scope="rowgroup">{p.name}</th>
          <!-- 체크 칸은 색 열에, 설명은 그 오른쪽에 맞춘다. 켜야 아래 색과 선 칸이 쓰인다. -->
          <td><input id="split-{p.id}" type="checkbox" checked={split} onchange={(e) => set('main', { subItemSplitIDs: member(splitIDs, p.id, e.currentTarget.checked) })} /></td>
          <td colspan="4" class="split"><label for="split-{p.id}" data-label={t('subItems.split')}>{t('subItems.split')}</label><InfoTip text={t('subItems.desc')} /></td>
        </tr>
        {#if !p.items.length}<tr><td colspan="6" class="none">{t('subItems.noData')}</td></tr>{/if}
        {#each p.items as it (it.key)}
          {@const locked = it.key.endsWith('/5h')}
          <tr>
            <th scope="row"><span class="item">{it.name}<small title={share(it.ratio)}>{share(it.ratio)}</small>
              {#if !locked && it.key in colors}<button class="reset" title={t('subItems.resetColor')} onclick={() => resetColor(it.key)}>{t('subItems.reset')}</button>{/if}</span></th>
            <td><ColorPicker value={it.color} alpha={colors[it.key]?.[3]} disabled={!split || locked} title={locked ? t('subItems.followsAi') : split ? '' : t('subItems.colorOff')} label={it.name + ' ' + t('subItems.color')} onpick={(h) => setColor(it.key, h)} onnative={() => act('pickColor', { id: p.id, item: it.key })} /></td>
            <td><input aria-label={it.name + ' ' + t('subItems.bar')} type="checkbox" checked={!barHidden.includes(it.key)} disabled={!split} title={split ? undefined : t('subItems.colorOff')} onchange={(e) => set('main', { subItemBarHidden: member(barHidden, it.key, !e.currentTarget.checked) })} /></td>
            <td><input aria-label={it.name + ' ' + t('subItems.menu')} type="checkbox" checked={!menuHidden.includes(it.key)} onchange={(e) => set('main', { subItemMenuHidden: member(menuHidden, it.key, !e.currentTarget.checked) })} /></td>
            <td><input aria-label={it.name + ' ' + t('subItems.chart')} type="checkbox" checked={chartShown.includes(it.key)} onchange={(e) => set('main', { subItemChartShown: member(chartShown, it.key, e.currentTarget.checked) })} /></td>
            <td><input aria-label={it.name + ' ' + t('subItems.analytics')} type="checkbox" checked={!analyticsHidden.includes(it.key)} onchange={(e) => set('main', { subItemAnalyticsHidden: member(analyticsHidden, it.key, !e.currentTarget.checked) })} /></td>
          </tr>
        {/each}
      </tbody>
    {/each}
  </table>
</Section>

<style>
  .tbl { width:100%; table-layout:fixed; border-collapse:collapse; font-size:13px; }
  .opt { width:72px; }
  @media (max-width: 900px) { .opt { width:64px; } }
  th, td { height:36px; padding:0; text-align:center; vertical-align:middle; font-weight:400; }
  th:first-child { text-align:left; }
  thead th { height:40px; font-size:12px; color:var(--muted); font-weight:500; }
  tbody { border-top:1px solid var(--line); }
  .group > * { height:40px; }
  .group th { font-weight:600; }
  .split { text-align:left; font-size:12px; color:var(--text2); }
  .none { text-align:left; font-size:12px; color:var(--muted); }
  .item { overflow:hidden; display:flex; align-items:center; gap:8px; white-space:nowrap; }
  small { flex:0 1 auto; min-width:0; overflow:hidden; text-overflow:ellipsis; font-size:12px; color:var(--muted); }
  input { vertical-align:middle; }
  .reset.reset.reset.reset { flex:none; min-height:24px; padding:0 8px; font-size:12px; font-weight:400; }
</style>
