<script lang="ts">
  // 앞으로 7일: 한도마다 지금부터 초기화까지의 막대. 그 전에 바닥날 것 같으면 그때까지만 진하다.
  import { t, tf, ui } from '../lib/api.svelte';
  import { clock, left, type Group } from './util';

  let { groups, now }: { groups: Group[]; now: number } = $props();
  const DAY = 86400;
  const rows = $derived(groups.flatMap((g) => g.rows.filter((r) => r.resetAt).map((r) => ({ ...r, ai: g.name })))
    .sort((a, b) => a.resetAt! - b.resetAt!));
  const span = $derived(Math.max(6 * 3600, ...rows.map((r) => r.resetAt! - now)));
  // 5시간 한도와 주간 한도를 한 줄에서 견주도록 제곱근 눈금을 쓴다.
  const X = (sec: number) => Math.sqrt(Math.max(0, Math.min(1, sec / span))) * 100;
  const marks = $derived([3600, 5 * 3600, DAY, 3 * DAY, 7 * DAY].filter((s) => s <= span));
</script>

{#if rows.length === 0}
  <p class="none">{t('an.noReset')}</p>
{:else}
  <div class="grid" lang={ui.s!.lang}>
    <span></span>
    <div class="axis"><span style:left="0">{t('an.nowMark')}</span>{#each marks as m (m)}<span style:left="{X(m)}%">{left(m)}</span>{/each}</div>
    <span></span>
    {#each rows as r (r.ai + r.name)}
      {@const out = r.eta.kind === 'at' && r.eta.t! < r.resetAt! ? r.eta.t! : null}
      <span class="name"><i style:background={r.color}></i>{r.ai} {r.name}</span>
      <div class="lane" title={out ? tf('analytics.etaAt', clock(out)) : t('analytics.etaSafe')}>
        {#each marks as m (m)}<span class="tick" style:left="{X(m)}%"></span>{/each}
        <span class="bar" style:width="{X(r.resetAt! - now)}%" style:background={r.color} class:pale={out != null}></span>
        {#if out}<span class="bar" style:width="{X(out - now)}%" style:background={r.color}></span><span class="stop" style:left="{X(out - now)}%"></span>{/if}
      </div>
      <span class="when" class:hit={out != null}>{out ? tf('analytics.etaAt', clock(out)) : tf('an.resetAt', clock(r.resetAt!))}</span>
    {/each}
  </div>
{/if}

<style>
  .none { margin: 0; padding: 8px 0; color: var(--text2); }
  .grid { display: grid; grid-template-columns: minmax(96px, 184px) minmax(0, 1fr) auto; gap: 8px 16px; align-items: center; font-size: 13px; line-height: 16px; }
  .axis { position: relative; height: 16px; color: var(--muted); }
  .axis span { position: absolute; transform: translateX(-50%); white-space: nowrap; }
  .axis span:first-child { transform: none; }
  .axis span:last-child:not(:first-child) { transform: translateX(-100%); }
  .name { display: flex; align-items: center; gap: 8px; color: var(--text2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  i { width: 8px; height: 8px; border-radius: 4px; flex: none; }
  .lane { position: relative; height: 16px; }
  .tick { position: absolute; top: 0; bottom: 0; width: 1px; background: var(--grid); }
  .bar { position: absolute; left: 0; top: 4px; height: 8px; border-radius: 4px; }
  .bar.pale { opacity: .3; }
  .stop { position: absolute; top: 0; width: 2px; height: 16px; margin-left: -1px; background: var(--ink); }
  .when { color: var(--muted); white-space: nowrap; }
  .when.hit { color: var(--ink); font-weight: 600; }
</style>
