import type { Page } from '../settings/pages';
import { pageData } from './data';
import { labels } from './labels';
import { choices } from './choices';
import { multi, single } from './widgets';
import { presets } from './presets';
import Presets from './Presets.svelte';
import PageView from './PageView.svelte';
import Layout from './Layout.svelte';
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
  ].map(s => labels[s]).concat(['sl.boardTitle', 'sl.vTurn', 'sl.include', 'sl.multi', 'sl.itemAi', ...[...multi, ...single].flatMap(o => [o.label, o.note]), 'sl.itemSize', 'sl.boxCells', 'sl.wholeSize', 'sl.chartTitle', 'sl.chartAi', 'sl.chartRange', 'sl.162', 'sl.simpleBoard', 'sl.detailBoard', 'sl.viewCols', 'sl.viewAis', 'sl.viewLimits']);
const names = (group: string) => presets[group].map(p => p.n);
function view(id: string, group: Page['group'], cards = '', cardsTitle = ''): Page {
  const p = pageData.find(p => p.id === id)!;
  return {
    id, group, title:p.title, desc:p.desc, component:PageView, props:{ id, cards, cardsTitle },
    find:[...new Set([...(cardsTitle ? [cardsTitle] : []),...(extra[id] || []),...p.sections.flatMap(s => [s.title,...s.rows.map(r => r.label || '')])])].filter(Boolean)
  };
}
export const slimePages: Page[] = [
  { id:'presets', group:'slime', title:'menu.presets', desc:'sl.001', component:Presets, props:{ group:'kit' }, find:['sl.mp.title', 'sl.mp.save', ...names('kit')] },
  { id:'layout', group:'slime', title:'sl.159', desc:'sl.160', component:Layout, find:layoutFind },
  { id:'desk', group:'slime', title:'desk.page', desc:'desk.desc', component:Desk, find:['desk.how', 'desk.pick'] },
  view('shape', 'slime', 'box', 'sl.quick.shape'),
  view('look', 'slime', 'mat', 'sl.quick.mat'),
  view('ringShape', 'slime', 'ring', 'sl.quick.shape'),
  view('ringInfo', 'slime'),
  view('open', 'slime', 'form', 'sl.quick.way'),
  view('tap', 'slime'),
  view('close', 'slime'),
  view('place', 'slime'),
  view('bars', 'slime'),
  { id:'boxColor', group:'color', title:'set.page.boxColor', desc:'set.desc.boxColor', component:Presets, props:{ group:'ai' }, find:[...names('ai'),'sl.pick.ai'] },
  view('ringColor', 'color', 'color', 'sl.quick.color'),
  { id:'detailColor', group:'color', title:'set.page.detailColor', desc:'set.desc.detailColor', component:Presets, props:{ group:'detail' }, find:[...names('detail'),'sl.pick.detail'] },
  { id:'myColors', group:'color', title:'sl.my.title', desc:'sl.my.saveNote', component:Presets, props:{ group:'mine' }, find:['sl.my.save'] }
];
