<script lang="ts">
  import { onDestroy } from 'svelte';
  import { ui, act, set, t, tf, type SlimeCell, type SlimeLayouts } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Row from '../components/Row.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Select from '../components/Select.svelte';
  import Toggle from '../components/Toggle.svelte';
  import Live from './Live.svelte';
  import Cards from './Cards.svelte';
  import Board from './Board.svelte';
  import Chip from './Chip.svelte';
  import Stepper from './Stepper.svelte';
  import ViewBox from './ViewBox.svelte';
  import { limits } from './limits';
  import { isMulti, multi, nextAi, single } from './widgets';
  import { labels } from './labels';
  import { presets } from './presets';
  import { layoutArt } from './art';
  import { makeLayout, type LayoutId } from './layouts';
  type Kind = keyof SlimeLayouts;
  let kind = $state<Kind>('h');
  let message = $state('');
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  const text = (s: string) => t(labels[s]);
  // 사각형 꼭짓점은 위·아래 배치를 함께 써서 따로 고칠 것이 없다.
  const rect = $derived(ui.s?.slime?.cshape === 'rect' || ui.s?.slime?.boxForm === 'float');
  const without = (k: Kind) => k === 'c' && rect || k === 'v' && ui.s?.slime?.vTurn === false;
  $effect(() => { if (without(kind)) chooseKind('h'); });
  const editing = $derived(ui.s?.slimeEdit);
  const grid = $derived(ui.s?.slimeLayouts?.[kind]);
  // 선만 쓰는 상태에서는 상자를 열 수 없어 고른 항목을 여기서만 기억한다.
  let local = $state<number | null>(null);
  const selected = $derived(editing ? (editing.kind === kind ? editing.sel : null) : local);
  const item = $derived(selected === null ? undefined : grid?.w[selected]);
  const hasSelection = $derived(selected !== null && !!grid?.w[selected]);
  $effect(() => { if (ui.s?.slimeEdit) kind = ui.s.slimeEdit.kind; });
  function chooseKind(next: Kind) {
    kind = next; local = null;
    if (editing) void act('slimeEdit', { cmd: 'kind', kind });
  }
  function itemName(cell: SlimeCell) {
    if (cell.t !== 'ring') return t([...multi, ...single].find(o => o.t === cell.t)!.label) + (cell.ai ? ' ' + accountName(cell.ai) : '');
    return tf(labels['%@ 고리'], accountName(cell.ai || ''));
  }
  const shortName = (cell: SlimeCell) => cell.t === 'ring' ? accountName(cell.ai || '') : itemName(cell);
  function accountName(id: string) {
    const provider = ui.s?.providers.find(p => p.id === id);
    return provider?.label || provider?.name || id;
  }
  const hours = [6, 12, 24, 168];
  const count = (type: SlimeCell['t']) => grid?.w.filter(cell => cell.t === type).length ?? 0;
  /** 아직 이 위젯으로 보고 있지 않은 AI로 하나 더 넣는다. 첫 번째는 자동이다. */
  function more(type: SlimeCell['t']) {
    const next = nextAi(grid?.w.filter(cell => cell.t === type).map(cell => cell.ai || '') ?? [], ui.s?.slimeAis || [], ui.s?.slimeMain || '');
    if (next === undefined) say('sl.multiFull'); else void op('toggle', { t: type, ai: next });
  }
  function has(type: SlimeCell['t'], ai?: string) {
    return !!grid?.w.some(cell => cell.t === type && (cell.ai || '') === (ai || ''));
  }
  function say(key: string) {
    clearTimeout(noticeTimer);
    message = t(key);
    noticeTimer = setTimeout(() => message = '', 6000);
  }
  /** 첫 조작에서 편집을 시작한다. 되돌리기가 이때부터 쌓이고, 실제 상자에도 편집 표시가 나온다. */
  async function begin() {
    if (!ui.s?.slimeEdit && ui.s?.slime?.mode !== 'line') await act('slimeEdit', { cmd: 'start', kind });
  }
  async function select(i: number) {
    local = i;
    await begin();
    await act('slimeEdit', { cmd: 'select', i });
  }
  async function send(op: string, args: Record<string, unknown> = {}) {
    await begin();
    return ((await act('slimeEdit', { cmd: 'op', kind, op, ...args })) as { deny?: string } | null)?.deny;
  }
  async function op(op: string, args: Record<string, unknown> = {}) {
    const deny = await send(op, args);
    if (!deny) { message = ''; return; }
    const shrinking = (op === 'cols' || op === 'rows') && Number(args.d) < 0;
    say(shrinking && ['occupied', 'limit'].includes(deny) ? 'sl.shrinkOccupied'
      : ({ last: 'sl.lastItem', occupied: 'sl.noRoom', limit: 'sl.layoutLimit' }[deny] || 'sl.badLayout'));
  }
  function move(dx: number, dy: number) {
    if (hasSelection) void op('nudge', { i: selected, dx, dy });
  }
  /** 상자 끝에 닿은 항목을 키우면 앱이 한도 안에서 칸도 함께 늘린다. */
  async function resize(dw: number, dh: number, i = selected) {
    if (i !== null) await op('resize', { i, dw, dh });
  }
  function place(i: number, to: { x: number; y: number; w: number; h: number }) {
    const c = grid?.w[i];
    if (!c || !grid) return;
    if (to.w !== c.w || to.h !== (c.h || 1)) { void resize(to.w - c.w, to.h - (c.h || 1), i); return; }
    if (kind !== 'c') { void op('place', { i, ...to }); return; }
    // 꼭짓점은 칸 대신 순서로 놓는다. 놓은 칸을 차지하던 항목의 순서로 간다.
    let x = 0, start = 0;
    const ends = grid.w.map((cell, n) => { if (n === i) start = x; x += cell.w; return x; });
    const column = to.x > start ? to.x + to.w - 1 : to.x;
    const next = ends.findIndex(end => column < end);
    if (next >= 0 && next !== i) void op('order', { i, to: next });
  }
  function remove() { if (hasSelection) void op('remove', { i: selected }); }
  function keydown(event: KeyboardEvent) {
    if (!editing || event.defaultPrevented || event.isComposing) return;
    if (event.key === 'Escape') {
      event.preventDefault(); void act('slimeEdit', { cmd: 'done' }); return;
    }
    if ((event.metaKey || event.ctrlKey) && !event.shiftKey && event.key.toLowerCase() === 'z') {
      event.preventDefault(); if (editing.undo) void act('slimeEdit', { cmd: 'undo' }); return;
    }
    if (event.target instanceof Element && event.target.closest('input, select, textarea, [contenteditable]:not([contenteditable="false"]), .seg')) return;
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    const direction = ({ ArrowLeft: { dx: -1, dy: 0 }, ArrowRight: { dx: 1, dy: 0 }, ArrowUp: { dx: 0, dy: -1 }, ArrowDown: { dx: 0, dy: 1 } } as Record<string, { dx: number; dy: number }>)[event.key];
    if (direction) {
      event.preventDefault();
      const dx = kind === 'c' ? direction.dx || direction.dy : direction.dx;
      const dy = kind === 'c' ? 0 : direction.dy;
      if (event.shiftKey) void resize(dx, dy); else move(dx, dy);
    } else if (event.key === 'Delete' || event.key === 'Backspace') {
      event.preventDefault(); remove();
    }
  }
  onDestroy(() => {
    clearTimeout(noticeTimer);
    if (ui.s?.slimeEdit) void act('slimeEdit', { cmd: 'done' });
  });
  function same(id: LayoutId) {
    if (id === 'base') return ui.s?.slime?.layouts === null;
    const stored = ui.s?.slime?.layouts;
    if (!stored) return false;
    const normalize = (l: any) => JSON.stringify(['h','v','c'].map(k => [l[k].c,l[k].r,l[k].w.map((o: any) => k === 'c' ? [o.t,o.ai || '',o.w] : [o.t,o.ai || '',o.x || 0,o.y || 0,o.w,o.h || 1])]));
    return normalize(stored) === normalize(makeLayout(id, ui.s?.slimeAis || []));
  }
  const items = $derived(presets.lay.map(p => ({value:p.lay!,name:p.n,desc:p.d,art:layoutArt(makeLayout(p.lay as LayoutId,ui.s?.slimeAis || []).h),active:same(p.lay as LayoutId)})));
