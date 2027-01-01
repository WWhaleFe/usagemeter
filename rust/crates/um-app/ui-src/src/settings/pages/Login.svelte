<script lang="ts">
  // 서비스별 계정 상태와 로그인·이름·삭제 동작.
  import { ui, serviceIds, t, act, set } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Toggle from '../../components/Toggle.svelte';
  const s = $derived(ui.s!);
  const providers = $derived(s.providers);
  let editing = $state<string | null>(null);
  let label = $state('');
  /** 쉼표로 나눈 태그. 저장할 때 앱이 다듬는다(계정마다 다섯 개까지). */
  let tags = $state('');
  const used = $derived([...new Set(providers.flatMap((p) => p.tags))]);
  const split = (v: string) => v.split(',').map((x) => x.trim()).filter(Boolean);
  const toggle = (tag: string) => { const v = split(tags); tags = (v.includes(tag) ? v.filter((x) => x !== tag) : [...v, tag]).join(', '); };
  const keys = (e: KeyboardEvent, id: string) => { if (e.key === 'Enter' && !e.isComposing) save(id); if (e.key === 'Escape') editing = null; };
  let deleting = $state<string | null>(null);
  let adding = $state<string | null>(null);

  const serviceNames = $derived(s.serviceNames);
  // 처음 확인하기 전에는 마지막 값이 보이므로 끊긴 것처럼 알리지 않는다.
  const agyOk = $derived(s.agy === 'ok' || s.agy === 'unknown');
  const agyText = $derived(s.agy === 'off' ? 'acct.agyOff' : s.agy === 'failed' ? 'acct.agyFailed' : 'acct.agyMissing');
  const agyNote = $derived(agyOk ? 'acct.agyNote' : s.agy === 'off' ? 'acct.agyOffNote' : s.agy === 'failed' ? 'acct.agyRelogin' : 'acct.agyHow');
  function focus(input: HTMLInputElement) { input.focus(); }

  async function save(id: string) {
    await act('renameAccount', { id, label, tags: split(tags) });
    editing = null;
  }
  async function remove(id: string) {
    if (deleting !== id) { deleting = id; return; }
    await act('removeAccount', { id });
    deleting = null;
  }
  /** 켜지 못했으면(Windows 시작프로그램에서 꺼 둔 경우) 스위치를 다시 그려 실제 상태로 돌린다. */
  let startupKey = $state(0);
  async function autostart(on: boolean) {
    const r = await act('autostart', { enabled: on }) as { enabled: boolean };
    if (r.enabled !== on) startupKey++;
  }
  async function add(service: string) {
    adding = service;
    try { await act('addAccount', { service }); } finally { adding = null; }
  }
</script>

