<script lang="ts">
  import { ui, t } from '../lib/api.svelte';
  import Row from '../components/Row.svelte';
  import Cards from './Cards.svelte';
  import Screens from './Screens.svelte';
  import { choices } from './choices';
  import { labels } from './labels';
  import { examples, ring, ringPlan, type Config } from './art';
  import { device } from './config.svelte';
  import { preview } from './session.svelte';
  let { kind, config, change }: { kind: string; config: Config; change: (patch: Config, delayed?: boolean) => void } = $props();
  const text = (s: string) => t(labels[s]);
  const swatches = ['#ffffff','#4ab4b7','#4a82e8','#409332','#f4b854','#ee6c75','#dab2f4'];
  const cornerChoices = [
    { value: 'bend', name: labels['ㄱ자로 꺾기'], desc: labels['가로와 세로에 함께 걸치고, 마우스를 따라 꺾이는 곳이 바뀝니다'], path: 'M0 0H122Q114 0 114 8V22Q114 30 106 30H38Q30 30 30 38V64Q30 72 22 72H8Q0 72 0 80Z', points: [[15,15],[39,15],[63,15],[87,15],[15,39],[15,58]] },
    { value: 'rect', name: labels['사각형'], desc: labels['위·아래 상자와 똑같은 배치로 꼭짓점에 붙습니다'], path: 'M0 0H112Q104 0 104 8V46Q104 54 96 54H8Q0 54 0 62Z', points: [[15,15],[39,15],[63,15],[87,15],[15,39],[39,39],[63,39],[87,39]] }
  ].map(o => ({ ...o, art: `<svg viewBox="0 0 280 80" preserveAspectRatio="xMinYMin slice"><path d="${o.path}" fill="#000"/>${o.points.map(([x,y]) => `<circle cx="${x}" cy="${y}" r="7" fill="none" stroke="#fff" stroke-width="3"/>`).join('')}</svg>` }));
  const formItems = $derived([
    { value: 'slime', name: 'sl.formSlime', desc: 'sl.formSlimeNote', path: 'M10 0Q18 0 18 8V44Q18 56 30 56H98Q110 56 110 44V8Q110 0 118 0Z', y: 7 },
    { value: 'float', name: 'sl.formFloat', desc: 'sl.formFloatNote', path: 'M30 12H98Q110 12 110 24V56Q110 68 98 68H30Q18 68 18 56V24Q18 12 30 12Z', y: 19 }
  ].map(o => ({ ...o, art: `<svg width="128" height="80" viewBox="0 0 128 80"><path d="${o.path}" fill="#000"/><g transform="translate(22 ${o.y})">${ring(0,42,config,fill)}</g><g transform="translate(64 ${o.y})">${ring(2,42,config,fill)}</g></svg>` })));
  const fill = $derived(ui.s?.main.barFillMode || 'remaining');
  const materialItems = $derived([
    { value: 'solid', name: config.bgOn ? 'sl.matFlat' : 'slime.matSolid', desc: labels['투명도를 올리면 뒤가 비칩니다'] },
    { value: 'bar', name: labels['메뉴바와 같은 색'], desc: labels['메뉴바가 늘어난 것처럼 이어집니다'] },
    ...(ui.s?.glass ? [{ value: 'glass', name: 'slime.matGlass', desc: labels['맥의 유리 디자인. 뒤가 흐리게 비치고 가장자리가 빛납니다'] }] : [])
  ].map(o => ({ ...o, art: `<svg width="120" height="80" viewBox="0 0 120 80"><rect x="8" width="104" height="64" rx="16" fill="${o.value === 'bar' ? '#36434e' : config.bgOn ? config.bg : o.value === 'solid' ? '#000' : '#384047'}"/><g transform="translate(16 8)">${ring(0,42,config,fill)}</g><g transform="translate(62 8)">${ring(2,42,config,fill)}</g></svg>` })));
  /** 눌러서 여는 버튼(um-core `tap`과 같은 치수). 화면 위쪽 끝에 놓은 모습을 고른 자리, 그림, 크기로 그린다. */
  const paper = (c: string) => parseInt(c.slice(1, 3), 16) * .3 + parseInt(c.slice(3, 5), 16) * .59 + parseInt(c.slice(5, 7), 16) * .11 > 120 ? '#101318' : '#fff';
  const boxFill = $derived(config.bgOn && config.mat !== 'bar' ? config.bg : '#000');
  const tapFill = $derived(config.tapOwn ? config.tapColor : boxFill);
  const tapItems = $derived(['long','round','thin','arrow'].map(value => {
    const free = config.tapForm === 'float', k = config.tapSize / 100, y = free ? config.tapGap : 0;
    const [half, d] = ({ long: free ? [38,20] : [42,20], round: free ? [15,30] : [24,24], thin: [72,6], arrow: free ? [14,15] : [20,13] } as Record<string, number[]>)[value].map(v => v * k);
    const r = Math.min(half, d / 2), f = value === 'long' ? 14 : value === 'round' ? 10 : 6, q = Math.min(half, d) * (value === 'long' ? .8 : 1), m = y + d / 2;
    const chevron = (x: number, h: number, w: number, c: string) => `<path d="M${-x * k} ${m - h * k}L0 ${m + h * k}L${x * k} ${m - h * k}" fill="none" stroke="${c}" stroke-width="${w * k}" stroke-linecap="round" stroke-linejoin="round"/>`;
    const body = value === 'arrow' && free ? chevron(10.85, 4.35, 6.3, tapFill)
      : value === 'arrow' ? `<path d="M${-half} 0Q${-half * .7} 0 ${-half * .49} ${d * .33}L${-half * .126} ${d * .9}Q0 ${d * 1.1} ${half * .126} ${d * .9}L${half * .49} ${d * .33}Q${half * .7} 0 ${half} 0Z" fill="${tapFill}"/>`
      : free ? `<rect x="${-half}" y="${y}" width="${half * 2}" height="${d}" rx="${r}" fill="${tapFill}"/>`
      : `<path d="M${-half - f} 0Q${-half} 0 ${-half} ${d - q}Q${-half} ${d} ${-half + q} ${d}H${half - q}Q${half} ${d} ${half} ${d - q}Q${half} 0 ${half + f} 0Z" fill="${tapFill}"/>`;
    const mark = value === 'thin' || value === 'arrow' ? '' : config.tapMark === 'arrow' ? chevron(5, 2.5, 2, paper(tapFill))
      : config.tapMark === 'dots' ? [-7,0,7].map(x => `<circle cx="${x * k}" cy="${m}" r="${1.75 * k}" fill="${paper(tapFill)}"/>`).join('') : '';
    const name = ({ long: 'sl.tapLong', round: 'sl.tapRound', thin: 'sl.tapThin', arrow: 'sl.tapArrow' } as Record<string, string>)[value];
    return { value, name, desc: name + 'Note', art: `<svg width="160" height="80" viewBox="-80 0 160 80"><g opacity="${config.tapOwn ? 1 - config.tapClear / 100 : 1}">${body}</g>${mark}</svg>` };
  }));
