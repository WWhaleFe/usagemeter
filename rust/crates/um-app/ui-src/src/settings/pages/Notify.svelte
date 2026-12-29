<script lang="ts">
  import { ui, t, tn, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  const s = $derived(ui.s!);
  const m = $derived(s.main);
  const thresholds = $derived<number[]>(m.notifyThresholds ?? [75, 90, 95]);
  const notifyOn = $derived(m.notifyEnabled ?? false);
  const member = <T,>(list: T[], v: T, on: boolean): T[] => on ? (list.includes(v) ? list : [...list, v]) : list.filter(x => x !== v);
</script>

<Section>
  <Toggle label={t('notify.enable')} checked={notifyOn} onchange={(v) => set('main', { notifyEnabled: v })} />
  <div class="checks" class:off={!notifyOn}>
    {#each [75, 90, 95] as th (th)}
      <label class="chk"><input type="checkbox" checked={thresholds.includes(th)} disabled={!notifyOn} onchange={(ev) => set('main', { notifyThresholds: member(thresholds, th, ev.currentTarget.checked).sort((a, b) => a - b) })} />{tn('notify.thFmt', th)}</label>
    {/each}
  </div>
  <span class="caption">{t('notify.desc')}</span>
</Section>



<style> .checks { display:flex; flex-wrap:wrap; gap:16px; padding:12px 0; } .chk { display:flex; align-items:center; gap:8px; } .off { opacity:.45; } </style>
