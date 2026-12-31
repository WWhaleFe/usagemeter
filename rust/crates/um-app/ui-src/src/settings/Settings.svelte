<script lang="ts">
  import { tick, untrack, onDestroy } from 'svelte';
  import { ui, t, tf, act } from '../lib/api.svelte';
  import { groups, pagesForState, initialPage, LAST_PAGE, type Page } from './pages';
  import Icon from '../analytics/Icon.svelte';
  import InfoTip from '../components/InfoTip.svelte';
  import Related from './Related.svelte';
  import { noticeFor } from './related';

  let { initialTab = '' }: { initialTab?: string } = $props();
  const s = $derived(ui.s!);
  const pages = $derived(pagesForState(s));
  let tab = $state('');
  let query = $state('');
  let selected = $state(0);
  let content: HTMLElement;
  let searchInput: HTMLInputElement;
  let highlightTimer: ReturnType<typeof setTimeout>;
  let lastHit: HTMLElement | undefined;
  let cancelFind: (() => void) | undefined;
  let navigation = 0;
  const current = $derived(pages.find(p => p.id === tab) ?? pages[0]);
  const group = $derived(groups.find(g => g.id === current.group)!);
  const alone = $derived(pages.filter(p => p.group === current.group).length === 1);
  // 메뉴로 돌아오면 그 안에서 마지막으로 본 화면을 연다.
  const seen: Record<string, string> = {};
  // 다른 화면의 설정으로 바로 갔을 때 돌아올 화면.
  let from = $state<{ page: Page; top: number }>();
  // 이 화면의 값이 쓰이지 않는 까닭. 제목 아래 정해진 자리에만 나와 아래 줄을 밀지 않는다.
  const notice = $derived(s.slime || current.id === 'items' ? noticeFor(current.id, s.slime ?? {}) : undefined);
  // 펼친 메뉴는 창을 닫아도 기억한다.
  const OPEN = 'settings.open';
  let open = $state<string[]>((localStorage.getItem(OPEN) ?? '').split(','));
  function toggle(id: string, on = !open.includes(id)) {
    open = on ? [...new Set([...open, id])] : open.filter(x => x !== id);
    localStorage.setItem(OPEN, open.join(','));
  }
  const results = $derived.by(() => {
    const q = query.trim().toLocaleLowerCase();
    if (!q) return [];
    return pages.flatMap(page => {
      const keys = [...new Set([page.title, ...page.find])];
      return keys.filter(key => (t(key) + ' ' + t(page.title)).toLocaleLowerCase().includes(q))
        .map(key => ({ page, key, label: t(key) }));
    });
  });

  $effect(() => {
    const hashTab = initialTab;
    tab = untrack(() => initialPage(hashTab, s, pages));
  });
  $effect(() => { seen[current.group] = current.id; localStorage.setItem(LAST_PAGE, current.id); });
  // 밖에서 바로 연 화면도 왼쪽 목록에서 보이게 펼친다.
  $effect(() => { const id = current.group; if (!alone) untrack(() => toggle(id, true)); });
  $effect(() => { query; selected = 0; });
  function openGroup(id: string) {
    const inside = pages.filter(p => p.group === id);
    if (group.id === id && inside.length > 1) return toggle(id);
    go(inside.find(p => p.id === seen[id]) ?? inside[0]);
  }
  const place = (page: Page) => { const g = t(groups.find(g => g.id === page.group)!.title), p = t(page.title); return g === p ? g : g + ' > ' + p; };
  onDestroy(() => { clearTimeout(highlightTimer); cancelFind?.(); });

  async function findRow(label: string): Promise<HTMLElement | undefined> {
    const find = () => [...content.querySelectorAll<HTMLElement>('[data-label]')].find(el => el.dataset.label === label);
    const row = find();
    if (row) return row;
    return new Promise(resolve => {
      const finish = (found?: HTMLElement) => {
        observer.disconnect(); clearTimeout(timeout); cancelFind = undefined; resolve(found);
      };
      const observer = new MutationObserver(() => { const found = find(); if (found) finish(found); });
      const timeout = setTimeout(() => finish(), 2000);
      cancelFind = () => finish();
      observer.observe(content, { childList:true, subtree:true });
    });
  }

  function jump(page: Page, label = '') { const here = { page: current, top: content.scrollTop }; void go(page, label); from = here; }
  async function back() { const { page, top } = from!; await go(page); content.scrollTop = top; }
  async function go(page: Page, label = '') {
    from = undefined;
    const request = ++navigation;
    clearTimeout(highlightTimer);
    cancelFind?.();
    lastHit?.classList.remove('hit');
    tab = page.id;
    query = '';
    await tick();
    const row = label && label !== t(page.title) ? await findRow(label) : undefined;
    if (request !== navigation || tab !== page.id) return;
    if (row) {
      const fold = row.closest('details');
      if (fold) fold.open = true;
      row.scrollIntoView({ block: 'center', behavior: 'instant' });
      row.classList.add('hit');
      lastHit = row;
      highlightTimer = setTimeout(() => row.classList.remove('hit'), 1800);
    } else content.scrollTop = 0;
    content.focus({ preventScroll: true });
  }
  function searchKey(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === 'Escape') { query = ''; searchInput.focus(); }
    if (!results.length) return;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      selected = (selected + (event.key === 'ArrowDown' ? 1 : -1) + results.length) % results.length;
      document.getElementById('setting-result-' + selected)?.scrollIntoView({ block: 'nearest' });
    }
    if (event.key === 'Enter') { event.preventDefault(); const hit = results[selected]; if (hit) go(hit.page, hit.label); }
  }
