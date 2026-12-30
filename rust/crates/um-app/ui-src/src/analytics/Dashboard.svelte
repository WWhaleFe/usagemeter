<script lang="ts">
  // 한도 보기의 대시보드. 카드를 고르고, 옮기고, 형태와 폭을 바꿀 수 있다.
  import { t, ui } from '../lib/api.svelte';
  import { add, board, CARDS, current, hide, move, patch, SETS, spec, useSet, type Slot } from './board.svelte';
  import Calendar from './Calendar.svelte';
  import Card from './Card.svelte';
  import Compare from './Compare.svelte';
  import DetailTable from './DetailTable.svelte';
  import Donut from './Donut.svelte';
  import Heatmap from './Heatmap.svelte';
  import HourChart from './HourChart.svelte';
  import HourDial from './HourDial.svelte';
  import Icon from './Icon.svelte';
  import ItemBars from './ItemBars.svelte';
  import LineChart from './LineChart.svelte';
  import Now from './Now.svelte';
  import OverTime from './OverTime.svelte';
  import Records from './Records.svelte';
  import Segmented from '../components/Segmented.svelte';
  import SplitLines from './SplitLines.svelte';
  import Strip from './Strip.svelte';
  import Timeline from './Timeline.svelte';
  import Weekday from './Weekday.svelte';
  import type { Data } from './util';

  let { d, scope }: { d: Data; scope: string | null } = $props();
  let editing = $state(false);
  const accent = $derived(scope ? d.providers.find((p) => p.id === scope)?.color ?? ui.s!.chart.accent : d.series.length === 1 ? d.series[0].color : ui.s!.chart.accent);
  const rest = $derived(CARDS.filter((c) => !board.slots.some((s) => s.id === c.id)));
  const sets = SETS.map((s) => ({ value: s.id, label: t('an.set.' + s.id) }));
  // AI 하나를 볼 때는 비중 대신 항목별 소비다.
  const title = (id: string) => t(id === 'share' && d.itemMode ? 'analytics.itemUse' : spec(id as Slot['id']).title);
  const desc = (id: string) => t(id === 'share' && d.itemMode ? 'analytics.itemUseDesc' : id === 'byHour' && d.itemMode ? 'analytics.byHourItemDesc' : spec(id as Slot['id']).desc);
  // 항목마다 한도가 달라 더할 수 없으므로 비중 그림은 막대로만 보인다.
  const forms = (id: Slot['id']) => (id === 'share' && d.itemMode ? [] : spec(id).forms);
</script>

{#snippet body(s: Slot)}
  {#if s.id === 'now'}<Now groups={d.detail} form={s.form} now={d.now} />
  {:else if s.id === 'timeline'}<Timeline groups={d.detail} now={d.now} />
  {:else if s.id === 'share'}
    {#if d.itemMode}<ItemBars series={d.series} />
    {:else if s.form === 'bars'}<ItemBars series={d.series} times />
    {:else if s.form === 'strip'}<Strip series={d.series} />
    {:else}<div class="pair"><Donut series={d.series} /><Strip series={d.series} bare /></div>{/if}
  {:else if s.id === 'byHour'}{#if s.form === 'dial'}<HourDial series={d.series} />{:else}<HourChart series={d.series} />{/if}
  {:else if s.id === 'remaining'}{#if s.form === 'split'}<SplitLines series={d.series} since={d.since} now={d.now} />{:else}<LineChart series={d.series} since={d.since} now={d.now} />{/if}
  {:else if s.id === 'overTime'}<OverTime series={d.series} since={d.since} now={d.now} step={d.bucketSeconds} form={s.form} />
  {:else if s.id === 'compare'}<Compare series={d.series} itemMode={d.itemMode} />
  {:else if s.id === 'calendar'}<Calendar daily={d.daily} now={d.now} form={s.form} base={accent} />
  {:else if s.id === 'weekday'}<Weekday daily={d.daily} form={s.form} base={accent} />
  {:else if s.id === 'heatmap'}<Heatmap heat={d.heat} base={accent} />
  {:else if s.id === 'records'}<Records daily={d.daily} />{/if}
{/snippet}

<div class="tools">
  <div class="sets"><Segmented label={t('an.sets')} options={sets} value={current()} onchange={useSet} /></div>
  <button aria-pressed={editing} class:primary={editing} onclick={() => (editing = !editing)}>{t(editing ? 'an.editDone' : 'an.edit')}</button>
</div>

{#if editing}
  <div class="tray">
    <span class="hint">{t(rest.length ? 'an.addHint' : 'an.allShown')}</span>
    {#each rest as c (c.id)}<button onclick={() => add(c.id)}><Icon name={c.icon} size={16} />{title(c.id)}</button>{/each}
  </div>
{/if}

<div class="board" class:editing>
  {#each board.slots as s, i (s.id)}
    <div class="slot" class:wide={s.wide}>
      {#if editing}
        <div class="bar" role="group" aria-label={title(s.id)}>
          <button disabled={i === 0} aria-label={t('an.prev')} title={t('an.prev')} onclick={() => move(s.id, -1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="m10 3-5 5 5 5" /></svg></button>
          <button disabled={i === board.slots.length - 1} aria-label={t('an.next')} title={t('an.next')} onclick={() => move(s.id, 1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="m6 3 5 5-5 5" /></svg></button>
          <button onclick={() => patch(s.id, { wide: !s.wide })}>{t(s.wide ? 'an.half' : 'an.full')}</button>
          <button disabled={board.slots.length === 1} onclick={() => hide(s.id)}>{t('an.hide')}</button>
        </div>
      {/if}
      {#if s.id === 'detail'}
        <DetailTable groups={d.detail} />
      {:else}
        <Card title={title(s.id)} desc={desc(s.id)} icon={spec(s.id).icon} height={spec(s.id).height}
          forms={forms(s.id).map((f) => ({ value: f, label: t('an.form.' + f) }))} form={s.form} onform={(form) => patch(s.id, { form })}>
          {@render body(s)}
        </Card>
      {/if}
    </div>
  {/each}
</div>

<style>
  .tools { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .sets { display: flex; }
  .tray { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 12px 20px; background: var(--card-bg); border: var(--card-border); border-radius: var(--card-r); }
  .tray button { display: inline-flex; align-items: center; gap: 8px; }
  .hint { font-size: 13px; line-height: 20px; color: var(--muted); margin-right: 4px; }
  .board { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; }
  .slot { display: flex; flex-direction: column; gap: 8px; }
  .slot > :global(.card) { flex: 1 0 auto; }
  .slot.wide { grid-column: 1 / -1; }
  .pair { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 16px; }
  .pair > :global(.box) { height: 100%; }
  .bar { display: flex; gap: 4px; }
  .bar button { min-height: 28px; font-size: 13px; }
  .bar svg { display: block; width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .bar button:disabled { opacity: .4; }
  @media (max-width: 720px) { .slot { grid-column: 1 / -1; } }
</style>
