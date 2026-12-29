<script lang="ts">
  import { ui, t, act, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Live from '../../slime/Live.svelte';
  import Row from '../../components/Row.svelte';
  import Segmented from '../../components/Segmented.svelte';
  const s = $derived(ui.s!);
  const m = $derived(s.main);
  const langs = [{ value: 'ko', label: '한국어' }, { value: 'en', label: 'English' }, { value: 'ja', label: '日本語' }];
  const appearances = $derived(['system', 'light', 'dark'].map(value => ({ value, label: t('appearance.' + value) })));
</script>


<Live quiet />
<Section>
  <Row label={t('lang.title')} help={t('help.lang')}><Segmented label={t('lang.title')} options={langs} value={s.lang} onchange={(v) => act('lang', { code: v })} /></Row>
  <Row label={t('appearance.title')} help={t('help.appearance')}><Segmented label={t('appearance.title')} options={appearances} value={m.appearance ?? 'system'} onchange={(v) => set('main', { appearance: v })} /></Row>
  {#if s.slime}<Row label={t('set.visible')}><Segmented label={t('set.visible')} options={['box', 'both', 'line'].map(value => ({ value, label: t('set.mode.' + value) }))} value={s.slime.mode} onchange={(mode) => set('slime', { mode })} /></Row>{/if}
  <Row label={t('set.fill')} note={t('set.fillNote')}><Segmented label={t('set.fill')} options={[{ value: 'remaining', label: t('sl.106') }, { value: 'used', label: t('sl.107') }]} value={m.barFillMode ?? 'remaining'} onchange={(v) => set('main', { barFillMode: v })} /></Row>
  <Row label={t('menu.analytics')}><button onclick={() => act('openAnalytics')}>{t('set.openWindow')}</button></Row>
</Section>
