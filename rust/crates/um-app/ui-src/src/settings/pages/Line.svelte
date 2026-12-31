<script lang="ts">
  // 선 탭(Swift SettingsView.swift:462-510): 두께·투명도·트랙(편집 중인 화면), 시작 시 숨김(전역),
  // 페이드(화면), 겹침 분할(화면), AI별 선 표시(전역).
  import { ui, settingsProviders, t, act, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  import Slider from '../../components/Slider.svelte';
  const s = $derived(ui.s!);
  const providers = $derived(settingsProviders(s));
  const b = $derived(s.border);
  const hiddenIDs = $derived<string[]>(s.main.borderHiddenIDs ?? []);
</script>

<Section><Toggle label={t('line.hide')} note={t('line.hideNote')} checked={s.hideOverlay} onchange={(on) => act('hideOverlay', { on })} /></Section>
<Section title={t('sec.line')} help={t('help.line')}>
  <Slider label={t('line.thickness')} help={t('help.thickness')} value={b.thickness ?? 2} min={1} max={15} step={0.5} unit="pt" onchange={(v) => set('border', { thickness: v })} />
  <Slider label={t('line.opacity')} help={t('help.opacity')} value={(1 - (b.lineOpacity ?? 1)) * 100} min={0} max={100} unit="%" onchange={(v) => set('border', { lineOpacity: 1 - v / 100 })} />
  <Toggle label={t('line.track')} help={t('help.track')} checked={b.showTrack ?? true} onchange={(v) => set('border', { showTrack: v })} />
  <Toggle label={t('line.hideOnLaunch')} help={t('help.hideOnLaunch')} checked={!!s.main.hideOverlayOnLaunch} disabled={s.slime?.mode === 'box'} onchange={(v) => set('main', { hideOverlayOnLaunch: v })} />
  <Toggle label={t('line.fade')} help={t('help.fade')} checked={b.fadeEnabled ?? true} onchange={(v) => set('border', { fadeEnabled: v })} />
  <Slider label={t('line.fadeLen')} value={(b.fadeFraction ?? 0.012) * 100} min={0} max={20} unit="%" disabled={!b.fadeEnabled} onchange={(v) => set('border', { fadeFraction: v / 100 })} />
</Section>

<Section title={t('sec.overlap')} help={t('help.overlap')}>
  <span class="caption">{t('overlap.shortestDesc')}</span>
  <Toggle label={t('lay.splitOverlap')} help={t('help.splitOverlap')} checked={!!b.splitOverlapLines} onchange={(v) => set('border', { splitOverlapLines: v })} />
  <span class="caption">{t('overlap.splitDesc')}</span>
</Section>

<Section title={t('line.perAi')} help={t('help.showBorder')}>
  <div class="checks">
    {#each providers as p (p.id)}
      <label data-label={p.name}><input type="checkbox" checked={!hiddenIDs.includes(p.id)} onchange={(e) => set('main', { borderHiddenIDs: e.currentTarget.checked ? hiddenIDs.filter((id) => id !== p.id) : [...hiddenIDs, p.id] })} />{p.name}</label>
    {/each}
  </div>
</Section>
