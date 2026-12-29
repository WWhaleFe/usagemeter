<script lang="ts">
  import { ui, t, act } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  import InfoTip from '../../components/InfoTip.svelte';
  import LineOff from '../LineOff.svelte';
  // pick: 고칠 화면만 고른다(화면이 하나면 감춘다).
  let { pick = false }: { pick?: boolean } = $props();
  const s = $derived(ui.s!);
  const editing = $derived(s.editing ?? s.displays.find((d) => d.main)?.id ?? '');
  const edDisp = $derived(s.displays.find((d) => d.id === editing));
  // 모니터 이름(Windows는 EDID 이름). 이름을 모르면 내장/일반 디스플레이로 부른다.
  const nameOf = (d: (typeof s.displays)[number]) => d.name || t(d.builtin ? 'display.builtin' : 'display.unnamed');
  // 목록 번호 = "식별하기"가 각 모니터에 띄우는 번호.
  function label(d: (typeof s.displays)[number]) {
    return `${s.displays.indexOf(d) + 1}. ${nameOf(d)}` + (d.primary ? ` - ${t('display.primary')}` : '');
  }
  const identify = () => act('identifyDisplays', { labels: Object.fromEntries(s.displays.map((d) => [d.id, nameOf(d) + (d.primary ? ` - ${t('display.primary')}` : '')])) });
</script>

  <LineOff />
  {#if s.displays.length > (pick ? 1 : 0)}
    <Section title={t('sec.displays')} help={t('help.displays')}>
      <div class="row" data-label={t('display.editing')}>
        <span class="grow">{t('display.editing')}</span>
        <select aria-label={t('display.editing')} value={editing} onchange={(e) => act('selectDisplay', { id: e.currentTarget.value })}>
          {#each s.displays as d (d.id)}<option value={d.id}>{label(d)}</option>{/each}
        </select>
        <button onclick={identify} data-label={t('display.identify')}>{t('display.identify')}</button><InfoTip text={t('help.identify')} />
      </div>
      {#if !pick}
      {#if edDisp}<Toggle label={t('display.show')} help={t('help.displayShow')} checked={edDisp.enabled} onchange={(v) => act('displayEnabled', { id: edDisp.id, enabled: v })} />{/if}
      <div class="row" data-label={t('display.desc')}><span class="caption grow">{t('display.desc')}</span><button title={t('display.copyToOthersHelp')} onclick={() => act('copyToOthers')}>{t('display.copyToOthers')}</button><InfoTip text={t('help.copyToOthers')} /></div>
      {/if}
    </Section>
  {/if}
