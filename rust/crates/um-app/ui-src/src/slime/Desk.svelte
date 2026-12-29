<script lang="ts">
  // 바탕화면 위젯은 macOS가 배치를 맡는다. 여기서는 올리는 방법만 알린다.
  import { t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
</script>
<Section title={t('desk.how')}>
  <ol data-label={t('desk.how')}>
    <li>{t('desk.step1')}</li>
    <li>{t('desk.step2')}</li>
    <li>{t('desk.step3')}</li>
  </ol>
</Section>
<Section title={t('desk.pick')}>
  <p data-label={t('desk.pick')}>{t('desk.pickNote')}</p>
  <p class="more">{t('desk.where')}</p>
</Section>
<style>
  ol { margin: 0; padding: 12px 0 12px 20px; }
  li, p { font-size: 13px; line-height: 20px; }
  li + li { margin-top: 8px; }
  p { margin: 0; padding: 12px 0 0; }
  .more { padding: 4px 0 12px; font-size: 12px; color: var(--muted); }
</style>
