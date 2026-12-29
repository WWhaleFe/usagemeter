<script lang="ts">
  import { ui, t, act } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  const s = $derived(ui.s!);
</script>

  <Section title={t('sec.baseState')} help={t('help.baseState')}>
    <div class="row">
      <button onclick={() => act('defaultSave')}>{t('base.save')}</button>
      <button disabled={!s.hasDefault} onclick={() => act('defaultReset')}>{t('base.reset')}</button>

    </div>
  </Section>
