import type { Page } from '../settings/pages';
import { pageData } from './data';
import { labels } from './labels';
import { choices } from './choices';
import { multi, single } from './widgets';
import { presets } from './presets';
import Presets from './Presets.svelte';
import PageView from './PageView.svelte';
import Layout from './Layout.svelte';
import Chart from './Chart.svelte';
import ViewBox from './ViewBox.svelte';
import Desk from './Desk.svelte';
const extra: Record<string,string[]> = {
  place: ['sl.spot.btn','sl.spot.box','sl.scr.title','sl.scr.noCorner'],
  bars: [...choices.menu.map(x => x.name),...choices.dock.map(x => x.name)],
  shape: ['sl.formSlime','sl.formFloat',labels['ㄱ자로 꺾기'],labels['사각형']],
  tap: ['sl.tapLong','sl.tapRound','sl.tapThin','sl.tapArrow'],
  look: ['slime.matSolid','slime.matBar','slime.matGlass'],
  ringColor: [labels['메인 고리 색']]
};
const layoutFind = [
  '어느 자리의 상자',
  ].map(s => labels[s]).concat(['sl.vTurn', 'sl.include', 'sl.multi', 'sl.itemAi', ...[...multi, ...single].flatMap(o => [o.label, o.note]), 'sl.itemSize', 'sl.boxCells', 'sl.wholeSize', 'sl.162']);
const names = (group: string) => [...new Set(presets[group].map(p => p.n))];
function view(id: string, group: Page['group'], cards = '', cardsTitle = ''): Page {
  const p = pageData.find(p => p.id === id)!;
  return {
    id, group, title:p.title, desc:p.desc, component:PageView, props:{ id, cards, cardsTitle },
    find:[...new Set([...(cardsTitle ? [cardsTitle] : []),...(extra[id] || []),...p.sections.flatMap(s => [s.title,...s.rows.map(r => r.label || '')])])].filter(Boolean)
  };
}
export const slimePages: Page[] = [
  { id:'kit', group:'slime', title:'menu.presets', desc:'sl.001', component:Presets, props:{ group:'kit' }, find:['sl.mp.title', 'sl.mp.save', ...names('kit')] },
  { id:'glance', group:'slime', title:'sl.boardTitle', desc:'set.desc.glance', component:Layout, find:layoutFind },
  { id:'simple', group:'slime', title:'sl.simpleBoard', desc:'set.desc.simple', component:ViewBox, props:{ view:'simple' }, find:['sl.viewCols', 'sl.viewAis'] },
  { id:'detail', group:'slime', title:'sl.detailBoard', desc:'set.desc.detail', component:ViewBox, props:{ view:'detail' }, find:['sl.viewCols', 'sl.viewAis', 'sl.viewLimits'] },
  { id:'chart', group:'slime', title:'sl.chartTitle', desc:'set.desc.chart', component:Chart, find:['sl.chartAi', 'sl.chartRange'] },
  view('buttons', 'slime'),
  view('shape', 'boxLook', 'box', 'sl.quick.shape'),
  view('look', 'boxLook', 'mat', 'sl.quick.mat'),
  view('ringShape', 'boxLook', 'ring', 'sl.quick.shape'),
  view('ringInfo', 'boxLook', 'info', 'sl.quick.info'),
  view('open', 'boxOpen', 'form', 'sl.quick.way'),
  view('tap', 'boxOpen'),
  view('close', 'boxOpen'),
  view('place', 'boxOpen'),
  view('bars', 'boxOpen'),
  { id:'desk', group:'widget', title:'desk.page', desc:'desk.desc', component:Desk, find:['desk.how', 'desk.pick'] },
  { id:'theme', group:'color', title:'set.page.theme', desc:'set.desc.theme', component:Presets, props:{ group:'theme' }, find:names('theme') },
  { id:'boxColor', group:'color', title:'set.page.boxColor', desc:'set.desc.boxColor', component:Presets, props:{ group:'ai' }, find:[...names('ai'),'sl.pick.ai'] },
  view('ringColor', 'color', 'color', 'sl.quick.color'),
  { id:'detailColor', group:'color', title:'set.page.detailColor', desc:'set.desc.detailColor', component:Presets, props:{ group:'detail' }, find:[...names('detail'),'sl.pick.detail'] },
  { id:'myColors', group:'color', title:'sl.my.title', desc:'sl.my.saveNote', component:Presets, props:{ group:'mine' }, find:['sl.my.save'] }
];
