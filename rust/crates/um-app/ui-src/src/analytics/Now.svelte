<script lang="ts">
  // 지금 남은 한도. 고리는 상자에서 고른 굵기, 끝 모양, 방향을 쓰고 막대는 모든 한도를 늘어놓는다.
  import { t, tf, ui } from '../lib/api.svelte';
  import { left, type Group, type Row } from './util';

  let { groups, form, now }: { groups: Group[]; form: string; now: number } = $props();
  const list = $derived(groups.map((g) => ({ ...g, rows: g.rows.filter((r) => r.current != null) })).filter((g) => g.rows.length));
  const cfg = $derived(ui.s!.slime!);
  const usedMode = $derived(ui.s!.main.barFillMode === 'used');
  const val = (r: Row) => (usedMode ? 1 - r.current! : r.current!);
  // 5시간 한도가 바깥 고리, 가장 적게 남은 나머지 한도가 안쪽 고리.
  const pair = (rows: Row[]) => {
    const five = rows.find((r) => r.fiveHour);
    const other = rows.filter((r) => r !== five).sort((a, b) => a.current! - b.current!)[0];
    return [five, other].filter((r): r is Row => !!r);
  };
</script>

{#if list.length === 0}
  <p class="none">{t('analytics.itemsNone')}</p>
{:else if form === 'bars'}
  <div class="cols">
    {#each list as g (g.id)}
      <div class="group">
        <h3><i style:background={g.color}></i>{g.name}</h3>
        {#each g.rows as r (r.name)}
          <div class="lim">
            <span class="name">{r.name}</span><span class="time">{r.resetAt ? left(r.resetAt - now) : ''}</span><b>{Math.round(val(r) * 100)}%</b>
            <span class="track"><span style:width="{val(r) * 100}%" style:background={r.tone}></span></span>
          </div>
        {/each}
      </div>
    {/each}
  </div>
{:else}
  <div class="rings">
    {#each list as g (g.id)}
      {@const rs = pair(g.rows)}
      <div class="ring">
        <svg viewBox="0 0 96 96" aria-hidden="true">
          {#each rs as r, i (r.name)}
            {@const R = 43 - i * 11}
            {@const w = i ? 5 : 7}
            {@const len = 2 * Math.PI * R}
            <circle cx="48" cy="48" r={R} class="back" stroke-width={w} />
            {#if val(r) > 0.004}
              <circle cx="48" cy="48" r={R} stroke={r.tone} stroke-width={w} stroke-linecap={cfg.cap} stroke-dasharray="{len * val(r)} {len}"
                transform="{cfg.dir === 'ccw' ? 'translate(96 0) scale(-1 1) ' : ''}rotate(-90 48 48)" />
            {/if}
          {/each}
          <text x="48" y="48" text-anchor="middle" dominant-baseline="central">{Math.round(val(rs[0]) * 100)}%</text>
        </svg>
        <div class="info">
          <h3>{g.name}</h3>
          {#each rs as r (r.name)}<p><i style:background={r.tone}></i><span>{r.name}</span><b>{Math.round(val(r) * 100)}%</b></p>{/each}
        </div>
        {#if rs[0].resetAt}<p class="time">{tf('an.resetIn', left(rs[0].resetAt - now))}</p>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  h3 { display: flex; align-items: center; gap: 8px; margin: 0 0 4px; font-size: 16px; line-height: 20px; font-weight: 600; }
  i { width: 8px; height: 8px; border-radius: 4px; flex: none; }
  p { margin: 0; }
  .none { padding: 8px 0; color: var(--text2); }
  .rings { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 20px 24px; padding: 8px 0; }
  .ring { display: grid; grid-template-columns: 80px minmax(0, 1fr); align-items: center; gap: 8px 12px; min-width: 0; }
  .ring svg { display: block; width: 100%; }
  .ring .time { grid-column: 1 / -1; font-size: 13px; line-height: 20px; }
  circle { fill: none; }
  .back { stroke: var(--track); }
  text { font-size: 21px; font-weight: 700; fill: var(--ink); }
  .info { flex: 1; font-size: 13px; line-height: 20px; }
  .info p { display: flex; align-items: center; gap: 8px; color: var(--text2); }
  .info p span { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  b { font-weight: 600; color: var(--ink); }
  .time { color: var(--muted); }
  .cols { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 20px 24px; padding: 8px 0; }
  .group { display: flex; flex-direction: column; gap: 8px; }
  .lim { display: grid; grid-template-columns: auto 1fr auto; gap: 4px 8px; font-size: 13px; line-height: 16px; }
  .lim .name { color: var(--text2); }
  .track { grid-column: 1 / -1; height: 6px; border-radius: 3px; background: var(--track); overflow: hidden; }
  .track span { display: block; height: 100%; border-radius: 3px; }
</style>
