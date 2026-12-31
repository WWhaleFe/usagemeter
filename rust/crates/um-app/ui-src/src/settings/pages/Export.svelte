<script lang="ts">
  // 내보내기 탭: 지금 내보내기(분석 창 버튼과 같은 기능)와 자동 저장 설정. 설정은 Rust `export.json`.
  // 두 묶음이 같은 라벨 열(--label)과 같은 컨트롤 폭을 써서 줄이 맞는다.
  import { t, tf, tn } from '../../lib/api.svelte';
  import { ex, startExport, setExport, pickAutoFolder, exportNow, fmtWhen, lastOf, reveal } from '../../lib/export.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  import ExportResult from '../../components/ExportResult.svelte';
  import Icon from '../../analytics/Icon.svelte';
  import NumField from '../../components/NumField.svelte';
  import Row from '../../components/Row.svelte';
  let { auto = false }: { auto?: boolean } = $props();
  startExport();
  const c = $derived(ex.s?.settings);
  const ranges = ['day1', 'day3', 'week', 'month', 'all'];
  const rangeLabel = (r: string) => t(r === 'all' ? 'export.rangeAll' : 'range.' + r);
  const formats = [['both', 'export.fmtBoth'], ['csv', 'export.fmtCsv'], ['json', 'export.fmtJson']];
  const files = [
    ['summary.csv', 'export.fSummary', 'csv'], ['remaining.csv', 'export.fRemaining', 'csv'],
    ['usage_events.csv', 'export.fEvents', 'csv'], ['daily.csv', 'export.fDaily', 'csv'],
    ['hourly.csv', 'export.fHourly', 'csv'], ['analytics.json', 'export.fJson', 'json'],
  ];
  // 고른 형식에 들어가는 파일만 보여 준다.
  const shown = $derived(files.filter(([, , kind]) => c?.format === 'both' || c?.format === kind));
  // "폴더 열기"는 마지막으로 저장에 성공한 폴더를 연다.
  const okPath = (auto: boolean) => { const r = lastOf(auto); return r?.ok ? r.path : null; };
  const nowPath = $derived(okPath(false));
  const autoPath = $derived(okPath(true));
  const val = (e: Event) => (e.currentTarget as HTMLSelectElement).value;
</script>
{#if c && !auto}
  <Section>
    <p class="caption">{t('export.nowDesc')}</p>
    <Row label={t('export.range')}>
      <select aria-label={t('export.range')} value={c.range} onchange={(e) => setExport({ range: val(e) as typeof c.range })}>
        {#each ranges as r (r)}<option value={r}>{rangeLabel(r)}</option>{/each}
      </select>
      <button class="primary" disabled={ex.busy} onclick={exportNow}><Icon name="export" />{t('export.button')}</button>
    </Row>
    <Row label={t('export.format')}>
      <select aria-label={t('export.format')} value={c.format} onchange={(e) => setExport({ format: val(e) as typeof c.format })}>
        {#each formats as [v, k] (v)}<option value={v}>{t(k)}</option>{/each}
      </select>
      <button disabled={!nowPath} onclick={() => nowPath && reveal(nowPath)}><Icon name="folder" />{t('export.open')}</button>
    </Row>
    <Row label={t('export.filesLabel')}>
      <ul class="files">{#each shown as [name, key] (name)}<li><code>{name}</code><small>{t(key)}</small></li>{/each}</ul>
    </Row>
    <ExportResult button={false} />
  </Section>
{:else if c}
  <Section>
    <Toggle label={t('export.autoEnable')} checked={c.auto} onchange={(v) => setExport({ auto: v })} />
    <Row label={t('export.folder')}>
      <button disabled={!c.auto} onclick={pickAutoFolder}><Icon name="folder" />{t('export.choose')}</button>
      <button disabled={!autoPath} onclick={() => autoPath && reveal(autoPath)}><Icon name="folder" />{t('export.open')}</button>
      <span class="folder caption" title={c.autoFolder ?? ''}>{c.autoFolder ?? t('export.noFolder')}</span>
    </Row>
    <Row label={t('export.period')}>
      <select aria-label={t('export.period')} value={c.period} disabled={!c.auto} onchange={(e) => setExport({ period: val(e) as typeof c.period })}>
        {#each ['daily', 'weekly', 'monthly'] as period}<option value={period}>{t('export.' + period)}</option>{/each}
      </select>
      {#if c.period === 'weekly'}
        <select aria-label={t('export.weekday')} value={c.weekday} disabled={!c.auto} onchange={(e) => setExport({ weekday: +val(e) })}>
          {#each [1,2,3,4,5,6,7] as day}<option value={day}>{t('export.wd' + day)}</option>{/each}
        </select>
      {:else if c.period === 'monthly'}
        <select aria-label={t('export.monthday')} value={c.monthday} disabled={!c.auto} onchange={(e) => setExport({ monthday: +val(e) })}>
          {#each Array.from({length:28}, (_,i) => i + 1) as day}<option value={day}>{tn('export.dayFmt',day)}</option>{/each}
        </select>
      {/if}
    </Row>
    <Row label={t('export.time')}>
      <NumField label={t('export.hour')} value={c.hour} min={0} max={23} disabled={!c.auto} onchange={(v) => setExport({ hour: v })} />
      <span aria-hidden="true">:</span>
      <NumField label={t('export.minute')} value={c.minute} min={0} max={59} disabled={!c.auto} onchange={(v) => setExport({ minute: v })} />
    </Row>
    <p class="caption" class:hush={!c.auto}>{c.autoFolder ? (ex.s?.nextDue ? tf('export.next', fmtWhen(ex.s.nextDue)) : '-') : t('export.needFolder')}</p>
    <p class="caption">{t('export.autoDesc')}</p>
    <ExportResult auto button={false} />
  </Section>
{/if}
<style>
  .hush { visibility:hidden; }
  button { display:inline-flex; align-items:center; gap:8px; }
  .files { list-style:none; padding:0; margin:0; display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:8px 16px; }
  .files li { display:flex; flex-direction:column; }
  .files code, .files small { font-size:12px; line-height:20px; }
  .files small { color:var(--muted); }
  .folder { max-width:240px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
</style>
