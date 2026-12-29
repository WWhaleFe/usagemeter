<script lang="ts">
  // 서비스별 계정 상태와 로그인·이름·삭제 동작.
  import { ui, settingsProviders, serviceIds, t, act, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  const s = $derived(ui.s!);
  const providers = $derived(settingsProviders(s));
  let editing = $state<string | null>(null);
  let label = $state('');
  let deleting = $state<string | null>(null);
  let adding = $state<string | null>(null);

  const serviceNames: Record<string, string> = { claude: 'Claude', gemini: 'Gemini', codex: 'Codex', grok: 'Grok' };
  function focus(input: HTMLInputElement) { input.focus(); }

  async function save(id: string) {
    await act('renameAccount', { id, label });
    editing = null;
  }
  async function remove(id: string) {
    if (deleting !== id) { deleting = id; return; }
    await act('removeAccount', { id });
    deleting = null;
  }
  async function add(service: string) {
    adding = service;
    try { await act('addAccount', { service }); } finally { adding = null; }
  }
</script>

<Section title={t('sec.accounts')} help={t('help.accounts')}>
  {#each serviceIds as service (service)}
    {@const accounts = providers.filter((p) => p.service === service)}
    <div class="service">
      {#if accounts.length !== 1 || accounts[0].name !== serviceNames[service]}<div class="service-name">{serviceNames[service]}</div>{/if}
      {#each accounts as p (p.id)}
        <div class="account">
          <div class="row account-row">
            <span class="dot" class:on={p.loggedIn} aria-hidden="true"></span>
            {#if editing === p.id}
              <input use:focus aria-label={t('acct.rename')} bind:value={label} maxlength={40}
                onkeydown={(e) => { if (e.key === 'Enter' && !e.isComposing) save(p.id); if (e.key === 'Escape') editing = null; }} />
              <button onclick={() => save(p.id)}>{t('acct.save')}</button>
              <button onclick={() => editing = null}>{t('acct.cancel')}</button>
            {:else}
              <span class="name">{p.name}</span>
              <span class="caption">{p.loggedIn ? t('acct.loggedIn') : t('acct.loggedOut')}</span>
              {#if p.experimental}<span class="caption warn">{t('acct.experimental')}</span>{/if}
              <span class="grow"></span>
              <button onclick={() => act(p.loggedIn ? 'logout' : 'login', { id: p.id })}>{t(p.loggedIn ? 'acct.logout' : 'acct.login')}</button>
              <button onclick={() => { editing = p.id; label = p.label; deleting = null; }}>{t('acct.rename')}</button>
              {#if p.extra}
                <button class:warn={deleting === p.id} onclick={() => remove(p.id)}>{t(deleting === p.id ? 'acct.confirmRemove' : 'acct.remove')}</button>
                {#if deleting === p.id}<button onclick={() => deleting = null}>{t('acct.cancel')}</button>{/if}
              {/if}
            {/if}
          </div>
        </div>
      {/each}
      {#if accounts.some((p) => p.experimental)}
        <p class="caption experimental">{t(service === 'grok' ? 'acct.grokExperimental' : 'acct.geminiExperimental')}</p>
      {/if}
      <button class="add" disabled={accounts.length >= 5 || adding === service} onclick={() => add(service)}>+ {t('acct.add')}</button>
    </div>
  {/each}
</Section>

<Section title={t('sec.loginOpts')}>
  <Toggle label={t('login.keep')} help={t('help.keepLogin')} checked={!!s.main.keepLoggedIn} onchange={(v) => set('main', { keepLoggedIn: v })} />
  <Toggle label={t('login.autostart')} help={t('help.autostart')} checked={s.autostart.enabled} disabled={!s.autostart.available} onchange={(v) => act('autostart', { enabled: v })} />
  {#if !s.autostart.available}<span class="caption">{t('login.autostartNote')}</span>{/if}
</Section>

<style>
  .service:last-child { margin-bottom: 16px; }
  .service + .service { margin-top: 16px; padding-top: 12px; border-top: 1px solid var(--surface-stroke); }
  .service-name { font-size: 12px; font-weight: 600; margin-bottom: 8px; }
  .account-row { gap: 8px; flex-wrap: wrap; min-height: 36px; }
  /* macOS 스킨의 .row 최소 높이(20px)가 위 36px를 덮어 줄끼리 붙으므로 줄 사이를 따로 띄운다. */
  .account + .account { margin-top: 8px; }
  .dot { width: 8px; height: 8px; flex: none; border-radius: 50%; background: var(--fg3); }
  .dot.on { background: var(--ok); }
  .name { font-weight: 600; overflow-wrap: anywhere; }
  .caption { font-size: 12px; }
  .experimental { margin: 8px 0; line-height: 1.5; }
  .add { margin-top: 8px; }
  input { flex: 1; min-width: 120px; font: inherit; }
  :global(:root[data-skin="macos"]) .dot { width: 9px; height: 9px; }
  :global(:root[data-skin="macos"]) .name { font-size: 12px; }
</style>
