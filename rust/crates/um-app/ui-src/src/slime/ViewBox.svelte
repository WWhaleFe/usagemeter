<script lang="ts">
  // 간단히·자세히 보기의 배치. 한눈에 배치와는 따로 저장된다.
  import { onDestroy } from 'svelte';
  import { ui, act, set, t, type ViewSet } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Row from '../components/Row.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Chip from './Chip.svelte';
  import Live from './Live.svelte';
  let { view }: { view: 'simple' | 'detail' } = $props();
  const key = $derived(view === 'simple' ? 'simpleView' as const : 'detailView' as const);
  const cfg = $derived(ui.s!.slime![key]);
  const at = (id: string) => { const i = cfg.order.indexOf(id); return i < 0 ? Infinity : i; };
  const ids = $derived([...ui.s!.slimeAis].sort((a, b) => at(a) === at(b) ? 0 : at(a) - at(b)));
  const on = $derived(ids.filter(id => !cfg.off.includes(id)));
  const flip = (list: string[], id: string) => list.includes(id) ? list.filter(x => x !== id) : [...list, id];
  const provider = (id: string) => ui.s!.providers.find(p => p.id === id);
  const name = (id: string) => provider(id)?.label || provider(id)?.name || id;
  const limitNames = (id: string) => provider(id)?.items.filter(it => !cfg.limitsOff.includes(it.key)).map(it => it.name).join(', ');
  let past = $state<ViewSet[]>([]);
  let message = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => {
    clearTimeout(timer);
    // 뜬 상자에서 꾹 눌러 고치던 것도 화면을 떠나면 마친다.
    if (ui.s?.slimeEdit) void act('slimeEdit', { cmd: 'done' });
  });
  async function write(next: ViewSet) {
    // 상자를 편집하는 중이면 한눈에가 떠 있으므로 먼저 마친다.
    if (ui.s?.slimeEdit) await act('slimeEdit', { cmd: 'done' });
    await set('slime', { [key]: next });
  }
  function save(patch: Partial<ViewSet>) {
    const now = $state.snapshot(cfg);
    past = [...past.slice(-39), now];
    message = '';
    void write({ ...now, ...patch });
  }
  function undo() {
    const last = past.at(-1);
    if (!last) return;
    past = past.slice(0, -1);
    void write($state.snapshot(last));
  }
  function toggle(id: string) {
    if (on.length === 1 && on[0] === id) {
      clearTimeout(timer);
      message = t('sl.lastItem');
      timer = setTimeout(() => message = '', 6000);
    } else save({ off: flip(cfg.off, id) });
  }
  /** `id`를 `to`가 있던 자리로. 숨긴 AI와 지금 값이 없는 AI의 차례도 잃지 않는다(um-core `ViewSet::shift`). */
  function shift(id: string, to: string) {
    const next = ids.filter(x => x !== id);
    next.splice(ids.indexOf(to), 0, id);
    save({ order: [...next, ...cfg.order.filter(x => !next.includes(x))] });
  }
  const base = $derived(!cfg.cols && !cfg.order.length && !cfg.off.length && !cfg.limitsOff.length);

  // 배치판. 높이는 AI 수로만 정해, 열을 바꾸거나 AI를 빼도 아래 줄이 움직이지 않는다.
  const GAP = 8;
  let width = $state(600);
  const cols = $derived(Math.max(1, Math.min(on.length, cfg.cols || (view === 'simple' ? 6 : 2))));
  const rows = $derived(Math.ceil(on.length / cols));
  const height = $derived(Math.max(2, ids.length) * 44 - GAP);
  const w = $derived(Math.min(view === 'simple' ? 120 : 240, (width - 32 + GAP) / cols - GAP));
  const h = $derived(Math.min(64, (height + GAP) / rows - GAP));
  const spot = (i: number) => ({ x: (i % cols) * (w + GAP), y: Math.floor(i / cols) * (h + GAP) });
  let drag = $state<{ id: string; sx: number; sy: number; dx: number; dy: number } | null>(null);
  const target = $derived.by(() => {
    if (!drag || Math.hypot(drag.dx, drag.dy) < 4) return -1;
    const from = spot(on.indexOf(drag.id));
    const far = (i: number) => Math.hypot(spot(i).x - from.x - drag!.dx, spot(i).y - from.y - drag!.dy);
    return on.reduce((best, _, i) => far(i) < far(best) ? i : best, 0);
  });
  function down(e: PointerEvent, id: string) {
    if (e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { id, sx: e.clientX, sy: e.clientY, dx: 0, dy: 0 };
  }
  function move(e: PointerEvent) {
    if (drag) { drag.dx = e.clientX - drag.sx; drag.dy = e.clientY - drag.sy; }
  }
  function up() {
    const id = drag?.id, to = on[target];
    drag = null;
    if (id && to && to !== id) shift(id, to);
  }
  function keydown(e: KeyboardEvent, i: number) {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const d = ({ ArrowLeft: -1, ArrowRight: 1, ArrowUp: -cols, ArrowDown: cols } as Record<string, number>)[e.key];
    if (d) { e.preventDefault(); if (on[i + d]) shift(on[i], on[i + d]); }
    else if (e.key === 'Delete' || e.key === 'Backspace') { e.preventDefault(); toggle(on[i]); }
  }
</script>
<Live place="t" />
<Section>
  <div class="stage">
    <div class="board" bind:clientWidth={width}>
      <div class="cells" style:width={cols * (w + GAP) - GAP + 'px'} style:height={height + 'px'}>
        <div class="inner" style:height={rows * (h + GAP) - GAP + 'px'}>
          {#if target >= 0}<i class="drop" style:left={spot(target).x + 'px'} style:top={spot(target).y + 'px'} style:width={w + 'px'} style:height={h + 'px'}></i>{/if}
          {#each on as id, i (id)}
            {@const moving = drag?.id === id}
            <div class="tile" class:moving style:left={spot(i).x + 'px'} style:top={spot(i).y + 'px'} style:width={w + 'px'} style:height={h + 'px'}
              style:transform={moving && drag ? `translate(${drag.dx}px,${drag.dy}px)` : undefined}>
              <button class="body" aria-label={name(id)} title={name(id)} onkeydown={(e) => keydown(e, i)}
                onpointerdown={(e) => down(e, id)} onpointermove={move} onpointerup={up} onpointercancel={() => drag = null}>
                <span class="name">{name(id)}</span>
                {#if view === 'detail' && h >= 56}<span class="limits">{limitNames(id) || '\u00a0'}</span>{/if}
              </button>
              {#if on.length > 1}
                <button class="out" aria-label={`${name(id)} ${t('sl.removeItem')}`} title={t('sl.removeItem')} onclick={() => toggle(id)}><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3.5 3.5l5 5M8.5 3.5l-5 5" /></svg></button>
              {/if}
            </div>
          {/each}
        </div>
      </div>
    </div>
    <div class="hint"><p class:off={!!message}>{t('sl.viewHint')}</p><p role="status">{message}</p></div>
  </div>
  <Row label={t('sl.viewCols')} note={view === 'detail' ? t('sl.detailColsNote') : undefined}>
    <Segmented label={t('sl.viewCols')} value={cfg.cols} options={[0, 1, 2, 3, ...(view === 'simple' ? [4, 5, 6] : [])].map(value => ({ value, label: value ? String(value) : t('sl.viewAuto') }))} onchange={(cols) => save({ cols })} />
  </Row>
  <div class="row" data-label={t('sl.viewAis')}>
    <div class="l">{t('sl.viewAis')}<small class="control-note">{t('sl.viewAisNote')}</small></div>
    <div class="chips">{#each ui.s!.slimeAis as id (id)}<Chip label={name(id)} on={on.includes(id)} check onclick={() => toggle(id)} />{/each}</div>
  </div>
  {#if view === 'detail'}
    <div class="row" data-label={t('sl.viewLimits')}>
      <div class="l">{t('sl.viewLimits')}<small class="control-note">{t('sl.viewLimitsNote')}</small></div>
      {#each ui.s!.slimeAis as id (id)}
        {#if provider(id)?.items.length}
          <div class="chips" class:dim={!on.includes(id)}>
            <span class="of">{name(id)}</span>
            {#each provider(id)!.items as it (it.key)}<Chip label={it.name} on={!cfg.limitsOff.includes(it.key)} check onclick={() => save({ limitsOff: flip(cfg.limitsOff, it.key) })} />{/each}
          </div>
        {/if}
      {/each}
    </div>
  {/if}
  <div class="row foot">
    <button class="btn" disabled={base} onclick={() => save({ cols: 0, order: [], off: [], limitsOff: [] })}>{t('sl.baseLayout')}</button>
    <button class="btn" disabled={!past.length} onclick={undo}>{t('sl.318')}</button>
  </div>
</Section>
<style>
  .stage { padding: 12px 0; }
  .board { background: #000; border-radius: 12px; padding: 16px; display: flex; justify-content: center; overflow: hidden; }
  .cells { flex: none; display: flex; align-items: center; }
  .inner { position: relative; width: 100%; }
  .drop { position: absolute; border-radius: 12px; pointer-events: none; background: rgba(255,255,255,.22); }
  .tile { position: absolute; border-radius: 12px; background: #1c1d21; box-shadow: inset 0 0 0 1px #34363d; }
  .tile.moving { z-index: 2; opacity: .88; }
  .tile .body.body { width: 100%; height: 100%; min-height: 0; padding: 4px 24px; border: 0; border-radius: 12px; background: none; color: #fff; display: flex; flex-direction: column; align-items: center; justify-content: center; cursor: grab; touch-action: none; }
  .tile .body.body:hover { background: rgba(255,255,255,.06); }
  .tile.moving .body.body { cursor: grabbing; }
  .tile .body.body:focus-visible { outline: 2px solid #fff; outline-offset: -2px; }
  .body span { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .name { font-size: 13px; line-height: 20px; font-weight: 500; }
  .limits { font-size: 12px; line-height: 16px; font-weight: 400; color: #a6aab2; }
  .tile .out.out { position: absolute; right: 0; top: 0; width: 24px; height: 24px; min-height: 0; padding: 0; border: 0; background: none; display: flex; align-items: center; justify-content: center; cursor: pointer; }
  .out svg { width: 16px; height: 16px; border-radius: 8px; background: #d6d8dc; fill: none; stroke: #000; stroke-width: 1.5; stroke-linecap: round; }
  .out:hover svg { background: #fff; }
  .tile .out.out:focus-visible { outline: 2px solid #fff; outline-offset: -2px; border-radius: 8px; }
  .tile.moving .out { visibility: hidden; }
  /* 안내와 알림을 겹쳐 두어 줄 수가 달라도 아래가 움직이지 않는다. */
  .hint { display: grid; margin: 8px 0 0; font-size: 12px; line-height: 20px; color: var(--muted); text-align: center; }
  .hint p { grid-area: 1 / 1; margin: 0; }
  .hint .off { visibility: hidden; }
  .chips { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; flex: 1 0 100%; padding-bottom: 4px; }
  .of { flex: 0 0 88px; font-size: 13px; line-height: 32px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dim { opacity: .45; }
  .row.foot.foot { justify-content: flex-end; gap: 8px; }
</style>
