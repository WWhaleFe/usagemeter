<script lang="ts">
  // 분석 창(Swift AnalyticsView.swift 이식). 계산은 Rust(`ui_analytics`)가 하고 여기서는 받은 숫자만 그린다.
  // 필터 상태(기간·AI·항목)는 여기서 들고, 바뀔 때마다 다시 받는다(Swift buildModel + onChange(of: scope), 159행).
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { t, tf, tn, act } from '../lib/api.svelte';
  import palette from '../lib/palette.json';
  import Card from './Card.svelte';
  import DetailTable from './DetailTable.svelte';
  import Donut from './Donut.svelte';
  import HourChart from './HourChart.svelte';
  import Heatmap from './Heatmap.svelte';
  import Icon from './Icon.svelte';
  import ItemBars from './ItemBars.svelte';
  import LineChart from './LineChart.svelte';
  import OverTime from './OverTime.svelte';
  import { RANGES, fmtYMD, type Data, type Range } from './util';
  import Tokens from '../tokens/Tokens.svelte';
  import Consent from '../tokens/Consent.svelte';
  import Segmented from '../components/Segmented.svelte';
  import LocalLogsSection from '../settings/LocalLogsSection.svelte';
  import ExportResult from '../components/ExportResult.svelte';
  import { ex, startExport, exportNow } from '../lib/export.svelte';

  startExport();

  let range = $state<Range>('day1');
  // 보기: 한도(잔여율 이력) / 토큰(로컬 기록). 로컬 기록을 아직 묻지 않았으면 동의 안내를 띄운다.
  let view = $state<'limits' | 'tokens'>('limits');
  let asked = $state(true);
  onMount(() => {
    invoke<{ asked: boolean }>('ui_locallogs').then((v) => (asked = v.asked)).catch((e) => console.error('ui_locallogs', e));
  });
  /** 자세히 볼 AI(null = 전체 AI 비교). */
  let scope = $state<string | null>(null);
  /** 고른 AI에서 보이게 할 세부 항목(비어 있으면 전체). */
  let items = $state<string[]>([]);
  let data = $state<Data | null>(null);
  /** 데이터 없는 AI 칩을 눌렀을 때 잠깐 뜨는 안내(2.2초). */
  let flash = $state<string | null>(null);
  let flashTimer: ReturnType<typeof setTimeout> | undefined;

  let seq = 0;
  async function fetchData() {
    const my = ++seq;
    try {
      const d = (await invoke('ui_analytics', { range, scope, items: $state.snapshot(items) })) as Data;
      if (my === seq) data = d;
    } catch (e) {
      console.error('ui_analytics', e);
    }
  }
  // 기간·AI·항목이 바뀌면 다시 받는다.
  $effect(() => { fetchData(); });
  // 앱 상태가 바뀔 때와 60초마다도 다시 받는다.
  onMount(() => {
    const un = listen('ui-state', () => fetchData());
    const timer = setInterval(fetchData, 60_000);
    return () => { un.then((f) => f()); clearInterval(timer); clearTimeout(flashTimer); };
  });

  function pickScope(id: string | null) {
    scope = id;
    items = [];
  }
  /** AI 칩: 다시 누르면 전체로, 데이터 없는 AI는 안내만(Swift 176행). */
  function chipAI(id: string, name: string) {
    if (!data?.hasData.includes(id)) {
      flash = tf('analytics.noDataFlash', name);
      clearTimeout(flashTimer);
      flashTimer = setTimeout(() => (flash = null), 2200);
      return;
    }
    pickScope(scope === id ? null : id);
  }
  /** 항목 칩: 전체 상태에서 누르면 그 항목만, 그다음부터는 켜고 끄기, 전부 켜면 전체(Swift 197-203행). */
  function chipItem(key: string) {
    let sel = [...items];
    if (sel.length === 0) sel = [key];
    else if (sel.includes(key)) sel = sel.filter((k) => k !== key);
    else sel.push(key);
    items = sel.length === (data?.scopedItems.length ?? 0) ? [] : sel;
  }

  const d = $derived(data);
  const empty = $derived(d != null && d.hasData.length === 0);
  // AI를 하나로 좁히지 않았으면 토큰 보기의 히트맵과 같은 파랑을 쓴다.
  const blue = palette.sequential[palette.sequential.length - 3];
  const heatBase = $derived.by(() => {
    if (!d) return blue;
    if (scope) return d.providers.find((p) => p.id === scope)?.color ?? blue;
    return d.series.length === 1 ? d.series[0].color : blue;
  });
