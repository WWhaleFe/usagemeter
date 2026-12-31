<script lang="ts">
  // 그래프와 소진 예상 위젯이 함께 쓰는 기준.
  import { ui, set, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Row from '../components/Row.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Select from '../components/Select.svelte';
  import Live from './Live.svelte';
  const hours = [6, 12, 24, 168];
  const accountName = (id: string) => { const p = ui.s?.providers.find(p => p.id === id); return p?.label || p?.name || id; };
</script>
{#if ui.s?.slime}
  <Live />
  <Section>
    <Row label={t('sl.chartAi')} note={t('sl.chartAiNote')}>
      <Select label={t('sl.chartAi')} value={ui.s.slimeAis.includes(ui.s.slime.chartAi) ? ui.s.slime.chartAi : ''} options={[{ value: '', label: t('sl.chartAuto') }, ...ui.s.slimeAis.map(id => ({ value: id, label: accountName(id) }))]} onchange={(chartAi) => set('slime', { chartAi })} />
    </Row>
    <Row label={t('sl.chartRange')}>
      <Segmented label={t('sl.chartRange')} value={ui.s.slime.chartH} options={hours.map(value => ({ value, label: t('sl.chart' + value) }))} onchange={(chartH) => set('slime', { chartH })} />
    </Row>
  </Section>
{/if}
