<script lang="ts">
  // 메뉴바(트레이) 아이콘을 눌렀을 때 열리는 것.
  import { ui, t, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Segmented from '../../components/Segmented.svelte';
  import Row from '../../components/Row.svelte';
  const s = $derived(ui.s!);
  const does = ['menu', 'card', 'box'];
</script>

{#if s.slime}
<Section>
  <Row label={t('tray.left')}><Segmented label={t('tray.left')} value={s.slime.trayLeft} options={does.map(value => ({ value, label: t('tray.do.' + value) }))} onchange={(trayLeft) => set('slime', { trayLeft })} /></Row>
  <Row label={t('tray.right')} note={t('tray.doNote')}><Segmented label={t('tray.right')} value={s.slime.trayRight} options={does.map(value => ({ value, label: t('tray.do.' + value) }))} onchange={(trayRight) => set('slime', { trayRight })} /></Row>
  <Row label={t('tray.swap')} note={t('tray.swapNote')}><button class="btn" disabled={s.slime.trayLeft === s.slime.trayRight} onclick={() => set('slime', { trayLeft: s.slime!.trayRight, trayRight: s.slime!.trayLeft })}>{t('tray.swapDo')}</button></Row>
</Section>
{:else}
<Section title={t('tray.clickMode')} help={t('help.clickMode')}>
  <select aria-label={t('tray.clickMode')} value={s.main.trayClickMode ?? 'split'} onchange={(e) => set('main', { trayClickMode: e.currentTarget.value })}>
    {#each ['split', 'swapped', 'together'] as mode (mode)}<option value={mode}>{t('tray.' + mode)}</option>{/each}
  </select>
</Section>
{/if}
