<script lang="ts">
  import { ui, t, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Row from '../../components/Row.svelte';
  import Segmented from '../../components/Segmented.svelte';
  import Toggle from '../../components/Toggle.svelte';
  import Slider from '../../components/Slider.svelte';
  import InfoTip from '../../components/InfoTip.svelte';
  const s = $derived(ui.s!);
  const m = $derived(s.main);
  // 솟는 상자를 쓰는 동안 선 위의 예전 정보 카드는 뜨지 않는다.
  const boxed = $derived(!!s.slime && s.slime.mode !== 'line');
  const hoverOn = $derived(!boxed && (m.hoverInfoEnabled ?? true));
  // 상자와 정보 창은 내용이 같아 하나만 쓴다. 정보 창을 고르면 상자는 꺼지고 선만 남는다.
  async function way(v: 'box' | 'card') {
    if (v === 'card') await set('main', { hoverInfoEnabled: true });
    await set('slime', { mode: v === 'card' ? 'line' : 'both' });
  }
  const edges = $derived<string[]>(m.hoverEdges ?? ['top', 'right', 'bottom', 'left']);
  const corners = $derived<string[]>(m.hoverCorners ?? []);
  const follow = $derived(m.hoverFollowLayout ?? true);
  const edgeKeys = ['top', 'right', 'bottom', 'left'];
  const cornerKeys = ['topLeft', 'topRight', 'bottomLeft', 'bottomRight'];
  const member = <T,>(list: T[], v: T, on: boolean): T[] => on ? (list.includes(v) ? list : [...list, v]) : list.filter(x => x !== v);
</script>

{#if s.slime}
<Section>
  <Row label={t('hover.way')} note={t(boxed ? 'hover.wayBoxNote' : 'hover.wayCardNote')}><Segmented label={t('hover.way')} options={['box', 'card'].map(value => ({ value, label: t('hover.way.' + value) }))} value={boxed ? 'box' : 'card'} onchange={way} /></Row>
  {#if !boxed}
    <Row label={t('hover.view')} note={t('hover.viewNote')}><Segmented label={t('hover.view')} options={['glance', 'detail', 'simple'].map(value => ({ value, label: t('slime.' + value) }))} value={s.slime.cardView} onchange={(cardView) => set('slime', { cardView })} /></Row>
  {/if}
</Section>
{/if}
<Section>
  <Toggle label={t('hover.enable')} note={boxed ? t('card.oldNote') : ''} checked={hoverOn} disabled={boxed} onchange={(v) => set('main', { hoverInfoEnabled: v })} />
  <span class="caption">{t('hover.enableDesc')}</span>
  <Toggle label={t('hover.emphasis')} help={t('help.hoverEmphasis')} checked={m.hoverEmphasisEnabled ?? true} disabled={!hoverOn} onchange={(v) => set('main', { hoverEmphasisEnabled: v })} />
  <Toggle label={t('hover.textEmphasis')} help={t('help.hoverTextEmphasis')} checked={m.hoverTextEmphasis ?? true} disabled={!hoverOn} onchange={(v) => set('main', { hoverTextEmphasis: v })} />
  {#if s.slime && !boxed && s.platform === 'mac'}
    <Toggle label={t('sl.hotAway')} note={t('sl.hotAwayNote')} checked={s.slime.hotAway} disabled={!hoverOn} onchange={(hotAway) => set('slime', { hotAway })} />
  {/if}
  <!-- 배치 탭의 같은 옵션과 한 설정(main.hoverFollowLayout)을 함께 쓴다. -->
  <Toggle label={t('lay.hoverFollowLayout')} help={t('help.hoverFollowLayout')} checked={follow} disabled={!hoverOn} onchange={(v) => set('main', { hoverFollowLayout: v })} />
  <fieldset class="grp" disabled={!hoverOn || follow}>
    {#if follow}<span class="caption note">{t('hoverArea.followingLayout')}</span>{/if}
    <legend data-label={t('hoverArea.edges')}>{t('hoverArea.edges')}<InfoTip text={t('help.hoverEdges')} /></legend>
    <div class="checks">
      {#each edgeKeys as e (e)}
        <label class="chk" data-label={t('edge.' + e)}><input type="checkbox" checked={edges.includes(e)} onchange={(ev) => set('main', { hoverEdges: member(edges, e, ev.currentTarget.checked) })} />{t('edge.' + e)}</label>
      {/each}
      {#if s.platform === 'mac'}
      <label class="chk" data-label={t('hoverArea.menuLine')}><input type="checkbox" checked={m.hoverMenuLine ?? false} onchange={(ev) => set('main', { hoverMenuLine: ev.currentTarget.checked })} />{t('hoverArea.menuLine')}</label>
      {/if}
      <label class="chk" data-label={t('hoverArea.dockLine')}><input type="checkbox" checked={m.hoverDockLine ?? false} onchange={(ev) => set('main', { hoverDockLine: ev.currentTarget.checked })} />{t('hoverArea.dockLine')}</label>
    </div>
    <legend data-label={t('hoverArea.corners')}>{t('hoverArea.corners')}<InfoTip text={t('help.hoverCorners')} /></legend>
    <div class="checks">
      {#each cornerKeys as c (c)}
        <label class="chk" data-label={t('corner.' + c)}><input type="checkbox" checked={corners.includes(c)} onchange={(ev) => set('main', { hoverCorners: member(corners, c, ev.currentTarget.checked) })} />{t('corner.' + c)}</label>
      {/each}
    </div>
    <Slider label={t('hoverArea.cornerSize')} value={m.hoverCornerSize ?? 80} min={20} max={300} step={5} disabled={!hoverOn || follow || corners.length === 0} onchange={(v) => set('main', { hoverCornerSize: v })} />
    <span class="caption">{t('hoverArea.desc')}</span>
  </fieldset>

</Section>

<style>
  .checks { display:flex; flex-wrap:wrap; gap:8px 16px; padding:8px 0; }
  .chk { display:inline-flex; align-items:center; gap:8px; min-height:32px; }
  .grp { border:0; padding:0; margin:0; min-width:0; }
  .grp:disabled { opacity:.45; }
  legend { font-size:13px; font-weight:500; padding:8px 0; }
</style>
