import type { Component } from 'svelte';
import type { UiState } from '../lib/api.svelte';
import { slimePages } from '../slime/pages';
import AiColors from './pages/AiColors.svelte';
import Export from './pages/Export.svelte';
import General from './pages/General.svelte';
import Interval from './pages/Interval.svelte';
import Line from './pages/Line.svelte';
import InfoCard from './pages/InfoCard.svelte';
import LineCard from './pages/LineCard.svelte';
import LineCorner from './pages/LineCorner.svelte';
import LineLayout from './pages/LineLayout.svelte';
import LineNotch from './pages/LineNotch.svelte';
import LinePart from './pages/LinePart.svelte';
import LocalLogs from './LocalLogsSection.svelte';
import Login from './pages/Login.svelte';
import MenuBar from './pages/MenuBar.svelte';
import Notify from './pages/Notify.svelte';
import Order from './pages/Order.svelte';
import Saved from './pages/Saved.svelte';
import SubItems from './pages/SubItems.svelte';
import Support from './pages/Support.svelte';
import TrayClick from './pages/TrayClick.svelte';
import Updates from './pages/Updates.svelte';

/** 왼쪽 메뉴에 서는 이름과 아이콘. 화면이 둘 이상이면 그 아래에 펼쳐진다. */
export const groups = [
  { id: 'general', title: 'set.page.general', icon: 'gear' },
  { id: 'ai', title: 'set.group.ai', icon: 'person' },
  { id: 'slime', title: 'set.group.slime', icon: 'rectangle.topthird.inset.filled' },
  { id: 'boxLook', title: 'set.group.boxLook', icon: 'paintbrush' },
  { id: 'boxOpen', title: 'set.group.boxOpen', icon: 'cursorarrow.click' },
  { id: 'color', title: 'set.group.color', icon: 'paintpalette' },
  { id: 'line', title: 'set.group.line', icon: 'rectangle' },
  { id: 'menubar', title: 'set.page.menubar', icon: 'menubar.rectangle' },
  { id: 'widget', title: 'desk.page', icon: 'square.grid.2x2' },
  { id: 'data', title: 'set.group.data', icon: 'tray' },
  { id: 'about', title: 'set.group.about', icon: 'info' },
] as const;
export interface Page { id: string; group: typeof groups[number]['id']; title: string; desc?: string; help?: string; component: Component<any>; props?: Record<string, unknown>; find: string[] }

export const appPages: Page[] = [
  { id: 'general', group: 'general', title: 'set.page.screen', component: General, find: ["lang.title", "appearance.title", "set.fill", "menu.analytics"] },
  { id: 'interval', group: 'general', title: 'sec.interval', help: 'help.interval', component: Interval, find: ["interval.preset", "interval.useCustom", "interval.customMin"] },
  { id: 'notify', group: 'general', title: 'set.page.notify', help: 'help.notify', desc: 'set.desc.notify', component: Notify, find: ["notify.enable"] },
  { id: 'accounts', group: 'ai', title: 'set.page.accounts', desc: 'set.desc.accounts', component: Login, find: ["sec.accounts", "sec.loginOpts", "login.keep", "login.autostart"] },
  { id: 'logs', group: 'ai', title: 'set.page.logs', help: 'help.localLogs', desc: 'set.desc.logs', component: LocalLogs, props: { bare: true }, find: ["locallogs.hideProjects"] },
  { id: 'items', group: 'ai', title: 'set.page.items', desc: 'set.desc.items', component: SubItems, find: ["subItems.split", "subItems.resetColor"] },
  { id: 'order', group: 'ai', title: 'sec.providerOrder', help: 'help.providerOrder', component: Order, find: [] },
  { id: 'aiColor', group: 'color', title: 'set.page.aiColor', help: 'help.aiColor', desc: 'set.desc.aiColor', component: AiColors, find: [] },
  { id: 'line', group: 'line', title: 'set.page.line', desc: 'set.desc.line', component: Line, find: ["line.hide", "sec.line", "line.thickness", "line.opacity", "line.track", "line.hideOnLaunch", "line.fade", "line.fadeLen", "sec.overlap", "lay.splitOverlap", "line.perAi"] },
  { id: 'lineCard', group: 'line', title: 'hover.way.card', desc: 'hover.wayCardNote', component: LineCard, find: ['lineCard.where', 'lineCard.mark', 'hover.emphasis', 'hover.textEmphasis', 'lay.hoverFollowLayout', 'hoverArea.edges', 'hoverArea.corners', 'hoverArea.cornerSize', 'edge.top', 'edge.right', 'edge.bottom', 'edge.left', 'corner.topLeft', 'corner.topRight', 'corner.bottomLeft', 'corner.bottomRight', 'hoverArea.menuLine', 'hoverArea.dockLine', 'sl.hotAway'] },
  { id: 'lineLayout', group: 'line', title: 'set.page.lineLayout', desc: 'set.desc.lineLayout', component: LineLayout, find: ["sec.displays", "display.editing", "display.identify", "display.show", "lay.noOverlap", "lay.reverse", "lay.clockwise"] },
  { id: 'linePart', group: 'line', title: 'set.page.linePart', help: 'help.partition', desc: 'set.desc.lineLayout', component: LinePart, find: ["part.menuLine", "part.menuHeight"] },
  { id: 'lineCorner', group: 'line', title: 'set.page.lineCorner', help: 'help.zoneRadii', desc: 'set.desc.lineLayout', component: LineCorner, find: ["corner.linkMenuMain", "corner.linkMainDock"] },
  { id: 'lineNotch', group: 'line', title: 'set.page.lineNotch', help: 'help.notch', desc: 'set.desc.lineLayout', component: LineNotch, find: ["notch.enable", "notch.width", "notch.height"] },
  { id: 'menubar', group: 'menubar', title: 'set.page.trayIcon', desc: 'set.desc.menubar', component: MenuBar, find: ["sec.menuIcon", "disp.iconBaseAI", "sec.menuPercent"] },
  { id: 'trayClick', group: 'menubar', title: 'set.page.trayClick', desc: 'set.desc.trayClick', component: TrayClick, find: ["tray.clickMode"] },
  { id: 'infoCard', group: 'menubar', title: 'set.page.infoCard', desc: 'set.desc.infoCard', component: InfoCard, find: ["menuHover.enable", "sec.dropdownInfo"] },
  { id: 'export', group: 'data', title: 'set.page.export', help: 'help.exportNow', desc: 'set.desc.export', component: Export, find: ["export.range", "export.format", "export.filesLabel"] },
  { id: 'autosave', group: 'data', title: 'set.page.autosave', help: 'help.exportAuto', desc: 'set.desc.autosave', component: Export, props: { auto: true }, find: ["export.autoEnable", "export.folder", "export.period", "export.time", "export.hour", "export.minute"] },
  { id: 'saved', group: 'data', title: 'set.page.saved', desc: 'set.desc.saved', component: Saved, find: ["sec.baseState", "set.delete", "preset.save"] },
  { id: 'about', group: 'about', title: 'set.version', component: Updates, find: ["update.copyCommand", "update.auto", "update.autoInstall", "update.notify"] },
  { id: 'support', group: 'about', title: 'set.page.support', component: Support, find: ["report.title", "support.moreTitle"] },
];

