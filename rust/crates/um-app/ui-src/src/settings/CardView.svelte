<script lang="ts">
  // 정보 카드에 보일 내용. 아이콘의 카드와 선 옆 카드(line)를 따로 정한다. 글자로 볼 때만 항목을 고른다. 모두 전역이다.
  import { ui, t, set } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Row from '../components/Row.svelte';
  let { line = false }: { line?: boolean } = $props();
  const s = $derived(ui.s!);
  const m = $derived(s.main);
  const key = $derived(line ? 'lineView' as const : 'cardView' as const);
  const text = $derived(!s.slime || s.slime[key] === 'text');
  const views = [['glance', 'slime.glance'], ['simple', 'slime.simple'], ['detail', 'slime.detail'], ['text', 'card.text']];
  // 문구, 아이콘 카드의 값(main), 선 옆 카드의 이름(slime.lineInfo)
  const infoRows: [string, string, string][] = [
    ['slime.fiveHour', 'menuShow5h', 'fiveHour'], ['slime.weekly', 'menuShowWeekly', 'weekly'], ['info.opus', 'menuShowOpus', 'models'], ['info.countdown', 'menuShowCountdown', 'countdown'],
    ['info.reset', 'menuShowReset', 'reset'], ['info.pace', 'menuShowPace', 'pace'], ['info.updated', 'menuShowUpdated', 'updated'],
  ];
  // 기본값(Swift :471-482): 5h·주간·Opus·리셋·카운트다운은 켜짐, 나머지는 꺼짐.
  const infoDefault: Record<string, boolean> = { menuShow5h: true, menuShowWeekly: true, menuShowOpus: true, menuShowReset: true, menuShowCountdown: true };
  const shown = (field: string, name: string) => line ? s.slime!.lineInfo.includes(name) : m[field] ?? infoDefault[field] ?? false;
  const show = (field: string, name: string, on: boolean) => line
    ? set('slime', { lineInfo: on ? [...s.slime!.lineInfo, name] : s.slime!.lineInfo.filter(x => x !== name) })
    : set('main', { [field]: on });
</script>

<Section title={t(s.slime ? 'hover.view' : 'sec.dropdownInfo')} help={t(s.slime ? line ? 'card.lineHelp' : 'card.help' : 'help.dropdownInfo')}>
  {#if s.slime}
    <Row label={t('card.how')} note={t(text ? 'card.textNote' : 'hover.viewNote')}><Segmented label={t('card.how')} options={views.map(([value, label]) => ({ value, label: t(label) }))} value={s.slime[key]} onchange={(v) => set('slime', { [key]: v })} /></Row>
  {/if}
  <fieldset class="checks" disabled={!text} title={text ? undefined : t('rel.off')}>
    {#each infoRows as [label, field, name] (field)}
      <label data-label={t(label)}><input type="checkbox" checked={shown(field, name)} onchange={(e) => show(field, name, e.currentTarget.checked)} />{t(label)}</label>
    {/each}
  </fieldset>
</Section>

