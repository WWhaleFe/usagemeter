<script lang="ts">
  // 상자 배치 그림판. 실제 상자와 같은 칸에서 끌어 옮기고, 모서리를 끌어 크기를 바꾼다.
  import { t } from '../lib/api.svelte';
  import type { SlimeCell, SlimeGrid } from '../lib/api.svelte';
  import { limits } from './limits';
  let { kind, grid, selected, name, onselect, onplace, onlines, onremove }: {
    kind: 'h' | 'v' | 'c'; grid: SlimeGrid; selected: number | null; name: (c: SlimeCell) => string;
    onselect: (i: number) => void; onplace: (i: number, to: { x: number; y: number; w: number; h: number }) => void;
    onlines: (axis: 'cols' | 'rows', d: number, start: boolean) => void;
    onremove: (i: number) => void;
  } = $props();
  const GAP = 8;
  let width = $state(600);
  // 꼭짓점 배치는 칸이 없고 순서만 있다. 한 줄로 늘어놓아 보여 준다.
  const cells = $derived.by(() => {
    if (kind !== 'c') return grid.w.map(c => ({ ...c, x: c.x || 0, y: c.y || 0, h: c.h || 1 }));
    let x = 0;
    return grid.w.map(c => { const cell = { ...c, x, y: 0, h: 1 }; x += c.w; return cell; });
  });
  const cols = $derived(kind === 'c' ? cells.reduce((n, c) => n + c.w, 0) : grid.c);
  const rows = $derived(kind === 'c' ? 1 : grid.r);
  const size = $derived(Math.max(40, Math.min(rows > 3 ? 64 : 88, Math.floor((width - 32 + GAP) / cols) - GAP)));
  // 상자의 네 변. 그 줄에 항목이 하나라도 걸리면 줄일 수 없고, 이미 빈 줄이 있거나 한도면 늘릴 수 없다(um-core `slime::edit::most`).
  const max = $derived(kind === 'v' ? { cols: 4, rows: 8 } : { cols: 8, rows: 4 });
  const sides = $derived([
    { id: 'top', axis: 'rows', start: true, n: rows, used: cells.some(c => c.y === 0) },
    { id: 'left', axis: 'cols', start: true, n: cols, used: cells.some(c => c.x === 0) },
    { id: 'right', axis: 'cols', start: false, n: cols, used: cells.some(c => c.x + c.w === cols) },
    { id: 'bottom', axis: 'rows', start: false, n: rows, used: cells.some(c => c.y + c.h === rows) }
  ] as const);
  const px = (n: number) => n * (size + GAP) - GAP;
  let drag = $state<{ i: number; resize: boolean; sx: number; sy: number; dx: number; dy: number } | null>(null);
  const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));
  const target = $derived.by(() => {
    const c = drag && cells[drag.i];
    if (!drag || !c) return null;
    const gx = Math.round(drag.dx / (size + GAP)), gy = Math.round(drag.dy / (size + GAP));
    const [mw, mh] = limits(c.t, kind);
    return drag.resize
      ? { x: c.x, y: c.y, w: clamp(c.w + gx, 1, mw), h: clamp(c.h + gy, 1, mh) }
      : { x: clamp(c.x + gx, 0, cols - c.w), y: clamp(c.y + gy, 0, rows - c.h), w: c.w, h: c.h };
  });
  function down(e: PointerEvent, i: number, resize: boolean) {
    if (e.button !== 0) return;
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { i, resize, sx: e.clientX, sy: e.clientY, dx: 0, dy: 0 };
    onselect(i);
  }
  function move(e: PointerEvent) {
    if (!drag) return;
    drag.dx = e.clientX - drag.sx; drag.dy = e.clientY - drag.sy;
  }
  function up() {
    const d = drag, to = target;
    drag = null;
    const c = d && cells[d.i];
    if (d && c && to && (to.x !== c.x || to.y !== c.y || to.w !== c.w || to.h !== c.h)) onplace(d.i, to);
  }
