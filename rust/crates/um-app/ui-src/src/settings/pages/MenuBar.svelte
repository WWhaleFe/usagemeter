<script lang="ts">
  // 메뉴바 아이콘·호버·클릭 동작과 드롭다운 정보. 모두 전역(main).
  import { ui, settingsProviders, t, tf, tn, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  import Segmented from '../../components/Segmented.svelte';
  import Row from '../../components/Row.svelte';
  import InfoTip from '../../components/InfoTip.svelte';
  const s = $derived(ui.s!);
  const m = $derived(s.main);
  const providers = $derived(settingsProviders(s));
  const percentIDs = $derived<string[]>(m.menuBarPercentIDs ?? []);
  const does = ['menu', 'card', 'box'];
  const chartOn = $derived(m.menuShowChart ?? false);
  function member<T>(list: T[], v: T, on: boolean): T[] {
    return on ? (list.includes(v) ? list : [...list, v]) : list.filter((x) => x !== v);
  }
  const infoRows: [string, string][] = [
    ['info.5h', 'menuShow5h'], ['info.weekly', 'menuShowWeekly'], ['info.opus', 'menuShowOpus'], ['info.reset', 'menuShowReset'],
    ['info.countdown', 'menuShowCountdown'], ['info.pace', 'menuShowPace'], ['info.chart', 'menuShowChart'], ['info.updated', 'menuShowUpdated'],
  ];
  // 기본값(Swift :471-482): 5h·주간·Opus·리셋·카운트다운은 켜짐, 나머지는 꺼짐.
  const infoDefault: Record<string, boolean> = { menuShow5h: true, menuShowWeekly: true, menuShowOpus: true, menuShowReset: true, menuShowCountdown: true };
</script>

<Section title={t('sec.menuIcon')} help={t('help.menuIcon')}>
  <div class="row" data-label={t('disp.iconBaseAI')}>
    <label class="grow" for="icon-ai">{t('disp.iconBaseAI')}</label>
    <select id="icon-ai" value={m.menuBarIconID ?? s.providers[0]?.id} onchange={(e) => set('main', { menuBarIconID: e.currentTarget.value })}>
      {#each providers as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
    </select>
  </div>
  <span class="caption">{t('disp.iconDesc')}</span>
  {#if s.slime}
  <Toggle label={t('menuHover.enable')} help={t('help.menuHover')} note={t('tray.infoNote')} checked={s.slime.trayHover} onchange={(trayHover) => set('slime', { trayHover })} />
  {:else}
  <Toggle label={t('menuHover.enable')} help={t('help.menuHover')} checked={m.menuBarHoverInfoEnabled ?? true} onchange={(v) => set('main', { menuBarHoverInfoEnabled: v })} />
  <span class="caption">{t('menuHover.enableDesc')}</span>
  {/if}
</Section>

{#if s.slime}
<Section title={t('tray.clickMode')}>
  <Row label={t('tray.left')}><Segmented label={t('tray.left')} value={s.slime.trayLeft} options={does.map(value => ({ value, label: t('tray.do.' + value) }))} onchange={(trayLeft) => set('slime', { trayLeft })} /></Row>
  <Row label={t('tray.right')} note={t('tray.doNote')}><Segmented label={t('tray.right')} value={s.slime.trayRight} options={does.map(value => ({ value, label: t('tray.do.' + value) }))} onchange={(trayRight) => set('slime', { trayRight })} /></Row>
  <Row label={t('tray.swap')} note={t('tray.swapNote')}><button class="btn" disabled={s.slime.trayLeft === s.slime.trayRight} onclick={() => set('slime', { trayLeft: s.slime!.trayRight, trayRight: s.slime!.trayLeft })}>{t('tray.swapDo')}</button></Row>
  <Toggle label={t('tray.info')} checked={s.slime.trayInfo} onchange={(trayInfo) => set('slime', { trayInfo })} />
</Section>
{:else}
<Section title={t('tray.clickMode')} help={t('help.clickMode')}>
  <select aria-label={t('tray.clickMode')} value={m.trayClickMode ?? 'split'} onchange={(e) => set('main', { trayClickMode: e.currentTarget.value })}>
    {#each ['split', 'swapped', 'together'] as mode (mode)}<option value={mode}>{t('tray.' + mode)}</option>{/each}
  </select>
</Section>
{/if}

{#if s.platform === 'mac'}
<Section title={t('sec.menuPercent')} help={t('help.menuPercent')}>
  {#each providers as p (p.id)}
    <Toggle label={tf('disp.showPercent', p.name)} checked={percentIDs.includes(p.id)} onchange={(v) => set('main', { menuBarPercentIDs: member(percentIDs, p.id, v) })} />
  {/each}
  <span class="caption">{t('disp.percentDesc')}</span>
</Section>
{/if}

<Section title={t(s.slime ? 'tray.infoTitle' : 'sec.dropdownInfo')} help={t('help.dropdownInfo')}>
  <div class="grid">
    {#each infoRows as [key, field] (field)}
      <Toggle label={t(key)} checked={m[field] ?? infoDefault[field] ?? false} onchange={(v) => set('main', { [field]: v })} />
    {/each}
  </div>
  <div class="row" data-label={t('chart.range')} class:off={!chartOn}>
    <label class="grow" for="chart-hours">{t('chart.range')}<InfoTip text={t('help.chartRange')} /></label>
    <select id="chart-hours" value={m.chartHours ?? 24} disabled={!chartOn} onchange={(e) => set('main', { chartHours: +e.currentTarget.value })}>
      {#each [6, 12, 24] as h (h)}<option value={h}>{tn('chart.hoursFmt', h)}</option>{/each}
    </select>
  </div>
  <Toggle label={t('chartHover.enable')} help={t('help.chartHover')} checked={m.chartHoverEnabled ?? true} disabled={!chartOn} onchange={(v) => set('main', { chartHoverEnabled: v })} />
</Section>


<style>
  .grid { display:flex; flex-direction:column; gap:0; }
  .off { opacity:.45; }
</style>
