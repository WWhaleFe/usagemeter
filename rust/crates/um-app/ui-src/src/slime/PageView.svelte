<script lang="ts">
  import { ui, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Live from './Live.svelte';
  import Special from './Special.svelte';
  import Presets from './Presets.svelte';
  import Field from './Field.svelte';
  import LineCard from '../settings/pages/Hover.svelte';
  import { pageData, usable, type SettingRow } from './data';
  import { preview } from './session.svelte';
  import { device, useConfig } from './config.svelte';
  let { id, cards = '', cardsTitle = '' }: { id: string; cards?: string; cardsTitle?: string } = $props();
  const s = useConfig();
  const sections = $derived(pageData.find(p => p.id === id)!.sections);
  const visible = (r: SettingRow) => {
    // Windows의 작업 표시줄은 위에 두면 메뉴바처럼, 다른 변에 두면 Dock처럼 다룬다.
    if (device() === 'win' && r.special === (ui.s?.dockSide === 'top' ? 'dockPs' : 'menuPs')) return false;
    if (!usable(id, r, s.config, device())) return false;
    if (r.special === 'swatch') return s.config.mainColor && s.config.ringColor === 'one';
    return true;
  };
</script>
{#if ui.s?.slime}
  <div class="slime-page">
    <Live quiet={id === 'open'} place={id === 'bars' || id === 'place' && s.config.tapAt !== 'spot' && s.config.posMode !== 'spot' ? preview.place : undefined} />
    {#if cards}<Presets group={cards} title={t(cardsTitle)} />{/if}
    {#each sections as section}
      {@const rows = section.rows.filter(visible)}
      {#if rows.length}
        <Section title={t(section.title)} bare={rows.some(r => !!r.special && ['formPs','cornerPs','menuPs','dockPs','matPs','ringPv','tapPs'].includes(r.special))}>
          {#each rows as row}
            {#if row.special}<Special kind={row.special} config={s.config} change={s.change} />
            {:else}<Field {row} config={s.config} change={s.change} />{/if}
          {/each}
        </Section>
      {/if}
    {/each}
    {#if id === 'open' && s.config.mode === 'line' && ui.s.main.hoverInfoEnabled !== false}<LineCard />{/if}
  </div>
{/if}
<style>
  .slime-page { word-break: keep-all; font-size: 13px; }
</style>
