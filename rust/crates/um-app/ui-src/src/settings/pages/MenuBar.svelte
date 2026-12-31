<script lang="ts">
  // 메뉴바 아이콘에 보일 AI와 %. 모두 전역(main).
  import { ui, settingsProviders, t, tf, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  const s = $derived(ui.s!);
  const m = $derived(s.main);
  const providers = $derived(settingsProviders(s));
  const percentIDs = $derived<string[]>(m.menuBarPercentIDs ?? []);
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
</Section>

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
