<script lang="ts">
  import { ui, shownProviders, t, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Live from '../../slime/Live.svelte';
  import Icon from '../../analytics/Icon.svelte';
  const s = $derived(ui.s!);
  const order = $derived<string[]>(shownProviders(s).map(p => p.id));
  function move(i: number, d: -1 | 1) {
    const next = [...order];
    [next[i], next[i + d]] = [next[i + d], next[i]];
    // 숨은 AI의 순서도 잃지 않게 뒤에 붙인다.
    set('main', { providerOrder: [...next, ...s.providers.map(p => p.id).filter(id => !next.includes(id))] });
  }
</script>
<Live />
<Section>
  {#each order as id, i (id)}
    <div class="row order-row">
      <span class="grow">{i + 1}. {s.providers.find((p) => p.id === id)?.name}</span>
      <button class="icon" aria-label={t('order.up')} title={t('order.up')} disabled={i === 0} onclick={() => move(i, -1)}><Icon name="chevron.up" size={10} /></button>
      <button class="icon" aria-label={t('order.down')} title={t('order.down')} disabled={i === order.length - 1} onclick={() => move(i, 1)}><Icon name="chevron.down" size={10} /></button>
    </div>
  {/each}
  <span class="caption">{t('order.desc')}</span>
</Section>
