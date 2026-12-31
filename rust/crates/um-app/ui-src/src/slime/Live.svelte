<script lang="ts">
  import { onMount } from 'svelte';
  import { ui } from '../lib/api.svelte';
  import { holdPreview, flashPreview } from './session.svelte';
  // place를 주면 꼭 그 자리에, 없으면 설정 창을 덜 가리는 자리에 띄운다.
  let { place }: { place?: string } = $props();
  onMount(holdPreview);
  const shown = $derived(!!ui.s?.slime && ui.s.slime.mode !== 'line');
  // 사용량 숫자는 저절로 바뀌므로 넣지 않는다.
  // 여는 버튼은 열린 상자에 보이지 않으므로 따로 비교해, 바꾸면 버튼을 보여 준다.
  const split = (tap: boolean) => Object.entries(ui.s?.slime ?? {}).filter(([k]) => k.startsWith('tap') === tap);
  const button = $derived(JSON.stringify([split(true), ui.s?.slime?.open === 'click']));
  const look = $derived(JSON.stringify([split(false), place, ui.s?.lang, ui.s?.main.barFillMode, ui.s?.providers.map(p => [p.id, p.name, p.color])]));
  const views = $derived({ simple: JSON.stringify(ui.s?.slime?.simpleView), detail: JSON.stringify(ui.s?.slime?.detailView) });
  let last = '', lastButton = '', lastCorner = '', lastViews: typeof views | undefined;
  // 바꿀 때만 잠깐 보여 준다. 계속 열어 두는 방법은 두지 않는다.
  $effect(() => {
    const tap = !!lastButton && lastButton !== button && ui.s?.slime?.open !== 'off';
    const changed = !!last && last !== look;
    // 꼭짓점 모양은 꼭짓점에 띄워야 보인다.
    const corner = ui.s?.slime?.cshape ?? '';
    const at = lastCorner && lastCorner !== corner ? 'tr' : place;
    // 간단히·자세히의 배치를 바꾸면 그 보기로 띄운다.
    const view = lastViews && (['simple', 'detail'] as const).find(v => lastViews![v] !== views[v]);
    lastViews = views;
    last = look; lastButton = button; lastCorner = corner;
    if ((changed || tap) && shown && !ui.s?.slimeEdit) flashPreview(at ?? 't', !!at, tap, view);
  });
</script>
