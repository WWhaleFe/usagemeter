<script lang="ts">
  import { ui, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Live from './Live.svelte';
  import Special from './Special.svelte';
  import Presets from './Presets.svelte';
  import Field from './Field.svelte';
  import { lay, pageData } from './data';
  import { preview } from './session.svelte';
  import { device, useConfig } from './config.svelte';
  let { id, cards = '', cardsTitle = '' }: { id: string; cards?: string; cardsTitle?: string } = $props();
  const s = useConfig();
  // Windows의 작업 표시줄은 위에 두면 메뉴바처럼, 다른 변에 두면 Dock처럼 다룬다.
  const sections = $derived(pageData.find(p => p.id === id)!.sections.map(x => ({
    title: x.title, rows: lay(id, x.rows.filter(r => !(device() === 'win' && r.special === (ui.s?.dockSide === 'top' ? 'dockPs' : 'menuPs'))), s.config, device())
  })).filter(x => x.rows.length));
  const bare = ['formPs', 'cornerPs', 'menuPs', 'dockPs', 'matPs', 'ringPv', 'tapPs'];
</script>
{#if ui.s?.slime}
  <div class="slime-page">
    <Live place={id === 'bars' || id === 'place' && s.config.tapAt !== 'spot' && s.config.posMode !== 'spot' ? preview.place : undefined} />
    {#if cards}<Presets group={cards} title={t(cardsTitle)} />{/if}
    {#each sections as section}
      <Section title={t(section.title)} bare={section.rows.some(o => bare.includes(o.row.special ?? ''))}>
        <!-- 자리를 나눠 쓰는 줄은 값이 달라 새로 그린다. -->
        {#each section.rows as { row, off } (row.key ?? row.special)}
          {#if row.special}<Special kind={row.special} config={s.config} change={s.change} {off} />
          {:else}<Field {row} config={s.config} change={s.change} {off} />{/if}
        {/each}
      </Section>
    {/each}
  </div>
{/if}
<style>
  .slime-page { word-break: keep-all; font-size: 13px; }
</style>