</script>

<div class="st">
  <aside class="side" aria-label={t('window.settings')}>
    <input bind:this={searchInput} type="search" role="combobox" aria-label={t('set.find')} placeholder={t('set.find')}
      aria-expanded={!!query.trim()} aria-controls="setting-results" aria-autocomplete="list"
      aria-activedescendant={query.trim() && results[selected] ? 'setting-result-' + selected : undefined}
      bind:value={query} onkeydown={searchKey} />
    {#if query.trim()}
      <div id="setting-results" role="listbox" aria-label={t('set.find')}>
        {#each results as result, i (result.page.id + ':' + result.key)}
          <button id={'setting-result-' + i} class="nav res" class:on={i === selected} role="option" aria-selected={i === selected}
            tabindex="-1" onclick={() => go(result.page, result.label)}>
            <span>{result.label}<small>{place(result.page)}</small></span>
          </button>
        {:else}<p class="no-results" role="status">{t('set.noResults')}</p>{/each}
      </div>
    {:else}
      <nav aria-label={t('window.settings')}>
        {#each groups.filter(g => pages.some(p => p.group === g.id)) as g (g.id)}
          {@const inside = pages.filter(p => p.group === g.id)}
          {@const shown = inside.length > 1 && open.includes(g.id)}
          <div class="grp">
            <!-- 펼쳤을 때는 하위 화면에 선택 표시를 둔다. -->
            <button class="nav top" class:now={group.id === g.id} class:on={group.id === g.id && !shown} aria-current={group.id === g.id && !shown ? 'page' : undefined} onclick={() => openGroup(g.id)}><Icon name={g.icon} size={16} />{t(g.title)}</button>
            {#if inside.length > 1}
              <button class="fold-nav" class:shown aria-expanded={shown} aria-label={t(g.title) + ' ' + t(shown ? 'set.collapse' : 'set.expand')} title={t(shown ? 'set.collapse' : 'set.expand')} onclick={() => toggle(g.id)}><Icon name="chevron.down" size={16} /></button>
            {/if}
          </div>
          {#if shown}
            {#each inside as page (page.id)}
              <button class="nav sub" class:on={current.id === page.id} aria-current={current.id === page.id ? 'page' : undefined} onclick={() => go(page)}>{t(page.title)}</button>
            {/each}
          {/if}
        {/each}
      </nav>
    {/if}
    <div class="sidebar-status">
      <button class="nav top" onclick={() => act('openAnalytics')}><Icon name="chart.bar.xaxis" size={16} />{t('set.analytics')}</button>
      <span>UsageMeter {s.version}</span>
      {#if s.update.state === 'available'}
        <button onclick={() => { const about = pages.find(p => p.id === 'about'); if (about) go(about); }}>
          <i class="status-dot warn"></i>{tf('update.available', s.update.version ? 'v' + s.update.version : '')}
        </button>
      {/if}
    </div>
  </aside>
  <main class="page" bind:this={content} tabindex="-1" aria-label={t(current.title)}>
    {#if from}<button class="back" onclick={back}><Icon name="chevron.left" size={16} />{tf('rel.back', t(from.page.title))}</button>{/if}
    {#if !alone}<p class="crumb">{t(group.title)}</p>{/if}
    <h1>{t(current.title)}{#if current.help}<InfoTip text={t(current.help)} />{/if}</h1>
    {#if current.desc}
      <div class="sub" class:notice={!!notice}>
        <p role={notice ? 'note' : undefined}>{t(notice?.text ?? current.desc)}</p>
        {#if notice?.fix}<button onclick={notice.fix.run}>{t(notice.fix.label)}</button>
        {:else if notice?.row}<button onclick={() => { const { row } = notice; void go(current, t(row!)); }}>{t('rel.change')}</button>
        {:else if notice?.page}<button onclick={() => jump(pages.find(p => p.id === notice.page)!)}>{t('rel.go')}</button>{/if}
      </div>
    {/if}
    {#key current.id}
      <current.component {...current.props} />
      <Related id={current.id} {pages} go={jump} />
    {/key}
  </main>
</div>
<style>
  .back { display: inline-flex; align-items: center; gap: 4px; margin: 0 0 12px -4px; padding: 4px 8px 4px 0; border: 0; background: none; color: var(--ink); font-size: 12px; font-weight: 500; }
  .back:hover { text-decoration: underline; text-underline-offset: 4px; }
  .back:focus-visible { outline: 2px solid var(--ink); outline-offset: 4px; }
</style>
