<script lang="ts">
  // 정보 카드(아이콘을 누르거나 가리켰을 때, 선 옆)에 보일 내용. 글자로 볼 때만 항목을 고른다. 모두 전역이다.
  import { ui, t, tn, set } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Toggle from '../components/Toggle.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Row from '../components/Row.svelte';
  import InfoTip from '../components/InfoTip.svelte';
  const s = $derived(ui.s!);
  const m = $derived(s.main);
  const chartOn = $derived(m.menuShowChart ?? false);
  const text = $derived(!s.slime || s.slime.cardView === 'text');
  const views = [['glance', 'slime.glance'], ['simple', 'slime.simple'], ['detail', 'slime.detail'], ['text', 'card.text']];
  const infoRows: [string, string][] = [
    ['info.5h', 'menuShow5h'], ['info.weekly', 'menuShowWeekly'], ['info.opus', 'menuShowOpus'], ['info.reset', 'menuShowReset'],
    ['info.countdown', 'menuShowCountdown'], ['info.pace', 'menuShowPace'], ['info.chart', 'menuShowChart'], ['info.updated', 'menuShowUpdated'],
  ];
  // 기본값(Swift :471-482): 5h·주간·Opus·리셋·카운트다운은 켜짐, 나머지는 꺼짐.
  const infoDefault: Record<string, boolean> = { menuShow5h: true, menuShowWeekly: true, menuShowOpus: true, menuShowReset: true, menuShowCountdown: true };
</script>

<Section title={t(s.slime ? 'hover.view' : 'sec.dropdownInfo')} help={t(s.slime ? 'card.help' : 'help.dropdownInfo')}>
  {#if s.slime}
    <Row label={t('card.how')} note={t(text ? 'card.textNote' : 'hover.viewNote')}><Segmented label={t('card.how')} options={views.map(([value, label]) => ({ value, label: t(label) }))} value={s.slime.cardView} onchange={(cardView) => set('slime', { cardView })} /></Row>
  {/if}
  {#if text}
    {#each infoRows as [key, field] (field)}
      <Toggle label={t(key)} checked={m[field] ?? infoDefault[field] ?? false} onchange={(v) => set('main', { [field]: v })} />
    {/each}
    <div class="row" data-label={t('chart.range')} class:off={!chartOn}>
      <label class="grow" for="chart-hours">{t('chart.range')}<InfoTip text={t('help.chartRange')} /></label>
      <select id="chart-hours" value={m.chartHours ?? 24} disabled={!chartOn} onchange={(e) => set('main', { chartHours: +e.currentTarget.value })}>
        {#each [6, 12, 24] as h (h)}<option value={h}>{tn('chart.hoursFmt', h)}</option>{/each}
      </select>
    </div>
    <Toggle label={t('chartHover.enable')} help={t('help.chartHover')} checked={m.chartHoverEnabled ?? true} disabled={!chartOn} onchange={(v) => set('main', { chartHoverEnabled: v })} />
  {/if}
</Section>

<style>
  .off { opacity:.45; }
</style>
