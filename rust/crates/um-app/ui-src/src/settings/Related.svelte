<script lang="ts">
  // 서로 영향을 주는 설정. 다른 화면에 있는 것도 여기서 바로 바꾸고, 이름 아래에 어느 화면에 있는지 알린다.
  import { ui, t, tf } from '../lib/api.svelte';
  import Section from '../components/Section.svelte';
  import Row from '../components/Row.svelte';
  import Icon from '../analytics/Icon.svelte';
  import Field from '../slime/Field.svelte';
  import { useConfig } from '../slime/config.svelte';
  import { relatedTo } from './related';
  import LocalLogs from './LocalLogsSection.svelte';
  import type { Page } from './pages';
  let { id, pages, go }: { id: string; pages: Page[]; go: (page: Page, label?: string) => void } = $props();
  const s = useConfig();
  const find = (id: string) => pages.find(p => p.id === id);
  // 토큰을 보이는 위젯은 로컬 기록을 읽어야 채워진다.
  const tokens = $derived(id === 'layout' && Object.values(ui.s?.slimeLayouts ?? {}).some(l => l.w.some((w: { t: string }) => ['tokens', 'tokenDays', 'models'].includes(w.t))));
  const list = $derived(relatedTo(id, s.config).flatMap(r => { const page = find(r.page); return page ? [{ ...r, page }] : []; }));
</script>
{#if ui.s?.slime}
  {#if list.length}
    <Section title={t('rel.title')} help={t('rel.note')}>
      {#each list as r (r.page.id + r.row?.key)}
        {#if r.row}
          <Field row={r.row} config={s.config} change={s.change} off={r.off}>
            {#snippet more()}<button class="jump" onclick={(e) => { e.preventDefault(); go(r.page, t(r.row!.label!)); }}>{tf('rel.more', t(r.page.title))}<Icon name="chevron.right" size={12} /></button>{/snippet}
          </Field>
        {:else}
          <Row label={t(r.page.title)} note={r.page.desc ? t(r.page.desc) : ''}><button onclick={() => go(r.page)}>{t('rel.go')}</button></Row>
        {/if}
      {/each}
    </Section>
  {/if}
  {#if tokens}<LocalLogs />{/if}
{/if}
<style>
  .jump.jump.jump.jump { display: flex; align-items: center; gap: 4px; width: fit-content; min-height: 20px; padding: 0; border: 0; background: none; color: var(--muted); font-size: 12px; line-height: 20px; font-weight: 400; }
  .jump.jump.jump.jump:hover { background: none; color: var(--ink); text-decoration: underline; text-underline-offset: 4px; }
</style>
