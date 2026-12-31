<script lang="ts">
  // macOS는 Swift의 SF Symbol 이름별 도형, Windows는 기존 선 아이콘을 사용한다.
  import { ui } from '../lib/api.svelte';
  import { systemSymbol } from '../lib/symbols';
  let { name, size = 14 }: { name: string; size?: number } = $props();
  const P: Record<string, string> = {
    send: 'M3 11 21 3l-8 18-2-8z M11 13 21 3',
    copy: 'M8 8h12v13H8z M16 8V3H3v13h5',
    check: 'm4 12 5 5L20 6',
    link: 'm10 14 4-4 M8 16l-1 1a4 4 0 0 1-6-6l4-4a4 4 0 0 1 6 0 M16 8l1-1a4 4 0 0 1 6 6l-4 4a4 4 0 0 1-6 0',
    bars: 'M5 20V11M12 20V4M19 20v-6',
    bars2: 'M4 20v-6M9 20V8M14 20v-9M19 20V4',
    pie: 'M12 3a9 9 0 1 0 9 9h-9z M15 3.5A9 9 0 0 1 20.5 9H15z',
    clock: 'M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z M12 7v5l3.5 2',
    line: 'M3 5l5 7 4-3 9 10',
    gauge: 'M4 17a9 9 0 1 1 16 0 M12 14l4-5',
    grid: 'M4 4h4v4H4z M10 4h4v4h-4z M16 4h4v4h-4z M4 10h4v4H4z M10 10h4v4h-4z M16 10h4v4h-4z M4 16h4v4H4z M10 16h4v4h-4z M16 16h4v4h-4z',
    table: 'M4 5h16v14H4z M4 10h16 M10 5v14',
    info: 'M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z M12 11v5 M12 8v.01',
    warn: 'M12 4l9 16H3z M12 10v4 M12 17v.01',
    cal: 'M4 6h16v14H4z M4 10h16 M8 3v4 M16 3v4',
    octagon: 'M8 3h8l5 5v8l-5 5H8l-5-5V8z M12 8v5 M12 16v.01',
    gear: 'M12 9a3 3 0 1 0 0 6a3 3 0 0 0 0-6z M10.37 5.19L10.55 2.31L13.45 2.31L13.63 5.19L15.66 6.03L17.83 4.12L19.88 6.17L17.97 8.34L18.81 10.37L21.69 10.55L21.69 13.45L18.81 13.63L17.97 15.66L19.88 17.83L17.83 19.88L15.66 17.97L13.63 18.81L13.45 21.69L10.55 21.69L10.37 18.81L8.34 17.97L6.17 19.88L4.12 17.83L6.03 15.66L5.19 13.63L2.31 13.45L2.31 10.55L5.19 10.37L6.03 8.34L4.12 6.17L6.17 4.12L8.34 6.03z',
    doc: 'M6 3h9l4 4v14H6z M9 17v-3 M12 17v-6 M15 17v-4',
    export: 'M12 15V3 M7 8l5-5 5 5 M5 12v8h14v-8',
    folder: 'M3 6h6l2 2h10v11H3z',
    // 설정 창 왼쪽 메뉴의 묶음.
    'rectangle.topthird.inset.filled': 'M3 5h18v14H3z M8 5v4h8V5 M8 7h8',
    rectangle: 'M3 5h18v14H3z',
    person: 'M12 4a4 4 0 1 0 0 8a4 4 0 0 0 0-8z M4 20a8 6 0 0 1 16 0z',
    'menubar.rectangle': 'M3 5h18v14H3z M3 9h18',
    paintpalette: 'M12 3a9 9 0 1 0 0 18c1.5 0 2-1 1.5-2.2-.6-1.4.3-2.8 2-2.8H18a3 3 0 0 0 3-3c0-5.5-4-10-9-10z M7.5 12v.01 M9.5 7.5v.01 M14.5 7.5v.01',
    paintbrush: 'M20 4 10.5 13.5 M12.5 15.5 21 5.5 M9 13a4 4 0 0 0-4 4c0 1.5-1 2.5-2 3 3 1.5 8 1 9-3a3.5 3.5 0 0 0-3-4z',
    'cursorarrow.click': 'M10 10l10 4-4.5 1.5L14 20z M8 3v3 M3 8h3 M4.5 4.5l2 2',
    'square.grid.2x2': 'M4 4h6v6H4z M14 4h6v6h-6z M4 14h6v6H4z M14 14h6v6h-6z',
    tray: 'M3 13l3-8h12l3 8v6H3z M3 13h5l1.5 3h5L16 13h5',
  };
  const MAC_NAMES: Record<string, string> = {
    send: 'paperplane.fill', copy: 'doc.on.doc', check: 'checkmark', link: 'link',
    bars: 'chart.bar.fill', bars2: 'chart.bar', pie: 'chart.pie', clock: 'clock',
    line: 'chart.line.downtrend.xyaxis', grid: 'square.grid.3x3.fill', table: 'tablecells',
    gauge: 'gauge.with.needle', info: 'info.circle', warn: 'exclamationmark.triangle', cal: 'calendar',
    octagon: 'exclamationmark.octagon', gear: 'gearshape', doc: 'chart.bar.doc.horizontal',
    export: 'square.and.arrow.up', folder: 'folder',
  };
  const symbol = $derived(MAC_NAMES[name] ?? name);
  const fallback = $derived(P[name] ?? P[Object.keys(MAC_NAMES).find((k) => MAC_NAMES[k] === name) ?? ''] ?? ({
    'chart.bar.xaxis': P.bars, 'clock.fill': P.clock,
    'chevron.up': 'm6 15 6-6 6 6', 'chevron.down': 'm6 9 6 6 6-6', 'chevron.right': 'm9 6 6 6-6 6', 'chevron.left': 'm15 6-6 6 6 6',
  } as Record<string, string>)[name] ?? P.info);
  let mask = $state<string | null>(null);
  $effect(() => {
    const mac = ui.s?.platform === 'mac';
    const requestedSymbol = symbol;
    const requestedSize = size;
    let active = true;
    mask = null;
    if (mac) systemSymbol(requestedSymbol, requestedSize).then((data) => { if (active) mask = data; });
    return () => { active = false; };
  });

</script>

{#if ui.s?.platform === 'mac' && mask}
  <span class="symbol" style:width="{size}px" style:height="{size}px" style:mask-image={`url("${mask}")`} aria-hidden="true"></span>
{:else}
  <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={fallback} /></svg>
{/if}

<style>
  svg, .symbol { flex: none; }
  .symbol { display: inline-block; background: currentColor; mask-size: contain; mask-position: center; mask-repeat: no-repeat; }
</style>