</script>
{#snippet side(s: (typeof sides)[number])}
  {@const cut = t('sl.cut.' + s.id)}
  {@const add = t('sl.add.' + s.id)}
  <div class="lines {s.id}" role="group" aria-label={t('sl.side.' + s.id)}>
    <button class="btn" disabled={s.used || s.n <= 1} aria-label={cut} title={s.used ? t('sl.cutBlocked') : cut} onclick={() => onlines(s.axis, -1, s.start)}><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 6h7" /></svg></button>
    <button class="btn" disabled={!s.used || s.n >= max[s.axis]} aria-label={add} title={s.n >= max[s.axis] ? t('sl.addMax') : s.used ? add : t('sl.addBlocked')} onclick={() => onlines(s.axis, 1, s.start)}><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 6h7M6 2.5v7" /></svg></button>
  </div>
{/snippet}
<div class="frame" class:plain={kind === 'c'} data-label={kind === 'c' ? undefined : t('sl.boxCells')}>
{#if kind !== 'c'}{#each sides as s (s.id)}{@render side(s)}{/each}{/if}
<div class="board" bind:clientWidth={width}>
  <div class="cells" style:width={px(cols) + 'px'} style:height={px(rows) + 'px'}>
    {#if kind !== 'c'}
      {#each { length: cols * rows } as _, n}
        <i class="slot" style:left={(n % cols) * (size + GAP) + 'px'} style:top={Math.floor(n / cols) * (size + GAP) + 'px'} style:width={size + 'px'} style:height={size + 'px'}></i>
      {/each}
    {/if}
    {#if drag && target && (drag.dx || drag.dy)}
      <i class="drop" style:left={target.x * (size + GAP) + 'px'} style:top={target.y * (size + GAP) + 'px'} style:width={px(target.w) + 'px'} style:height={px(target.h) + 'px'}></i>
    {/if}
    {#each cells as c, i (c.t + (c.ai || ''))}
      {@const moving = drag?.i === i}
      <div class="tile" class:on={selected === i} class:moving
        style:left={c.x * (size + GAP) + 'px'} style:top={c.y * (size + GAP) + 'px'}
        style:width={(moving && drag?.resize ? Math.max(size, px(c.w) + drag.dx) : px(c.w)) + 'px'}
        style:height={(moving && drag?.resize && kind !== 'c' ? Math.max(size, px(c.h) + drag.dy) : px(c.h)) + 'px'}
        style:transform={moving && drag && !drag.resize ? `translate(${drag.dx}px,${kind === 'c' ? 0 : drag.dy}px)` : undefined}>
        <button class="body" aria-pressed={selected === i} aria-label={name(c)} title={name(c)} onclick={() => { if (selected !== i) onselect(i); }}
          onpointerdown={(e) => down(e, i, false)} onpointermove={move} onpointerup={up} onpointercancel={() => drag = null}>
          <svg class="art" viewBox={['chart', 'trend', 'trends'].includes(c.t) ? '0 0 64 24' : '0 0 24 24'} aria-hidden="true">
            {#if c.t === 'ring'}<circle class="track" cx="12" cy="12" r="9" /><circle cx="12" cy="12" r="9" pathLength="100" stroke-dasharray="70 100" transform="rotate(-90 12 12)" />
            {:else if c.t === 'chart'}<path d="M3 6h14l8 6 9-3 9 8 9-4 9 6" />
            {:else if c.t === 'percent'}<path d="M5 19 19 5" /><circle cx="7" cy="7" r="3" /><circle cx="17" cy="17" r="3" />
            {:else if c.t === 'trend'}<path d="M5 2v20h56M9 8h12l8 5 9-3 9 6 12-3" />
            {:else if c.t === 'trends'}<path d="M3 5h14l8 5 9-3 9 6 18-3M3 14l14 3 8-4 9 6 9-2 18 4" />
            {:else if c.t === 'bars'}<path d="M4 6h16M4 12h10M4 18h13" />
            {:else if c.t === 'simple'}<path d="M4 9h6M14 9h6M4 15h6M14 15h6" />
            {:else if c.t === 'reset'}<path d="M20 12a8 8 0 1 1-2.5-5.8M20 4v4h-4" />
            {:else if c.t === 'pace'}<path d="M4 17a9 9 0 1 1 16 0M12 14l4-5" />
            {:else if c.t === 'detail'}<path d="M4 4h9M4 12h16M4 20h10" /><path class="track" d="M14 20h6" />
            {:else if c.t === 'limits'}<path d="M4 5h16M4 12h11M4 19h6" /><path class="track" d="M15 12h5M10 19h10" />
            {:else if c.t === 'week'}<path class="track" d="M3 14h18" /><path d="M3 14h9M15 9v10" />
            {:else if c.t === 'days' || c.t === 'tokenDays'}<path d="M4 19v-5M8 19V9M12 19v-8M16 19v-3M20 19V5" />
            {:else if c.t === 'heat'}<path d="M5 6h2M11 6h2M17 6h2M5 12h2M17 12h2M11 18h2M17 18h2" />
            {:else if c.t === 'resets'}<path d="M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01" />
            {:else if c.t === 'models'}<path d="M4 6h16M4 12h9M4 18h5" />
            {:else if c.t === 'tokens'}<path d="M5 19v-6M12 19V5M19 19v-9" />
            {:else}<path d="M5 5h5v5H5zM14 5h5v5h-5zM5 14h5v5H5zM14 14h5v5h-5z" />{/if}
          </svg>
          <span>{name(c)}</span>
        </button>
        {#if cells.length > 1}
          <button class="out" aria-label={`${name(c)} ${t('sl.removeItem')}`} title={t('sl.removeItem')} onclick={() => onremove(i)}><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3.5 3.5l5 5M8.5 3.5l-5 5" /></svg></button>
        {/if}
        {#if limits(c.t, kind).some(n => n > 1)}
          <span class="grip" class:length={kind === 'c'} aria-hidden="true" title={t('sl.gripTip')}
            onpointerdown={(e) => down(e, i, true)} onpointermove={move} onpointerup={up} onpointercancel={() => drag = null}>
            <svg viewBox="0 0 12 12"><path d="M10 4v6H4" /></svg>
          </span>
        {/if}
      </div>
    {/each}
  </div>
</div>
</div>
<style>
  .frame { display: grid; grid-template: 'a top b' auto 'left board right' 1fr 'c bottom d' auto / auto minmax(0, 1fr) auto; gap: 8px; }
  .frame.plain { display: block; }
  .lines { display: flex; gap: 4px; align-items: center; justify-content: center; }
  .lines.left, .lines.right { flex-direction: column; }
  .lines.top { grid-area: top; } .lines.left { grid-area: left; } .lines.right { grid-area: right; } .lines.bottom { grid-area: bottom; }
  .lines .btn.btn { width: 28px; height: 28px; min-height: 0; padding: 0; display: flex; align-items: center; justify-content: center; }
  .lines svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; }

  .board { grid-area: board; background: #000; border-radius: 12px; padding: 16px; display: flex; justify-content: center; overflow: hidden; }
  .cells { position: relative; flex: none; }
  .slot, .drop { position: absolute; border-radius: 12px; pointer-events: none; }
  .slot { border: 1px dashed #3a3d44; }
  .drop { background: rgba(255,255,255,.22); }
  .tile { position: absolute; border-radius: 12px; background: #1c1d21; box-shadow: inset 0 0 0 1px #34363d; }
  .tile.on { box-shadow: inset 0 0 0 2px #fff; }
  .tile.moving { z-index: 2; opacity: .88; }
  .tile .body.body { width: 100%; height: 100%; min-height: 0; padding: 4px 4px 12px; border: 0; border-radius: 12px; background: none; color: #fff; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; cursor: grab; touch-action: none; }
  .tile .body.body:hover { background: rgba(255,255,255,.06); }
  .tile.moving .body.body { cursor: grabbing; }
  .tile .body.body:focus-visible { outline: 2px solid #fff; outline-offset: 2px; }
  .art { flex: 0 1 28px; min-height: 0; width: 100%; fill: none; stroke: #fff; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .art .track { stroke: #44474f; }
  .body span { font-size: 12px; line-height: 16px; font-weight: 500; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: #d6d8dc; }
  .tile .out.out { position: absolute; right: 0; top: 0; width: 24px; height: 24px; min-height: 0; padding: 0; border: 0; background: none; display: flex; align-items: center; justify-content: center; cursor: pointer; }
  .out svg { width: 16px; height: 16px; border-radius: 8px; background: #d6d8dc; fill: none; stroke: #000; stroke-width: 1.5; stroke-linecap: round; }
  .out:hover svg { background: #fff; }
  .tile .out.out:focus-visible { outline: 2px solid #fff; outline-offset: -2px; border-radius: 8px; }
  .tile.moving .out { visibility: hidden; }
  .grip { position: absolute; right: 0; bottom: 0; width: 24px; height: 24px; display: flex; align-items: center; justify-content: center; cursor: nwse-resize; touch-action: none; }
  .grip.length { cursor: ew-resize; }
  .grip svg { width: 12px; height: 12px; fill: none; stroke: #a6aab2; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .grip:hover svg, .on .grip svg { stroke: #fff; }
</style>
