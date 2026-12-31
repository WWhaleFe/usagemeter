<script lang="ts">
  // 메뉴바(트레이) 아이콘의 정보 카드: 언제 나오고 무엇을 보일지.
  import { ui, t, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  import CardView from '../CardView.svelte';
  const s = $derived(ui.s!);
</script>

<Section>
  {#if s.slime}
  <Toggle label={t('menuHover.enable')} help={t('help.menuHover')} note={t('tray.infoNote')} checked={s.slime.trayHover} onchange={(trayHover) => set('slime', { trayHover })} />
  <Toggle label={t('tray.info')} note={s.platform === 'mac' ? t('card.menuNote') : undefined} checked={s.slime.trayInfo} onchange={(trayInfo) => set('slime', { trayInfo })} />
  {:else}
  <Toggle label={t('menuHover.enable')} help={t('help.menuHover')} checked={s.main.menuBarHoverInfoEnabled ?? true} onchange={(v) => set('main', { menuBarHoverInfoEnabled: v })} />
  <span class="caption">{t('menuHover.enableDesc')}</span>
  {/if}
</Section>
<CardView />
