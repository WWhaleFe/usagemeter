<script lang="ts">
  // 35일 기록에서 뽑은 숫자들.
  import { t, tf, tn } from '../lib/api.svelte';
  import { fmtMD, times, type Daily } from './util';
  let { daily }: { daily: Daily[] } = $props();
  const rec = $derived.by(() => {
    const by = new Map<number, number>();
    for (const s of daily) for (const [d, v] of s.days) by.set(d, (by.get(d) ?? 0) + v);
    const days = [...by].filter((x) => x[1] >= 0.01).sort((a, b) => a[0] - b[0]);
    if (!days.length) return null;
    const best = days.reduce((a, b) => (b[1] > a[1] ? b : a));
    let run = 1, streak = 1;
    for (let i = 1; i < days.length; i++) {
      const next = new Date(days[i - 1][0] * 1000);
      next.setDate(next.getDate() + 1);
      run = next.getTime() / 1000 === days[i][0] ? run + 1 : 1;
      streak = Math.max(streak, run);
    }
    const ai = daily.map((s) => ({ name: s.name, v: s.days.reduce((a, x) => a + x[1], 0) })).sort((a, b) => b.v - a.v)[0];
    const sum = days.reduce((a, x) => a + x[1], 0);
    return { best, streak, active: days.length, mean: sum / days.length, ai: ai.name, share: ai.v / sum };
  });
</script>

{#if rec}
  <dl>
    <div><dt>{t('an.recBest')}</dt><dd>{fmtMD(new Date(rec.best[0] * 1000))}<small>{tf('analytics.timesFmt', times(rec.best[1]))}</small></dd></div>
    <div><dt>{t('an.recMean')}</dt><dd>{tf('analytics.timesFmt', times(rec.mean))}</dd></div>
    <div><dt>{t('an.recActive')}</dt><dd>{tn('an.daysFmt', rec.active)}</dd></div>
    <div><dt>{t('an.recStreak')}</dt><dd>{tn('an.daysFmt', rec.streak)}</dd></div>
    <div><dt>{t('an.recTop')}</dt><dd>{rec.ai}<small>{Math.round(rec.share * 100)}%</small></dd></div>
  </dl>
{:else}<p>{t('analytics.itemsNone')}</p>{/if}

<style>
  dl { flex: 1; min-height: 0; margin: 0; display: flex; flex-direction: column; justify-content: space-between; }
  div { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex: 1; }
  div + div { border-top: 1px solid var(--grid); }
  dt { font-size: 14px; color: var(--text2); }
  dd { display: flex; align-items: baseline; gap: 8px; margin: 0; font-size: 16px; line-height: 24px; font-weight: 600; }
  small { font-size: 13px; font-weight: 400; color: var(--muted); }
  p { margin: auto; color: var(--text2); }
</style>