{#snippet agyButtons()}
  {#if s.agy === 'off'}<button onclick={() => act('checkAgy')}>{t('acct.agyConnect')}</button>
  {:else}
    {#if !agyOk}<button onclick={() => act('checkAgy')}>{t('acct.agyCheck')}</button>{/if}
    {#if s.agy !== 'missing'}<button onclick={() => act('disconnectAgy')}>{t('acct.agyDisconnect')}</button>{/if}
  {/if}
{/snippet}

<Section title={t('sec.loginOpts')}>
  <Toggle label={t('login.keep')} help={t('help.keepLogin')} checked={!!s.main.keepLoggedIn} onchange={(v) => set('main', { keepLoggedIn: v })} />
  {#key startupKey}<Toggle label={t('login.autostart')} help={t('help.autostart')} checked={s.autostart.enabled} disabled={!s.autostart.available} onchange={autostart} />{/key}
  {#if !s.autostart.available}<span class="caption">{t('login.autostartNote')}</span>{/if}
</Section>

<Section title={t('sec.accounts')} help={t('help.accounts')}>
  {#each serviceIds as service (service)}
    {@const accounts = providers.filter((p) => p.service === service)}
    <div class="service">
      {#if accounts.length > 1 || accounts.length === 1 && accounts[0].name !== serviceNames[service]}<div class="service-name">{serviceNames[service]}</div>{/if}
      {#each accounts as p (p.id)}
        <div class="account">
          <div class="row account-row">
            <span class="dot" class:on={service === 'antigravity' ? p.loggedIn && agyOk : p.loggedIn} aria-hidden="true"></span>
            {#if editing === p.id}
              <div class="edit">
                <label><span>{t('acct.nick')}</span><input use:focus bind:value={label} placeholder={serviceNames[service]} maxlength={40} onkeydown={(e) => keys(e, p.id)} /></label>
                <label><span>{t('acct.tags')}</span><input bind:value={tags} placeholder={t('acct.tagHint')} maxlength={120} onkeydown={(e) => keys(e, p.id)} /></label>
                {#if used.length}<div class="used"><span class="caption">{t('acct.tagUsed')}</span>{#each used as tag (tag)}<button class="tag" aria-pressed={split(tags).includes(tag)} onclick={() => toggle(tag)}>{tag}</button>{/each}</div>{/if}
                <div class="ends"><button onclick={() => editing = null}>{t('acct.cancel')}</button><button class="primary" onclick={() => save(p.id)}>{t('acct.save')}</button></div>
              </div>
            {:else}
              <span class="name">{p.name}</span>
              {#each p.tags as tag (tag)}<span class="tag">{tag}</span>{/each}
              <span class="caption">{service === 'antigravity' ? t(agyOk ? 'acct.agyVia' : agyText) : p.loggedIn ? t(p.unread ? 'acct.unread' : 'acct.loggedIn') : t('acct.loggedOut')}</span>
              {#if p.experimental}<span class="caption warn">{t('acct.experimental')}</span>{/if}
              <span class="grow"></span>
              {#if service === 'antigravity'}
                {@render agyButtons()}
              {:else}<button onclick={() => act(p.loggedIn ? 'logout' : 'login', { id: p.id })}>{t(p.loggedIn ? 'acct.logout' : 'acct.login')}</button>{/if}
              <button onclick={() => { editing = p.id; label = p.label; tags = p.tags.join(', '); deleting = null; }}>{t('acct.edit')}</button>
              {#if p.extra}
                <button class:warn={deleting === p.id} onclick={() => remove(p.id)}>{t(deleting === p.id ? 'acct.confirmRemove' : 'acct.remove')}</button>
                {#if deleting === p.id}<button onclick={() => deleting = null}>{t('acct.cancel')}</button>{/if}
              {/if}
            {/if}
          </div>
        </div>
      {/each}
      {#if service === 'antigravity' && !accounts.length}
        <div class="row account-row">
          <span class="dot" aria-hidden="true"></span>
          <span class="name">{serviceNames[service]}</span>
          <span class="caption">{t(agyText)}</span>
          <span class="grow"></span>
          {@render agyButtons()}
        </div>
      {/if}
      {#if service === 'antigravity'}<p class="caption experimental">{t(agyNote)}</p>{/if}
      {#if accounts.some((p) => p.experimental)}
        <p class="caption experimental">{t(`acct.${service}Experimental`)}</p>
      {/if}
      {#if service !== 'antigravity'}<button class="add" disabled={accounts.length >= 5 || adding === service} onclick={() => add(service)}>+ {t('acct.add')}</button>{/if}
    </div>
  {/each}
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
  .edit { flex: 1; display: flex; flex-direction: column; gap: 8px; }
  .edit label { display: grid; grid-template-columns: 56px 1fr; align-items: center; gap: 8px; font-size: 13px; }
  .used, .ends { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; padding-left: 64px; }
  .ends { justify-content: flex-end; }
  .tag { padding: 2px 8px; border-radius: 6px; background: var(--hover); font-size: 12px; line-height: 20px; font-weight: 500; }
  button.tag { min-height: 24px; }
  button.tag[aria-pressed="true"] { background: var(--ink); color: var(--card); }
  input { flex: 1; min-width: 120px; font: inherit; }
  :global(:root[data-skin="macos"]) .dot { width: 9px; height: 9px; }
  :global(:root[data-skin="macos"]) .name { font-size: 12px; }
</style>
