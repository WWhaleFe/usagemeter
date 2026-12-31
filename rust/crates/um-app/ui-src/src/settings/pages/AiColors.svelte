<script lang="ts">
  // AI 대표색(전역). 테두리 선, 메뉴바, 분석이 함께 쓴다. 상자에서 따로 고른 색이 있으면 상자만 그 색이다.
  import { ui, settingsProviders, t, tf, set, act, fromHex } from '../../lib/api.svelte';
  import Section from '../../components/Section.svelte';
  import Live from '../../slime/Live.svelte';
  import ColorPicker from '../../components/ColorPicker.svelte';
  const s = $derived(ui.s!);
  const providers = $derived(settingsProviders(s));
  const colors = $derived((s.main.providerColors ?? {}) as Record<string, number[]>);
  // 화면의 값도 바로 바꿔, 저장이 돌아오기 전에 다른 색을 골라도 앞의 색이 남는다.
  function setColor(id: string, hex: string, alpha = 1) {
    s.main.providerColors = { ...colors, [id]: [...fromHex(hex).slice(0, 3), alpha] };
    set('main', { providerColors: $state.snapshot(s.main.providerColors) });
  }
  // 같은 색으로 볼 범위: 채널마다 0.02 이내(Swift :500).
  const near = (a: string, b: string) => {
    const x = fromHex(a), y = fromHex(b);
    return x.slice(0, 3).every((v, i) => Math.abs(v - y[i]) < 0.02);
  };
</script>


<Live />
<Section>
  {#each providers as p (p.id)}
    <div class="row" data-label={tf('color.lineColor', p.name)}>
      <span class="name">{p.name}</span>
      <ColorPicker label={tf('color.lineColor', p.name)} value={p.color} alpha={colors[p.id]?.[3]} onpick={(h) => setColor(p.id, h, colors[p.id]?.[3])} onnative={() => act('pickColor', { id: p.id })} />
      <span class="swatches">
        {#each s.brandColors as c (c.name)}
          <button class="sw" class:on={near(p.color, c.hex)} style:background={c.hex} title={c.name} aria-label={c.name} onclick={() => setColor(p.id, c.hex)}></button>
        {/each}
      </span>
    </div>
  {/each}
</Section>

<style>
  .name { flex:1 1 120px; font-weight:500; }
  .swatches { display:inline-flex; flex-wrap:wrap; gap:8px; }
  .sw { width:24px; height:24px; min-height:24px; padding:0; border:1px solid var(--line); border-radius:12px; }
  .sw.on { outline:2px solid var(--ink); outline-offset:2px; }
</style>