</script>

{#snippet chip(title: string, color: string, on: boolean, enabled: boolean, click: () => void)}
  <button class="chip" class:on aria-pressed={on} class:off={!enabled} style:--c={color} onclick={click}>
    <i class="dot"></i><span>{title}</span>
  </button>
{/snippet}

{#snippet kpi(icon: string, title: string, value: string, sub: string)}
  <div class="tile">
    <div class="tt"><Icon name={icon} size={16} />{title}</div>
    <div class="val">{value}</div>
    <div class="note">{sub}</div>
  </div>
{/snippet}

<div class="st an">
<div class="page">
  <div class="inner">
    <header>
      <div class="top">
        <h1>{t('analytics.title')}</h1>
        <!-- 기준 전환(% / 토큰)은 제목 바로 옆: 이 창에서 가장 먼저 고르는 것. -->
        <div class="view-seg">
          <Segmented label={t('analytics.title')} options={[{ value: 'limits', label: t('view.limits') }, { value: 'tokens', label: t('view.tokens') }]} value={view} onchange={(v) => (view = v)} />
        </div>
        <span class="spacer"></span>
        {#if d?.earliest != null}
          <span class="since"><Icon name="cal" size={16} />{tf('analytics.since', fmtYMD(new Date(d.earliest * 1000)))}</span>
        {/if}
        <button class="gear" disabled={ex.busy} onclick={exportNow}><Icon name="export" size={16} />{t('export.button')}</button>
        <button class="gear" onclick={() => act('openSettings', {})}><Icon name="gear" size={16} />{t('menu.settings')}</button>
      </div>
      <ExportResult />
      <div class="filters">
        <Segmented label={t('analytics.range')} options={RANGES.map((r) => ({ value: r.id, label: t(r.key) }))} value={range} onchange={(v) => (range = v)} />
      </div>
    </header>

    <!-- 처음 열 때 로컬 사용 기록을 쓸지 묻는다(결정 D4) -->
    {#if !asked}<Consent onanswer={() => (asked = true)} />{/if}
    {#if view === 'tokens'}
      <Tokens {range} />
      <LocalLogsSection />
    {:else if d}
      <div class="chips">
        {@render chip(t('analytics.allAI'), 'var(--ink)', scope === null, true, () => pickScope(null))}
        {#each d.providers as p (p.id)}
          {@render chip(p.name, p.color, scope === p.id, d.hasData.includes(p.id), () => chipAI(p.id, p.name))}
        {/each}
        {#if flash}<span class="flash">{flash}</span>{/if}
      </div>
      {#if scope && d.scopedItems.length > 0}
        <div class="chips">
          <span class="lbl">{t('analytics.items')}</span>
          {@render chip(t('analytics.allAI'), 'var(--fg2)', items.length === 0, true, () => (items = []))}
          {#each d.scopedItems as it (it.id)}
            {@render chip(it.name, it.color, items.length === 0 || items.includes(it.id), true, () => chipItem(it.id))}
          {/each}
        </div>
      {/if}

      {#if empty}
        <div class="empty">
          <Icon name="doc" size={38} />
          <p>{t('analytics.noData')}</p>
        </div>
      {:else}
        <div class="kpis">
          {@render kpi('bars', t('analytics.total'), tf('analytics.timesFmt', d.kpi.total), t('analytics.unitDesc'))}
          {@render kpi('cal', t('analytics.dailyAvg'), tf('analytics.timesFmt', d.kpi.dailyAvg), t('analytics.unitDesc'))}
          {@render kpi('clock.fill', t('analytics.busiest'), d.kpi.busiest == null ? '-' : tn('analytics.hourFmt', d.kpi.busiest), ' ')}
          {@render kpi('octagon', t('analytics.hits'), tn('analytics.countFmt', d.kpi.hits), t('analytics.hitsDesc'))}
        </div>

        <div class="cols a">
          {#if d.itemMode}
            <Card title={t('analytics.itemUse')} desc={t('analytics.itemUseDesc')} icon="chart.bar.xaxis">
              <ItemBars series={d.series} />
            </Card>
          {:else}
            <Card title={t('analytics.share')} desc={t('analytics.shareDesc')} icon="pie">
              <Donut series={d.series} />
            </Card>
          {/if}
          <Card title={t('analytics.byHour')} desc={t(d.itemMode ? 'analytics.byHourItemDesc' : 'analytics.byHourDesc')} icon="clock">
            <HourChart series={d.series} />
          </Card>
        </div>
        <Card title={t('analytics.remaining')} desc={t('analytics.remainingDesc')} icon="line" height={260}>
          <LineChart series={d.series} since={d.since} now={d.now} />
        </Card>
        <div class="cols b">
          <Card title={t('analytics.overTime')} desc={t('analytics.overTimeDesc')} icon="bars2">
            <OverTime series={d.series} since={d.since} now={d.now} step={d.bucketSeconds} />
          </Card>
          <Card title={t('analytics.heatmap')} desc={t('analytics.heatmapDesc')} icon="grid">
            <Heatmap heat={d.heat} base={heatBase} />
          </Card>
        </div>
        <DetailTable groups={d.detail} />
      {/if}
    {/if}

    <footer class="about">
      <h3><Icon name="info" size={16} />{t('analytics.aboutTitle')}</h3>
      <p>{t('analytics.about')}</p>
      <hr />
      <h3 class="warn"><Icon name="warn" size={16} />{t('analytics.cautionTitle')}</h3>
      <ul>
        {#each [1, 2, 3, 4, 5, 6] as n (n)}<li><span>•</span>{t('analytics.c' + n)}</li>{/each}
      </ul>
    </footer>
  </div>
</div>
</div>

<style>
  /* 색·글꼴·컨트롤은 설정 창과 같은 규칙(app.css의 .st)을 쓰고, 여기서는 배치만 정한다. */
  .an { --grid: var(--line); --card-bg: var(--card); --card-border: 1px solid var(--line); --card-r: 12px; }
  .inner { min-width: 560px; display: flex; flex-direction: column; gap: 16px; }

  header { display: flex; flex-direction: column; gap: 16px; }
  .top { display: flex; align-items: center; gap: 12px; }
  h1 { white-space: nowrap; }
  .spacer { flex: 1; }
  .since { display: inline-flex; align-items: center; gap: 4px; font-size: 12px; color: var(--muted); white-space: nowrap; }
  .gear { display: inline-flex; align-items: center; gap: 8px; white-space: nowrap; }
  .filters { display: flex; }

  .chips { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .lbl, .flash { font-size: 12px; color: var(--muted); }

  .kpis { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; }
  .tile { background: var(--card-bg); border: var(--card-border); border-radius: var(--card-r); padding: 16px 20px; min-width: 0; }
  .tt { display: flex; align-items: center; gap: 8px; font-size: 13px; line-height: 20px; color: var(--muted); }
  .val { font-size: 24px; line-height: 32px; font-weight: 700; margin: 4px 0; white-space: nowrap; }
  .note { font-size: 12px; line-height: 16px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .cols { display: grid; gap: 16px; }
  .cols.a { grid-template-columns: 320px minmax(0, 1fr); }
  .cols.b { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); }
  @media (max-width: 860px) {
    .cols.a, .cols.b { grid-template-columns: minmax(0, 1fr); }
  }

  .empty { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; min-height: 220px; color: var(--muted); background: var(--card-bg); border: var(--card-border); border-radius: var(--card-r); }
  .empty p { margin: 0; text-align: center; white-space: pre-line; }

  .about { padding: 16px 20px; background: var(--card-bg); border: var(--card-border); border-radius: var(--card-r); color: var(--text2); font-size: 12px; line-height: 20px; }
  .about h3 { display: flex; align-items: center; gap: 8px; margin: 0 0 8px; font-size: 13px; line-height: 20px; font-weight: 600; color: var(--ink); }
  .about p { margin: 0; }
  .about hr { margin: 12px 0; }
  .about ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; }
  .about li { display: flex; gap: 8px; }
</style>