/** 맥에만 있는 상자 설정과 유리 프리셋. */
const macOnly = ['sl.hotAway', 'sl.glow', 'sl.glowW', 'sl.078', 'sl.084', 'sl.059', 'sl.060', 'sl.064', 'slime.matGlass', 'sl.171', 'sl.k.float', 'sl.m.shine', 'sl.186', 'sl.265', 'sl.matDeep'];

export function pagesForState(s: UiState): Page[] {
  const info = ['slime.fiveHour', 'slime.weekly', 'info.opus', 'info.countdown', 'info.reset', 'info.pace', 'info.updated'];
  const extra: Record<string, string[]> = {
    linePart: ['part.dockLine', 'part.taskbarLine', 'part.dockWidth', 'part.dockBoundaryHeight'],
    lineCorner: ['corner.topLeft', 'corner.topRight', 'corner.bottomLeft', 'corner.bottomRight'],
    lineNotch: ['notch.outerLeft', 'notch.innerLeft', 'notch.innerRight', 'notch.outerRight'],
    items: ['subItems.models', 'subItems.autoShow', 'subItems.bar', 'subItems.menu', 'subItems.analytics'],
    trayClick: ['tray.left', 'tray.right', 'tray.swap'],
    infoCard: [...info, 'tray.info', 'hover.view'],
    lineCard: [...info, 'hover.view'],
    logs: ['locallogs.source.claude', 'locallogs.source.codex', 'locallogs.source.agy'],
  };
  // 색 묶음은 AI 대표색이 맨 앞에 온다.
  const all = [...appPages, ...(s.slime ? slimePages : [])];
  return all.filter(p => !(s.store && p.id === 'support') && !(!s.slime && p.id === 'lineCard') && !(s.platform === 'win' && ['lineNotch', 'desk'].includes(p.id))).map(p => ({
    ...p, find: [...new Set([...p.find, ...(extra[p.id] ?? [])])].filter(key =>
      (s.slime || key !== 'hover.view') &&
      (s.slime || !key.startsWith('tray.') || key === 'tray.clickMode') && (!s.slime || !['sec.dropdownInfo', 'tray.clickMode'].includes(key)) &&
      (s.platform !== 'win' || !(key.startsWith('notch.') || key === 'sec.notch' || ['part.menuLine', 'part.menuHeight', 'hoverArea.menuLine', 'part.dockLine', 'part.dockWidth', 'part.dockBoundaryHeight', ...macOnly, ...(s.dockSide === 'top' ? ['sl.074'] : ['zone.menuBar', 'sl.302'])].includes(key))) &&
      (s.platform !== 'mac' || key !== 'part.taskbarLine')),
  }));
}

export const LAST_PAGE = 'settings.page';
export function initialPage(tab: string, s: UiState, pages: Page[]): string {
  // 예전 화면 이름으로 열어도 옮겨 간 화면이 열린다.
  const moved: Record<string, string> = { login: 'accounts', presets: 'saved', display: 'general', menuBar: 'menubar', subItems: 'items', partition: 'linePart', layout: 'lineLayout', corner: 'lineCorner', notch: 'lineNotch', lineHover: 'lineCard' };
  const has = (id: string | null) => pages.find(p => p.id === id)?.id;
  return has(moved[tab] ?? tab) ?? (!s.providers.some(p => p.loggedIn) ? 'accounts' : has(localStorage.getItem(LAST_PAGE)) ?? pages[0].id);
}
