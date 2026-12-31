<script lang="ts">
  // 설정 한 줄. 제자리 화면과 "함께 정하는 설정"이 같은 줄을 쓴다.
  import { ui, set, t } from '../lib/api.svelte';
  import Row from '../components/Row.svelte';
  import Toggle from '../components/Toggle.svelte';
  import Slider from '../components/Slider.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Select from '../components/Select.svelte';
  import type { SettingRow } from './data';
  import type { Config } from './art';
  import { labels } from './labels';
  import { preview } from './session.svelte';
  let { row, config, change }: { row: SettingRow; config: Config; change: (patch: Config, delayed?: boolean) => void } = $props();
  const options = $derived((row.options || []).map(([value,label]) => ({value,label:t(label)})));
  // 선 옆 정보 창은 상자를 끄고 선만 남기는 방법이라 mode에 저장한다. 상자로 돌아오면 앞서 보이던 것을 되살린다.
  let back = 'both';
  const value = (key: string) => key === 'barFillMode' ? ui.s?.main.barFillMode ?? 'remaining'
    : key === 'open' && config.mode === 'line' ? (ui.s?.main.hoverInfoEnabled === false ? 'off' : 'card') : config[key];
  function update(key: string, v: any, delayed = false) {
    if (key === 'barFillMode') return void set('main', { barFillMode: v });
    if (key === 'open' && v === 'card') {
      if (config.mode !== 'line') back = config.mode;
      void set('main', { hoverInfoEnabled: true });
      return change({ mode: 'line' });
    }
    if (key === 'open' && config.mode === 'line') return change({ mode: back, open: v });
    if (key === 'corner') preview.place = 'tr';
    change({[key]:v},delayed);
  }
</script>
{#if row.type === 'sw'}
  <Toggle label={t(row.label!)} help={t(row.help || '')} note={row.key === 'delOn' && ui.s?.platform !== 'win' ? t(labels['입력 모니터링 권한이 있을 때만 동작합니다']) : undefined} checked={value(row.key!)} onchange={(v) => update(row.key!,v)} />
{:else if row.type === 'rng'}
  <Slider label={t(row.label!)} help={t(row.help || '')} value={value(row.key!) / (row.options![4] ?? 1)} min={row.options![0]} max={row.key === 'thSub' ? 100 : row.options![1]} step={row.options![2]} unit={t(row.options![3])} onchange={(v) => update(row.key!,v * (row.options![4] ?? 1),true)} />
{:else if row.type === 'col'}
  <Row label={t(row.label!)} help={t(row.help || '')}>
    <div class="colors">{#each row.options || [] as [key,label]}<label><input type="color" value={value(key)} aria-label={t(label)} oninput={(e) => update(key,e.currentTarget.value,true)} />{row.options!.length > 1 ? t(label) : ''}</label>{/each}</div>
  </Row>
{:else}
  <Row label={t(row.label!)} help={t(row.help || '')} note={row.key === 'hotkey' && ui.s?.hotkeyTaken ? t('sl.hotTaken') : undefined}>
    {#if row.type === 'seg'}<Segmented label={t(row.label!)} {options} value={value(row.key!)} onchange={(v) => update(row.key!,v)} />
    {:else if row.type === 'sel'}<Select {options} value={value(row.key!)} label={t(row.label!)} onchange={(v) => update(row.key!,v)} />{/if}
  </Row>
{/if}
<style>
  .colors { display: flex; align-items: center; gap: 8px 12px; flex-wrap: wrap; }
  .colors label { display: flex; align-items: center; gap: 8px; font-size: 13px; }
  input[type=color] { width: 32px; height: 24px; padding: 0; border: 1px solid var(--line); border-radius: 4px; background: none; }
  input:focus-visible { outline: 2px solid var(--ink); outline-offset: 4px; }
</style>
