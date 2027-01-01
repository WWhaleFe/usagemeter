// 앱(Rust)과 주고받는 층. 상태 원본은 Rust이고, 화면은 `ui.s`를 그리기만 한다(계획서 3장 원칙).
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// Rust `ipc::ui_state`가 돌려주는 값(필드는 그쪽 주석 참고). 설정 스냅샷 키는 Swift 저장 형식(camelCase) 그대로.
export type Snapshot = Record<string, any>;
export interface Provider {
  service: string; extra: boolean; label: string; tags: string[];
  id: string; name: string; loggedIn: boolean; experimental: boolean; color: string;
  items: { id: string; name: string; ratio: number; color: string; key: string; fresh: boolean }[];
  /** 이어 붙일지 물을 것과 이어 붙인 것(새 키, 새 이름, 옛 이름). */
  offers: { key: string; name: string; old: string }[]; joined: { key: string; name: string; old: string }[];
  /** 로그인은 됐지만 답에 읽을 한도가 없다. */
  unread: boolean;
  itemsLive: boolean;
  segOptions: Record<string, { on: boolean; available: boolean; toggleValid: boolean; toggleAllowed: boolean; usedByOther: boolean }>;
}
export type SlimePlace = 't' | 'b' | 'l' | 'r' | 'tl' | 'tr' | 'bl' | 'br' | 'm';
export type TrayDo = 'menu' | 'card' | 'box';
export interface SlimeCell { t: 'ring' | 'chart' | 'percent' | 'trend' | 'trends' | 'bars' | 'reset' | 'pace' | 'tokens' | 'tools' | 'limits' | 'week' | 'days' | 'heat' | 'resets' | 'tokenDays' | 'models' | 'detail' | 'simple'; ai?: string; x?: number; y?: number; w: number; h?: number }
export interface SlimeGrid { c: number; r: number; w: SlimeCell[] }
export interface SlimeLayouts { h: SlimeGrid; v: SlimeGrid; c: SlimeGrid }
/** 간단히·자세히 보기에서 AI를 놓는 차례와 보이지 않을 것. cols 0 = 자리에 맞춤. */
export interface ViewSet { cols: number; order: string[]; off: string[]; limitsOff: string[] }
export interface SlimeCfg {
  simpleView: ViewSet; detailView: ViewSet;
  mode: 'box' | 'line' | 'both';
  places: SlimePlace[];
  open: 'hover' | 'click' | 'mod' | 'off';
  closeBy: 'leave';
  modKey: 'alt' | 'ctrl' | 'meta' | 'shift';
  delay: number;
  closeDelay: number;
  glide: boolean;
  posMode: 'cursor' | 'fixed';
  pos: number;
  hotOn: boolean;
  hotkey: 'ctrl' | 'alt' | 'tick';
  hotAt: 'fixed' | 'mouse' | 'near';
  hotPlace: SlimePlace;
  hotPos: number;
  escOn: boolean;
  delOn: boolean;
  full: boolean;
  dragOff: boolean;
  menuAway: boolean;
  corner: number;
  cshape: 'bend' | 'rect';
  notch: 'side' | 'hide' | 'over';
  notchGap: number;
  dockWay: 'behind' | 'above' | 'cover' | 'side' | 'hide';
  menuWay: 'cover' | 'behind' | 'below' | 'hide';
  isl: 'swallow' | 'side' | 'hide';
  islEdge: 'attach' | 'float';
  islW: number;
  islH: number;
  mat: 'solid' | 'bar' | 'glass';
  tone: 'auto' | 'dark' | 'light';
  clear: number;
  blur: boolean;
  glow: number;
  glowW: number;
  fitR: boolean;
  radius: number;
  flare: number;
  bounce: number;
  header: boolean;
  rings: 'both' | 'fiveHour' | 'weekly' | 'all';
  main: 'fiveHour' | 'weekly';
  mainPos: 'out' | 'in';
  ov: 'sep' | 'touch' | 'over';
  shape: 'full' | 'gauge' | 'seg';
  ringSize: 'm' | 's' | 'xs';
  th: number;
  thSub: number;
  cap: 'round' | 'butt';
  dir: 'cw' | 'ccw';
  rtrack: boolean;
  pace: boolean;
  center: 'num' | 'time' | 'none';
  under: 'name' | 'time' | 'none';
  ringColor: 'one' | 'ai';
  aiColors: Record<string, string>;
  detailColor: 'ring' | 'ai' | 'shade' | 'item' | 'sub';
  itemColors: string[];
  hoverColor: boolean;
  cardView: 'glance' | 'detail' | 'simple' | 'text';
  lineView: 'glance' | 'detail' | 'simple' | 'text';
  lineInfo: string[];
  tapForm: 'slime' | 'float'; tapShape: 'long' | 'round' | 'thin' | 'arrow'; tapMark: 'none' | 'arrow' | 'dots'; tapSize: number; tapGap: number; tapOwn: boolean; tapColor: string; tapClear: number;
  tapAt: 'edge' | 'spot'; tapPlace: string; tapPos: number; boxPlace: string; boxPos: number; bgOn: boolean; bg: string;
  boxForm: 'slime' | 'float'; floatGap: number; openView: 'glance' | 'detail' | 'simple';
  hotAway: boolean;
  trayLeft: TrayDo; trayRight: TrayDo; trayInfo: boolean; vSame: boolean; vTurn: boolean; headBtn: 'icon' | 'text'; toolBtn: 'icon' | 'text'; trayHover: boolean;
  mainColor: boolean;
  myColors: { name: string; colors: Record<string, any> }[];
  myPresets: { name: string; values: Record<string, any> }[];
  color: string;
  subMode: 'dark' | 'light' | 'same' | 'custom';
  subAmt: number;
  sub1: string;
  sub2: string;
  warn: boolean;
  warnSub: boolean;
  w75: string;
  w90: string;
  chartH: number;
  chartAi: string;
  layouts: SlimeLayouts | null;
}

