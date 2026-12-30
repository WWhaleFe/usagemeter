<script lang="ts">
  import { onDestroy } from 'svelte';
  import { ui, set, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Row from '../components/Row.svelte';
  import Toggle from '../components/Toggle.svelte';
  import Slider from '../components/Slider.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Select from '../components/Select.svelte';
  import Live from './Live.svelte';
  import Special from './Special.svelte';
  import Presets from './Presets.svelte';
  import { pageData, conditions, type SettingRow } from './data';
  import { labels } from './labels';
  import { defaults } from './defaults';
  import { preview } from './session.svelte';
  import { mergedColors, type Config } from './art';
  let { id, cards = '', cardsTitle = '' }: { id: string; cards?: string; cardsTitle?: string } = $props();
  let drafts = $state<Config>({});
  let pending: Config = {};
  let timer: ReturnType<typeof setTimeout> | undefined;
  const sections = $derived(pageData.find(p => p.id === id)!.sections);
  const config = $derived({ ...defaults, ...ui.s?.slime, ...drafts, aiColors: mergedColors(ui.s?.providers || [], ({ ...ui.s?.slime, ...drafts } as Config).aiColors) });
  const win = $derived(ui.s?.platform === 'win');
  const device = $derived(win ? 'win' : ui.s?.displays.some(d => d.notch) ? 'notch' : 'mac');
  $effect(() => {
    const saved = ui.s?.slime as Config | null;
    if (!saved) return;
    for (const key of Object.keys(drafts)) if (JSON.stringify(saved[key]) === JSON.stringify(drafts[key])) delete drafts[key];
  });
  function flush() {
    clearTimeout(timer); timer = undefined;
    if (!Object.keys(pending).length) return;
    const patch = pending; pending = {};
    void set('slime',patch);
  }
  function change(patch: Config, delayed = false) {
    Object.assign(drafts,patch);
    if (delayed) {
      Object.assign(pending,patch);
      if (!timer) timer = setTimeout(flush,60);
    } else { flush(); void set('slime',patch); }
  }
  onDestroy(flush);
  const visible = (r: SettingRow) => {
    if (r.special === 'device' || r.special === 'info' || r.special === 'hub') return false;
    if (r.key?.startsWith('isl')) return false;
    // Windows의 작업 표시줄은 위에 두면 메뉴바처럼, 다른 변에 두면 Dock처럼 다룬다.
    if (win && r.special === (ui.s?.dockSide === 'top' ? 'dockPs' : 'menuPs')) return false;
    if (r.condition !== undefined && !conditions[r.condition](config,device)) return false;
    if (r.special === 'swatch') return config.mainColor && config.ringColor === 'one';
    return true;
  };
  const options = (r: SettingRow) => (r.options || []).map(([value,label]) => ({value,label:t(label)}));
  function value(key: string) { return (config as Config)[key]; }
  function update(key: string, v: any, delayed = false) {
    if (key === 'corner') preview.place = 'tr';
    change({[key]:v},delayed);
  }
</script>
{#if ui.s?.slime}
  <div class="slime-page">
    <Live place={['place', 'bars'].includes(id) ? preview.place : undefined} />
    {#if cards}<Presets group={cards} title={t(cardsTitle)} />{/if}
    {#each sections as section}
      {@const rows = section.rows.filter(visible)}
      {#if rows.length}
        <Section title={t(section.title)} bare={rows.some(r => !!r.special && ['formPs','cornerPs','menuPs','dockPs','matPs','ringPv'].includes(r.special))}>
          {#each rows as row}
            {#if row.special}
              <Special kind={row.special} {config} {change} />
            {:else if row.type === 'sw'}
              <Toggle label={t(row.label!)} help={t(row.help || '')} note={row.key === 'delOn' && !win ? t(labels['입력 모니터링 권한이 있을 때만 동작합니다']) : undefined} checked={value(row.key!)} onchange={(v) => update(row.key!,v)} />
            {:else if row.type === 'rng'}
              <Slider label={t(row.label!)} help={t(row.help || '')} value={value(row.key!) / (row.options![4] ?? 1)} min={row.options![0]} max={row.key === 'thSub' ? 100 : row.options![1]} step={row.options![2]} unit={t(row.options![3])} onchange={(v) => update(row.key!,v * (row.options![4] ?? 1),true)} />
            {:else if row.type === 'col'}
              <Row label={t(row.label!)} help={t(row.help || '')}>
                <div class="colors">{#each row.options || [] as [key,label]}<label><input type="color" value={value(key)} aria-label={t(label)} oninput={(e) => update(key,e.currentTarget.value,true)} />{t(label)}</label>{/each}</div>
              </Row>
            {:else}
              <Row label={t(row.label!)} help={t(row.help || '')}>
                {#if row.type === 'seg'}<Segmented label={t(row.label!)} options={options(row)} value={value(row.key!)} onchange={(v) => update(row.key!,v)} />
                {:else if row.type === 'sel'}<Select options={options(row)} value={value(row.key!)} label={t(row.label!)} onchange={(v) => update(row.key!,v)} />{/if}
              </Row>
            {/if}
          {/each}
        </Section>
      {/if}
    {/each}
  </div>
{/if}
<style>
  .slime-page { word-break: keep-all; font-size: 13px; }
  .colors { display: flex; align-items: center; gap: 8px 12px; flex-wrap: wrap; }
  .colors label { display: flex; align-items: center; gap: 8px; font-size: 13px; }
  input[type=color] { width: 32px; height: 24px; padding: 0; border: 1px solid var(--line); border-radius: 4px; background: none; }
  input:focus-visible { outline: 2px solid var(--ink); outline-offset: 4px; }
</style>
