<script lang="ts">
  // 서로 영향을 주는 설정. top이면 이 화면의 값이 쓰이지 않는 까닭을, 아니면 함께 정하는 설정을 보인다.
  import { ui, t } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Icon from '../analytics/Icon.svelte';
  import Field from '../slime/Field.svelte';
  import { useConfig } from '../slime/config.svelte';
  import { relatedTo, noticesFor } from './related';
  import LocalLogs from './LocalLogsSection.svelte';
  import type { Page } from './pages';
  let { id, pages, go, top = false }: { id: string; pages: Page[]; go: (page: Page, label?: string) => void; top?: boolean } = $props();
  const s = useConfig();
  const find = (id: string) => pages.find(p => p.id === id);
  const notices = $derived(top ? noticesFor(id, s.config) : []);
  // 토큰을 보이는 위젯은 로컬 기록을 읽어야 채워진다.
  const tokens = $derived(id === 'layout' && Object.values(ui.s?.slimeLayouts ?? {}).some(l => l.w.some((w: { t: string }) => ['tokens', 'tokenDays', 'models'].includes(w.t))));
  // 위에서 이미 보인 설정은 아래에서 되풀이하지 않는다.
  const shown = $derived(new Set(noticesFor(id, s.config).flatMap(n => n.keys)));
  const groups = $derived(top ? [] : relatedTo(id, s.config)
    .map(g => ({ page: find(g.page), rows: g.rows.filter(r => !shown.has(r.key!)), had: g.rows.length }))
    .filter(g => g.page && (g.rows.length || !g.had) && !(!g.had && shown.has('>' + g.page.id))));
</script>
{#snippet jump(page: Page, label = '')}
  <button class="jump" aria-label={t(page.title) + ' ' + t('rel.go')} onclick={() => go(page, label)}>{t('rel.go')}<Icon name="chevron.right" size={16} /></button>
{/snippet}
{#if ui.s?.slime}
  {#each notices as n (n.text)}
    <Section>
      <p class="why" role="note">{t(n.text)}</p>
      {#each n.groups as g (g.page)}
        {@const page = find(g.page)}
        {#each g.rows as row (row.key)}<Field {row} config={s.config} change={s.change} />{/each}
        {#if page}<div class="head"><span>{page.title === g.rows[0]?.label ? '' : t(page.title)}</span>{@render jump(page, g.rows[0] ? t(g.rows[0].label!) : '')}</div>{/if}
      {/each}
    </Section>
  {/each}
  {#if !top && tokens}<LocalLogs />{/if}
  {#if groups.length}
    <Section title={t('rel.title')} help={t('rel.note')}>
      {#each groups as g (g.page!.id)}
        <div class="group">
          <div class="head"><span>{t(g.page!.title)}{#if !g.rows.length && g.page!.desc}<small>{t(g.page!.desc)}</small>{/if}</span>{@render jump(g.page!, g.rows[0] ? t(g.rows[0].label!) : '')}</div>
          {#each g.rows as row (row.key)}<Field {row} config={s.config} change={s.change} />{/each}
        </div>
      {/each}
    </Section>
  {/if}
{/if}
<style>
  .why { margin: 0; padding: 12px 0; font-size: 13px; line-height: 20px; word-break: keep-all; }
  .group + .group { border-top: 1px solid var(--line); }
  .head { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 48px; color: var(--muted); font-size: 12px; font-weight: 500; word-break: keep-all; }
  small { display: block; font-size: 12px; line-height: 20px; font-weight: 400; }
  .head .jump.jump.jump { padding-right: 0; }
  .jump { display: inline-flex; align-items: center; gap: 4px; flex: none; border: 0; background: none; padding: 4px 0 4px 8px; color: var(--ink); font-size: 12px; font-weight: 500; }
  .jump:hover { text-decoration: underline; text-underline-offset: 4px; }
  .jump:focus-visible { outline: 2px solid var(--ink); outline-offset: 4px; }
</style>