export interface UiState {
  /** 서비스 id → 이름. 이름은 Rust `accounts::service_name` 한 곳에만 둔다. */
  serviceNames: Record<string, string>;
  agy: 'unknown' | 'missing' | 'failed' | 'ok' | 'off';
  slime: SlimeCfg | null; slimeAis: string[]; slimeMain: string; glass: boolean;
  /** 분석 창의 색. ai = AI마다 농도 여섯 단계. */
  chart: { dark: boolean; mat: 'solid' | 'bar' | 'glass'; clear: number; ai: Record<string, string[]>; accent: string };
  slimeLayouts: SlimeLayouts | null;
  slimeEdit: { kind: 'h' | 'v' | 'c'; sel: number | null; undo: boolean } | null;
  /** 테두리 선이 숨겨져 있음(상자만 쓰는 것 포함), 고른 단축키를 다른 앱이 쓰는 중. */
  hideOverlay: boolean; hotkeyTaken: boolean;
  dockSide: 'top' | 'bottom' | 'left' | 'right' | null;
  platform: 'mac' | 'win'; store: boolean; version: string; lang: 'ko' | 'en' | 'ja';
  strings: Record<string, string>;
  main: Snapshot; border: Snapshot; editing: string | null;
  displays: { id: string; name: string; primary: boolean; builtin: boolean; enabled: boolean; main: boolean; notch: { width: number; height: number } | null; rect: [number, number, number, number]; joined: SlimePlace[] }[];
  providers: Provider[];
  presets: { id: string; name: string }[]; maxPresets: number; hasDefault: boolean;
  refreshPresets: number[]; effectiveRefresh: number;
  brandColors: { name: string; hex: string }[];
  update: { state: string; version: string | null; download: string; latest?: string | null; blocked?: boolean; brew?: boolean };
  autostart: { available: boolean; enabled: boolean };
}

export const ui = $state<{ s: UiState | null }>({ s: null });

export async function load() {
  ui.s = (await invoke('ui_state')) as UiState;
}

export function start() {
  load();
  listen('ui-state', () => load());
}

/** 설정 일부 바꾸기. main은 전역, border는 편집 중인 화면의 선, slime은 상자 설정. */
export async function set(scope: 'main' | 'border' | 'slime', patch: Snapshot) {
  await invoke('ui_set', { scope, patchV: patch });
}

export async function act(action: string, arg: Record<string, unknown> = {}) {
  return invoke('ui_action', { action, arg });
}

export function t(key: string): string {
  return ui.s?.strings[key] ?? key;
}
/** '%@' 자리를 차례로 채운다. 값이 하나면 모든 자리에 쓴다. */
export const tf = (key: string, ...args: (string | number)[]) => { let i = 0; return t(key).replaceAll('%@', () => String(args[Math.min(i++, args.length - 1)])); };
export const tn = (key: string, n: number) => t(key).replaceAll('%d', String(n));

/** sRGB [r,g,b,a](0~1) ↔ "#rrggbb" */
export function toHex(c: number[] | undefined): string {
  if (!c) return '#000000';
  return '#' + c.slice(0, 3).map((v) => Math.round(v * 255).toString(16).padStart(2, '0')).join('');
}
export function fromHex(h: string, a = 1): number[] {
  const n = parseInt(h.slice(1), 16);
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255, a];
}

/** 서비스 안에서는 저장된 계정 순서를 유지한다. */
export const serviceIds = ['claude', 'gemini', 'antigravity', 'codex', 'grok', 'muse', 'kimi'];
/** 설정과 상자에 보일 AI. `agy`가 없거나 연결을 끊었으면 Antigravity는 계정 화면에만 나온다. */
export const shownProviders = (s: UiState) => s.providers.filter((p) => s.agy !== 'missing' && s.agy !== 'off' || p.service !== 'antigravity');
export function settingsProviders(s: UiState): Provider[] {
  return serviceIds.flatMap((id) => shownProviders(s).filter((p) => p.service === id));
}
