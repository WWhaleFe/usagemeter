<script lang="ts">
  import { onMount } from 'svelte';
  import { ui, set, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Row from '../components/Row.svelte';
  import { labels } from './labels';
  import { holdPreview, flashPreview } from './session.svelte';
  // place를 주면 꼭 그 자리에, 없으면 설정 창을 덜 가리는 자리에 띄운다. quiet면 안내 줄을 내지 않는다.
  let { place, quiet = false }: { place?: string; quiet?: boolean } = $props();
  const text = (s: string) => t(labels[s]);
  onMount(holdPreview);
  const shown = $derived(!!ui.s?.slime && ui.s.slime.mode !== 'line');
  // 사용량 숫자는 저절로 바뀌므로 넣지 않는다.
  // 여는 버튼은 열린 상자에 보이지 않으므로 따로 비교해, 바꾸면 버튼을 보여 준다.
  const split = (tap: boolean) => Object.entries(ui.s?.slime ?? {}).filter(([k]) => k.startsWith('tap') === tap);
  const button = $derived(JSON.stringify([split(true), ui.s?.slime?.open === 'click']));
  const look = $derived(JSON.stringify([split(false), place, ui.s?.lang, ui.s?.main.barFillMode, ui.s?.providers.map(p => [p.id, p.name, p.color])]));
  let last = '', lastButton = '';
  // 바꿀 때만 잠깐 보여 준다. 계속 열어 두는 방법은 두지 않는다.
  $effect(() => {
    const tap = !!lastButton && lastButton !== button && ui.s?.slime?.open !== 'off';
    const changed = !!last && last !== look;
    last = look; lastButton = button;
    if ((changed || tap) && shown && !ui.s?.slimeEdit) flashPreview(place ?? 't', !!place, tap);
  });
</script>
{#if !quiet && ui.s?.slime?.mode === 'line'}
  <Section>
    <Row label={text('선만 보이는 상태라 상자가 나오지 않습니다')}>
      <button class="btn" onclick={() => set('slime', { mode: 'both' })}>{text('둘 다 보이기')}</button>
    </Row>
  </Section>
{/if}