</script>
<svelte:window onkeydown={keydown} />
{#if ui.s?.slime}
  <Live place={kind === 'h' ? 't' : kind === 'v' ? 'l' : 'tl'} />
  <Section title={t('sl.162')} fold bare>
    <Cards {items} dark onchange={(id) => act('slimeEdit', {cmd:'set', layouts:id === 'base' ? null : makeLayout(id as LayoutId,ui.s?.slimeAis || [])})} />
  </Section>
  <Section title={t('sl.boardTitle')}>
    <Row label={text('어느 자리의 상자')} note={t(rect ? 'sl.placeNoteRect' : 'sl.placeNote')}>
      <Segmented label={text('어느 자리의 상자')} value={kind} options={(['h', 'v', 'c'] as const).map(value => ({ value, disabled: without(value), label: value === 'h' && !ui.s!.slime!.vTurn ? t('sl.vAll') : text({ h: '위·아래', v: '왼쪽·오른쪽', c: '꼭짓점' }[value]) }))} onchange={chooseKind} />
    </Row>
    <Toggle label={t('sl.vTurn')} note={t('sl.vTurnNote')} checked={ui.s.slime.vTurn} onchange={(vTurn) => { local = null; void set('slime', { vTurn }); }} />
    <Toggle disabled={kind !== 'v'} label={t('sl.vSame')} note={t('sl.vSameNote')} checked={ui.s.slime.vSame} onchange={(vSame) => { local = null; void set('slime', { vSame }); }} />
    {#if grid}
      <div class="stage">
        <Board {kind} {grid} {selected} name={shortName} onselect={select} onplace={place} onlines={(axis, d, start) => op(axis, { d, start })} onremove={(i) => op('remove', { i })} />
        <p class="hint">{message || t(kind === 'c' ? 'sl.boardHintCorner' : 'sl.boardHint')}<br />{message || kind === 'c' ? '\u00a0' : t('sl.boxCellsNote')}</p>
        <span class="sr" role="status">{message}</span>
      </div>
      <div class="row picked" data-label={t('sl.itemSize')}>
        <div class="l">{item ? itemName(item) : t('sl.itemSize')}{#if !item}<small class="control-note">{t('sl.boardPick')}</small>{/if}</div>
        {#if item}
          {@const max = limits(item.t, kind)}
          <div class="row-controls">
            {#if max[0] === 1 && max[1] === 1}<span class="fixed">{t('sl.fixedSize')}</span>{/if}
            {#if max[0] > 1}<Stepper label={t(kind === 'c' ? 'sl.length' : 'sl.horizontal')} value={item.w} less={item.w > 1} more={item.w < max[0]} step={(d) => resize(d, 0)} />{/if}
            {#if max[1] > 1}<Stepper label={t('sl.vertical')} value={item.h || 1} less={(item.h || 1) > 1} more={(item.h || 1) < max[1]} step={(d) => resize(0, d)} />{/if}
            <button class="btn" onclick={remove}>{text('빼기')}</button>
          </div>
        {/if}
      </div>
      <Row label={t('sl.itemAi')} disabled={!item || !isMulti(item.t)}>
        <Select disabled={!item || !isMulti(item.t)} label={t('sl.itemAi')} value={ui.s.slimeAis.includes(item?.ai || '') ? item!.ai! : ''} options={[{ value: '', label: tf('sl.itemAuto', accountName(ui.s.slimeMain)) }, ...ui.s.slimeAis.map(id => ({ value: id, label: accountName(id) }))]} onchange={(ai) => op('ai', { i: selected, ai })} />
      </Row>
      <div class="row" data-label={t('sl.include')}>
        <div class="l">{t('sl.include')}<small class="control-note">{t('sl.includeNote')}</small></div>
        <div class="chips">
          {#each ui.s.slimeAis as ai (ai)}<Chip label={accountName(ai)} on={has('ring', ai)} check onclick={() => op('toggle', { t: 'ring', ai })} />{/each}
          {#each single as type (type.t)}<Chip label={t(type.label)} note={t(type.note)} on={has(type.t)} check onclick={() => op('toggle', { t: type.t })} />{/each}
        </div>
      </div>
      <div class="row" data-label={t('sl.multi')}>
        <div class="l">{t('sl.multi')}<small class="control-note">{t('sl.multiNote')}</small></div>
        <div class="chips">
          {#each multi as type (type.t)}
            <Chip label={t(type.label)} note={t(type.note)} on={count(type.t) > 0} count={count(type.t)} onclick={() => more(type.t)} />
          {/each}
        </div>
      </div>
      <Row label={t('sl.wholeSize')} note={t('sl.wholeSizeNote')}>
        <Segmented label={t('sl.wholeSize')} value={ui.s.slime.ringSize} options={[['m','slime.sizeM'],['s','slime.sizeS'],['xs','slime.sizeXs']].map(([value, label]) => ({ value, label: t(label) }))} onchange={(ringSize) => set('slime', { ringSize })} />
      </Row>
      <div class="row foot">
        <button class="btn" onclick={() => op('base')}>{text('처음 배치로')}</button>
        <button class="btn" disabled={!editing?.undo} onclick={() => act('slimeEdit', { cmd: 'undo' })}>{text('되돌리기')}</button>
        <button class="btn primary" disabled={!editing} onclick={() => { local = null; void act('slimeEdit', { cmd: 'done' }); }}>{text('완료')}</button>
      </div>
    {/if}
  </Section>
  <ViewBox view="simple" />
  <ViewBox view="detail" />
  <Section title={t('sl.chartTitle')}>
    <Row label={t('sl.chartAi')} note={t('sl.chartAiNote')}>
      <Select label={t('sl.chartAi')} value={ui.s.slimeAis.includes(ui.s.slime.chartAi) ? ui.s.slime.chartAi : ''} options={[{ value: '', label: t('sl.chartAuto') }, ...ui.s.slimeAis.map(id => ({ value: id, label: accountName(id) }))]} onchange={(chartAi) => set('slime', { chartAi })} />
    </Row>
    <Row label={t('sl.chartRange')}>
      <Segmented label={t('sl.chartRange')} value={ui.s.slime.chartH} options={hours.map(value => ({ value, label: t('sl.chart' + value) }))} onchange={(chartH) => set('slime', { chartH })} />
    </Row>
  </Section>
{/if}
<style>
  .stage { padding: 4px 0 12px; }
  .hint { margin: 8px 0 0; font-size: 12px; line-height: 20px; color: var(--muted); text-align: center; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .picked { border-top: 1px solid var(--line); min-height: 60px; }
  .fixed { font-size: 12px; color: var(--muted); }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; flex: 1 0 100%; padding-bottom: 4px; }
  .row.foot.foot { justify-content: flex-end; gap: 8px; border-top: 1px solid var(--line); }
</style>
