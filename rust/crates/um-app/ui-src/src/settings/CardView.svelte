<script lang="ts">
  // 정보 카드(아이콘을 누르거나 가리켰을 때, 선 옆)에 보일 내용. 글자로 볼 때만 항목을 고른다. 모두 전역이다.
  import { ui, t, tn, set } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Toggle from '../components/Toggle.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Row from '../components/Row.svelte';
  import Select from '../components/Select.svelte';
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
  <fieldset class="checks" disabled={!text} title={text ? undefined : t('rel.off')}>
    {#each infoRows as [key, field] (field)}
      <label data-label={t(key)}><input type="checkbox" checked={m[field] ?? infoDefault[field] ?? false} onchange={(e) => set('main', { [field]: e.currentTarget.checked })} />{t(key)}</label>
    {/each}
  </fieldset>
  <Row label={t('chart.range')} help={t('help.chartRange')} disabled={!text || !chartOn}>
    <Select label={t('chart.range')} value={m.chartHours ?? 24} disabled={!text || !chartOn} options={[6, 12, 24].map(value => ({ value, label: tn('chart.hoursFmt', value) }))} onchange={(chartHours) => set('main', { chartHours })} />
  </Row>
  <Toggle label={t('chartHover.enable')} help={t('help.chartHover')} checked={m.chartHoverEnabled ?? true} disabled={!text || !chartOn} onchange={(v) => set('main', { chartHoverEnabled: v })} />
</Section>

