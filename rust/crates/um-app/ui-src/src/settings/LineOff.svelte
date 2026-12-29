<script lang="ts">
  // 상자만 보이는 동안 선 설정 화면에서 그 사실을 알린다.
  import { ui, t, set } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Row from '../components/Row.svelte';
</script>
{#if ui.s?.slime?.mode === 'box'}
  <Section><Row label={t('line.off')}><button onclick={() => set('slime', { mode: 'both' })}>{t('sl.288')}</button></Row></Section>
{/if}
