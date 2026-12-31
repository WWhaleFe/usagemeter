<script lang="ts">
  // 색 고르기. 모든 설정 화면과 두 플랫폼이 함께 쓴다. 고르면 바로 적용되고, 창을 닫기 전에는 처음 색으로 되돌릴 수 있다.
  import { ui, t } from '../lib/api.svelte';
  import { hex, hsv, isHex, palette, sameHex, type Hsv } from '../lib/color';
  let { value, alpha = 1, disabled = false, label = '', title = '', onpick, onnative }: {
    value: string; /** 색 칸에만 비치는 투명도. 고른 색에는 부르는 쪽이 이어 붙인다. */ alpha?: number; disabled?: boolean; label?: string; title?: string; onpick: (hex: string) => void;
    /** 맥 색상 창을 직접 여는 화면(투명도까지 고르는 AI 대표색). 없으면 웹뷰의 색 입력으로 연다. */
    onnative?: () => void;
  } = $props();

  const KEY = 'um.recentColors', COLS = 8, W = 272, H = 344;
  function loadRecent(): string[] {
    try { const v = JSON.parse(localStorage.getItem(KEY) ?? '[]'); return Array.isArray(v) ? v.filter(isHex).slice(0, COLS) : []; } catch { return []; }
  }
  let recent = $state<string[]>([]);
  let open = $state(false);
  let mode = $state<'palette' | 'custom'>('palette');
  let well: HTMLButtonElement;
  let pop = $state<HTMLDivElement>();
  let native = $state<HTMLInputElement>();
  let pos = $state({ left: 0, top: 0 });
  let first = $state('#000000');
  let now = $state('#000000');
  let tone = $state<Hsv>([0, 0, 0]);
  let draft = $state('');
  const on = $derived(open ? now : value);

  // 색판을 끄는 동안 저장이 밀리지 않게 모아 보낸다.
  let timer: ReturnType<typeof setTimeout> | undefined;
  let waiting = '';
  function flush() { clearTimeout(timer); timer = undefined; if (waiting) { onpick(waiting); waiting = ''; } }
  function apply(c: string, keep = false) {
    now = c.toLowerCase(); draft = now.slice(1).toUpperCase();
    if (!keep) tone = hsv(now);
    waiting = now; timer ??= setTimeout(flush, 60);
  }
  function show() {
    if (open) return close();
    const r = well.getBoundingClientRect(), below = r.bottom + 8;
    pos = {
      left: Math.max(8, Math.min(r.right - W, window.innerWidth - W - 8)),
      top: below + H <= window.innerHeight - 8 ? below : Math.max(8, r.top - H - 8)
    };
    recent = loadRecent(); first = now = value.toLowerCase(); draft = now.slice(1).toUpperCase(); tone = hsv(now);
    mode = 'palette'; open = true;
  }
  function close() {
    if (!open) return;
    flush();
    if (!sameHex(now, first)) {
      try { localStorage.setItem(KEY, JSON.stringify([now, ...loadRecent().filter(c => !sameHex(c, now))].slice(0, COLS))); } catch { /* 저장 못 해도 선택은 된다 */ }
    }
    open = false;
  }
  function typeHex() {
    const v = draft.trim().replace(/^#/, ''), full = '#' + (v.length === 3 ? [...v].map(c => c + c).join('') : v);
    if (isHex(full)) apply(full); else draft = now.slice(1).toUpperCase();
  }
  const clamp = (v: number) => Math.max(0, Math.min(1, v));
  function setTone(next: Hsv) { tone = next; apply(hex(next), true); }
  function drag(e: PointerEvent) {
    const area = e.currentTarget as HTMLElement;
    if (e.type === 'pointerdown') area.setPointerCapture(e.pointerId);
    else if (!area.hasPointerCapture(e.pointerId)) return;
    const r = area.getBoundingClientRect();
    setTone([tone[0], clamp((e.clientX - r.left) / r.width), 1 - clamp((e.clientY - r.top) / r.height)]);
  }
  function nudge(e: KeyboardEvent) {
    const d = ({ ArrowLeft: [-.02, 0], ArrowRight: [.02, 0], ArrowUp: [0, .02], ArrowDown: [0, -.02] } as Record<string, number[]>)[e.key];
    if (!d) return;
    e.preventDefault(); setTone([tone[0], clamp(tone[1] + d[0]), clamp(tone[2] + d[1])]);
  }
  $effect(() => {
    if (!open) return;
    const down = (e: PointerEvent) => { const at = e.target as Node; if (!pop?.contains(at) && !well.contains(at)) close(); };
    const key = (e: KeyboardEvent) => { if (e.key === 'Escape') { e.stopPropagation(); close(); well.focus(); } };
    addEventListener('pointerdown', down, true); addEventListener('keydown', key, true);
    addEventListener('resize', close); addEventListener('scroll', close, true);
    return () => {
      removeEventListener('pointerdown', down, true); removeEventListener('keydown', key, true);
      removeEventListener('resize', close); removeEventListener('scroll', close, true);
    };
  });
  $effect(() => () => { if (timer) flush(); });
</script>

{#snippet swatch(c: string)}
  <button class="sw" class:on={sameHex(c, now)} style:--c={c} title={c.toUpperCase()} aria-label={c} aria-pressed={sameHex(c, now)} onclick={() => apply(c)}></button>
{/snippet}
<button bind:this={well} class="well" {disabled} title={title || t('cp.pick')} aria-label={label} aria-haspopup="dialog" aria-expanded={open} onclick={show}><span style:background={on} style:opacity={alpha}></span></button>
{#if open}
  <div bind:this={pop} class="pick" role="dialog" aria-label={label} style:left="{pos.left}px" style:top="{pos.top}px">
    <div class="tabs">
      {#each ['palette', 'custom'] as const as m}<button aria-pressed={mode === m} onclick={() => mode = m}>{t('cp.' + m)}</button>{/each}
    </div>
    <div class="body">
      {#if mode === 'palette'}
        <div class="grid">{#each palette as c (c)}{@render swatch(c)}{/each}</div>
      {:else}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <div class="tone" role="application" tabindex="0" aria-label={t('cp.tone')} style:--h={`hsl(${tone[0]} 100% 50%)`} onpointerdown={drag} onpointermove={drag} onkeydown={nudge}>
          <i style:left="{tone[1] * 100}%" style:top="{(1 - tone[2]) * 100}%" style:background={now}></i>
        </div>
        <input class="hue" type="range" min="0" max="359" aria-label={t('cp.hue')} value={tone[0]} oninput={(e) => setTone([+e.currentTarget.value, tone[1], tone[2]])} />
      {/if}
    </div>
    <p class="head">{t('cp.recent')}</p>
    <div class="grid recent">
      {#each recent as c (c)}{@render swatch(c)}{/each}
      {#each { length: COLS - recent.length }}<span class="empty"></span>{/each}
    </div>
    <div class="foot">
      <button class="was" title={t('cp.before')} aria-label={t('cp.before')} disabled={sameHex(first, now)} onclick={() => apply(first)}><span style:background={first}></span><span style:background={now}></span></button>
      <label class="hex"><span>#</span><input type="text" maxlength="7" spellcheck="false" aria-label="HEX" bind:value={draft} onchange={typeHex} /></label>
      {#if ui.s?.platform === 'mac'}
        <button class="more" onclick={() => { if (onnative) { close(); onnative(); } else native?.click(); }}>{t('cp.system')}</button>
        <input bind:this={native} class="native" type="color" tabindex="-1" aria-hidden="true" value={now} oninput={(e) => apply(e.currentTarget.value)} />
      {/if}
    </div>
  </div>
{/if}

<style>
  .well.well.well.well { width: 44px; height: 28px; min-height: 28px; padding: 3px; flex: none; border: 1px solid var(--off); border-radius: 8px; background: var(--card); }
  .well.well.well.well:hover:not(:disabled) { border-color: var(--muted); background: var(--card); }
  .well span { display: block; width: 100%; height: 100%; border-radius: 4px; box-shadow: inset 0 0 0 1px var(--line); }
  .pick { position: fixed; z-index: 1000; width: 272px; padding: 12px; border: 1px solid var(--off); border-radius: 12px; background: var(--card); color: var(--ink); box-shadow: 0 8px 24px rgb(0 0 0 / .16); text-align: start; }
  .tabs { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; padding: 4px; border-radius: 12px; background: var(--seg); }
  .pick.pick.pick.pick .tabs button { min-height: 28px; border: 0; background: none; color: var(--text2); font-size: 12px; }
  .pick.pick.pick.pick .tabs button[aria-pressed=true] { background: var(--on); color: var(--ink); }
  .body { height: 148px; margin-top: 12px; }
  .grid { display: grid; grid-template-columns: repeat(8, 1fr); gap: 4px; }
  .pick.pick.pick.pick .sw, .empty { width: 100%; height: 26px; min-height: 0; padding: 0; border: 0; border-radius: 8px; }
  .pick.pick.pick.pick .sw { background: var(--c); box-shadow: inset 0 0 0 1px var(--line); }
  .pick.pick.pick.pick .sw:hover { background: var(--c); box-shadow: inset 0 0 0 2px var(--card), 0 0 0 1px var(--muted); }
  .pick.pick.pick.pick .sw.on { box-shadow: inset 0 0 0 2px var(--card), 0 0 0 2px var(--ink); }
  .empty { box-shadow: inset 0 0 0 1px var(--line); }
  .tone { position: relative; height: 112px; border-radius: 8px; background: linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, var(--h)); touch-action: none; }
  .tone i { position: absolute; width: 16px; height: 16px; margin: -8px; border: 2px solid #fff; border-radius: 8px; box-shadow: 0 0 0 1px rgb(0 0 0 / .4); pointer-events: none; }
  .pick.pick.pick .hue { display: block; appearance: none; width: 100%; height: 12px; margin: 16px 0 0; border-radius: 6px; background: linear-gradient(to right, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00); }
  .hue::-webkit-slider-thumb { appearance: none; width: 16px; height: 16px; border: 2px solid #fff; border-radius: 8px; background: transparent; box-shadow: 0 0 0 1px rgb(0 0 0 / .4); }
  .head { margin: 12px 0 4px; font-size: 12px; line-height: 16px; color: var(--muted); }
  .foot { display: flex; align-items: center; gap: 8px; margin-top: 12px; padding-top: 12px; border-top: 1px solid var(--line); }
  .pick.pick.pick.pick .was { display: flex; width: 56px; padding: 3px; opacity: 1; }
  .was span { flex: 1; height: 24px; }
  .was span:first-child { border-radius: 4px 0 0 4px; }
  .was span:last-child { border-radius: 0 4px 4px 0; }
  .hex { display: flex; align-items: center; gap: 4px; flex: 1; font-size: 12px; color: var(--muted); }
  .pick.pick.pick .hex input { flex: 1; width: 0; padding: 4px 8px; font-size: 12px; text-transform: uppercase; }
  .pick.pick.pick.pick .more { padding: 4px 8px; font-size: 12px; white-space: nowrap; }
  .native { position: absolute; width: 0; height: 0; opacity: 0; pointer-events: none; border: 0; padding: 0; }
</style>
