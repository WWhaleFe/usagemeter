<script lang="ts">
  // 정보 카드(아이콘을 누르거나 가리켰을 때, 선 옆)에 보일 내용. 글자로 볼 때만 항목을 고른다. 모두 전역이다.
  import { ui, t, set } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Row from '../components/Row.svelte';
  const s = $derived(ui.s!);
  const m = $derived(s.main);
  const text = $derived(!s.slime || s.slime.cardView === 'text');
  const views = [['glance', 'slime.glance'], ['simple', 'slime.simple'], ['detail', 'slime.detail'], ['text', 'card.text']];
  const infoRows: [string, string][] = [
    ['slime.fiveHour', 'menuShow5h'], ['slime.weekly', 'menuShowWeekly'], ['info.opus', 'menuShowOpus'], ['info.countdown', 'menuShowCountdown'],
    ['info.reset', 'menuShowReset'], ['info.pace', 'menuShowPace'], ['info.updated', 'menuShowUpdated'],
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
</Section>