</script>
{#if kind === 'map'}
  <Screens {config} {change} />
{:else if kind === 'cornerPs'}
  <Cards items={cornerChoices} value={config.cshape} columns={2} onchange={(v) => { preview.place = 'tr'; change({ cshape: v }); }} />
{:else if kind === 'formPs'}
  <Cards items={formItems} value={config.boxForm} columns={2} onchange={(v) => change({ boxForm: v })} />
{:else if kind === 'tapPs'}
  <Cards items={tapItems} value={config.tapShape} columns={4} onchange={(v) => change({ tapShape: v })} />
{:else if kind === 'barsFloat'}
  <div class="row" data-label={t('sl.floatBars')}><div class="l">{t('sl.floatBars')}<small class="control-note">{t('sl.floatBarsNote')}</small></div></div>
{:else if kind === 'menuPs'}
  <Cards items={choices.menu} value={config.menuWay} columns={4} onchange={(v) => { preview.place = 't'; change({ menuWay: v }); }} />
{:else if kind === 'dockPs'}
  <Cards items={choices.dock.filter(c => c.value !== 'side' || device() !== 'win')} value={config.dockWay} columns={3} onchange={(v) => { preview.place = ({ bottom: 'b', left: 'l', right: 'r', top: 't' }[ui.s?.dockSide || 'bottom']); change({ dockWay: v }); }} />
{:else if kind === 'matPs'}
  <Cards items={materialItems} value={config.mat} columns={3} onchange={(v) => change({ mat: v })} />
{:else if kind === 'swatch'}
  {#if config.ringColor === 'one'}
    <Row label={text('메인 고리 색')}>
      <div class="swatches">
        {#each swatches as color}
          <button style:background={color} aria-label={color} title={color} aria-pressed={config.color === color} onclick={() => change({color}, true)}></button>
        {/each}
        <input type="color" value={config.color} aria-label={text('메인 고리 색 직접 고르기')} oninput={(e) => change({color: e.currentTarget.value}, true)} />
      </div>
    </Row>
  {/if}
{:else if kind === 'ringPv'}
  <div class="rpv">
    <div>{@html ring(0,132,config,fill)}</div>
    <ul>
      {#each ringPlan(0, config).list as item, i}
        <li><i style:background={item.c}></i><span>{(item.i === 2 ? t('sl.331') : text(['5시간','주간'][item.i]))} {fill === 'remaining' ? 100-item.u : item.u}%</span><small>{text(item.main ? '메인' : '보조')}{#if ringPlan(0,config).list.length > 1 && config.ov !== 'over'}, {text(i === 0 ? '가장 바깥' : i === ringPlan(0,config).list.length-1 ? '가장 안쪽' : '가운데')}{/if}</small></li>
      {/each}
      {#if config.pace}<li><i class="tick"></i>{text('고르게 쓸 때의 지점')}</li>{/if}
    </ul>
    <div class="small-rings">
      {#each examples as example, i}<span>{@html ring(i,54,config,fill)}<small>{example.name}</small></span>{/each}
    </div>
  </div>
{/if}
<style>
  button:focus-visible,input:focus-visible { outline: 2px solid var(--ink); outline-offset: 4px; }
  .swatches { display: flex; align-items: center; gap: 8px 12px; flex-wrap: wrap; }
  .swatches button { width: 24px; height: 24px; min-height: 24px; border-radius: 12px; border: 1px solid var(--line); padding: 0; }
  .swatches button[aria-pressed=true] { outline: 2px solid var(--ink); outline-offset: 2px; }
  input[type=color] { width: 32px; height: 24px; padding: 0; border: 1px solid var(--line); border-radius: 4px; background: none; }
  i { width: 12px; height: 12px; border-radius: 8px; flex: none; display: inline-block; }
  .rpv { display: flex; align-items: center; gap: 16px 28px; flex-wrap: wrap; padding: 20px 24px; border-radius: 12px; background: #000; color: #fff; }
  .rpv ul { list-style: none; margin: 0; padding: 0; font-size: 13px; flex: 1 1 152px; }
  .rpv li { display: flex; align-items: center; gap: 8px; min-height: 28px; flex-wrap: wrap; }
  .rpv small { color: #a6aab2; font-size: 12px; }
  .rpv .tick { width: 4px; background: #fff; }
  .small-rings { display: grid; grid-template-columns: repeat(2,64px); gap: 8px 12px; text-align: center; }
  .small-rings span { display: grid; justify-items: center; }
</style>
