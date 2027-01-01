<script lang="ts">
  import { ui, t, tf, act, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  import InfoTip from '../../components/InfoTip.svelte';
  const s = $derived(ui.s!);
  import UpdateCommandDialog from '../../components/UpdateCommandDialog.svelte';
  const u = $derived(s.update);
  const status = $derived(
    u.state === 'checking' ? t('update.checking')
    : u.state === 'upToDate' ? t('update.upToDate')
    : u.state === 'available' ? tf('update.available', 'v' + (u.version ?? ''))
    : u.state === 'failed' ? t('update.failed') : '');
  // Windows Store판과 Homebrew가 있는 맥: 현재·최신 버전과 설치 상태.
  const managed = $derived(s.store ? s.platform === 'win' : !!u.brew);
  const available = $derived(u.state === 'available');
  const installing = $derived(u.download === 'downloading');
  // 최신 버전이 지금 설치된 버전과 같으면 받을 것이 없다(확인 전에는 눌러서 확인·설치할 수 있다).
  const current = $derived(!available && (u.state === 'upToDate' || u.latest === s.version));
  const latest = $derived(
    available ? (u.version ? 'v' + u.version : t('update.newVersion'))
    : u.latest ? 'v' + u.latest : t('update.latestUnknown'));
  const storeStatus = $derived(
    u.state === 'checking' ? t('update.checking')
    : u.state === 'upToDate' ? t('update.upToDate')
    : available ? t('update.availableNoVersion')
    : u.state === 'failed' ? t('update.failed') : '');
  const storeNote = $derived(
    u.blocked ? t('update.installBlocked')
    : u.download === 'failed' ? t(u.brew ? 'update.brewFail' : 'update.installFail')
    : u.download === 'done' ? t('update.installDone') : t(u.brew ? 'update.brewHint' : 'update.storeHint'));
  const dl = $derived(({ downloading: 'update.downloading', done: 'update.downloaded', failed: 'update.downloadFail' } as Record<string, string>)[u.download] ?? 'update.download');
  // macOS(GitHub판): Homebrew 업데이트 명령 복사 후 안내 팝업.
  let copyResult = $state<{ ok: boolean; command: string } | null>(null);
  async function copyCommand() {
    copyResult = (await act('copyUpdateCommand')) as { ok: boolean; command: string };
  }
</script>

<Section>
    {#if !s.store && !managed}

      <div class="row update">
        <strong>UsageMeter {tf('update.version', s.version)}</strong><InfoTip text={t('help.update')} />
        {#if status}<span class="caption update-status"><i class="status-dot" class:ok={u.state === 'upToDate'} class:warn={u.state === 'available'} class:danger={u.state === 'failed'}></i>{status}</span>{/if}
        <span class="grow"></span>
        <button disabled={u.state === 'checking'} onclick={() => act('checkUpdate')}>{t('update.check')}</button>
        <button class="primary" disabled={u.download === 'downloading'} onclick={() => act('download')}>{t(dl)}</button>
        <button onclick={() => act('openReleases')}>{t('update.openPage')}</button>
      </div>
      <div class="row hint" data-label={t('update.installHint')}>
        <span class="caption grow">{t('update.installHint')}</span>
      </div>
      <div class="auto"><Toggle label={t('update.auto')} help={t('help.updateAuto')} checked={!!s.main.autoCheckUpdate} onchange={(v) => set('main', { autoCheckUpdate: v })} /></div>
    {:else if managed}
      {#if s.store}<hr />{/if}
      <div class="ver">
        <span class="k">{t('update.current')}<InfoTip text={t(u.brew ? 'help.updateBrew' : 'help.updateStore')} /></span>
        <span class="v num">v{s.version}</span>
        <button disabled={u.state === 'checking' || installing} onclick={() => act('checkUpdate')}>{t('update.check')}</button>
        <span class="k">{t('update.latest')}</span>
        <span class="v"><span class="num" class:new={available}>{latest}</span>{#if storeStatus}<span class="caption">{storeStatus}</span>{/if}</span>
        <button class="primary" disabled={current || u.state === 'checking' || installing} onclick={() => act('installUpdate')}>{installing ? t('update.installing') : t('update.install')}</button>
      </div>
      <div class="opts">
        {#if u.brew}
          <Toggle label={t('update.autoInstall')} help={t('help.updateAutoBrew')} checked={!!s.main.autoBrewUpdate} onchange={(v) => set('main', { autoBrewUpdate: v })} />
        {:else}
          <Toggle label={t('update.autoInstall')} help={t('help.updateAutoInstall')} checked={s.main.autoInstallUpdate ?? true} onchange={(v) => set('main', { autoInstallUpdate: v })} />
        {/if}
        <Toggle label={t('update.notify')} help={t('help.updateNotify')} checked={!!s.main.autoCheckUpdate} onchange={(v) => set('main', { autoCheckUpdate: v })} />
        <span class="caption note" class:warn={u.download === 'failed' || u.blocked}>{storeNote}</span>
      </div>
      {#if u.brew}
        <div class="row">
          <button onclick={copyCommand}>{t('update.copyCommand')}</button>
          <button onclick={() => act('openReleases')}>{t('update.openPage')}</button>
        </div>
      {/if}
    {:else}
      <div class="row">UsageMeter {s.version}</div>
    {/if}

</Section>
{#if copyResult && s.platform === 'mac'}
  <UpdateCommandDialog command={copyResult.command} copied={copyResult.ok} onclose={() => (copyResult = null)} />
{/if}

<style>
  .update { flex-wrap:wrap; }
  .update strong { font-size:13px; }
  .hint { align-items:flex-start; }
  .hint .caption { flex:1 1 240px; }
  .ver { display:grid; grid-template-columns:max-content minmax(0,1fr) max-content; gap:12px; align-items:center; padding:12px 0; }
  .ver .v { display:flex; flex-wrap:wrap; gap:8px; }
  .opts { display:flex; flex-direction:column; }
  .note { padding:8px 0; }
</style>
