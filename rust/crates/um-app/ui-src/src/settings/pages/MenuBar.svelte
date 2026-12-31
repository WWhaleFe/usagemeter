<script lang="ts">
  // 메뉴바 아이콘·호버·클릭 동작과 드롭다운 정보. 모두 전역(main).
  import { ui, settingsProviders, t, tf, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  import Segmented from '../../components/Segmented.svelte';
  import Row from '../../components/Row.svelte';
  import CardView from '../CardView.svelte';
  const s = $derived(ui.s!);
  const m = $derived(s.main);
  const providers = $derived(settingsProviders(s));
  const percentIDs = $derived<string[]>(m.menuBarPercentIDs ?? []);
  const does = ['menu', 'card', 'box'];
  function member<T>(list: T[], v: T, on: boolean): T[] {
    return on ? (list.includes(v) ? list : [...list, v]) : list.filter((x) => x !== v);
  }
</script>

<Section title={t('sec.menuIcon')} help={t('help.menuIcon')}>
  <div class="row" data-label={t('disp.iconBaseAI')}>
    <label class="grow" for="icon-ai">{t('disp.iconBaseAI')}</label>
    <select id="icon-ai" value={m.menuBarIconID ?? s.providers[0]?.id} onchange={(e) => set('main', { menuBarIconID: e.currentTarget.value })}>
      {#each providers as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
    </select>
  </div>
  <span class="caption">{t('disp.iconDesc')}</span>
  {#if s.slime}
  <Toggle label={t('menuHover.enable')} help={t('help.menuHover')} note={t('tray.infoNote')} checked={s.slime.trayHover} onchange={(trayHover) => set('slime', { trayHover })} />
  {:else}
  <Toggle label={t('menuHover.enable')} help={t('help.menuHover')} checked={m.menuBarHoverInfoEnabled ?? true} onchange={(v) => set('main', { menuBarHoverInfoEnabled: v })} />
  <span class="caption">{t('menuHover.enableDesc')}</span>
  {/if}
</Section>

{#if s.slime}
<Section title={t('tray.clickMode')}>
  <Row label={t('tray.left')}><Segmented label={t('tray.left')} value={s.slime.trayLeft} options={does.map(value => ({ value, label: t('tray.do.' + value) }))} onchange={(trayLeft) => set('slime', { trayLeft })} /></Row>
  <Row label={t('tray.right')} note={t('tray.doNote')}><Segmented label={t('tray.right')} value={s.slime.trayRight} options={does.map(value => ({ value, label: t('tray.do.' + value) }))} onchange={(trayRight) => set('slime', { trayRight })} /></Row>
  <Row label={t('tray.swap')} note={t('tray.swapNote')}><button class="btn" disabled={s.slime.trayLeft === s.slime.trayRight} onclick={() => set('slime', { trayLeft: s.slime!.trayRight, trayRight: s.slime!.trayLeft })}>{t('tray.swapDo')}</button></Row>
  <Toggle label={t('tray.info')} note={s.platform === 'mac' ? t('card.menuNote') : undefined} checked={s.slime.trayInfo} onchange={(trayInfo) => set('slime', { trayInfo })} />
</Section>
{:else}
<Section title={t('tray.clickMode')} help={t('help.clickMode')}>
  <select aria-label={t('tray.clickMode')} value={m.trayClickMode ?? 'split'} onchange={(e) => set('main', { trayClickMode: e.currentTarget.value })}>
    {#each ['split', 'swapped', 'together'] as mode (mode)}<option value={mode}>{t('tray.' + mode)}</option>{/each}
  </select>
</Section>
{/if}

{#if s.platform === 'mac'}
<Section title={t('sec.menuPercent')} help={t('help.menuPercent')}>
  <div class="checks">
    {#each providers as p (p.id)}
      <label data-label={tf('disp.showPercent', p.name)}><input type="checkbox" checked={percentIDs.includes(p.id)} onchange={(e) => set('main', { menuBarPercentIDs: member(percentIDs, p.id, e.currentTarget.checked) })} />{p.name}</label>
    {/each}
  </div>
  <span class="caption">{t('disp.percentDesc')}</span>
</Section>
{/if}

<CardView />
